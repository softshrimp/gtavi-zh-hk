#![allow(non_snake_case, clippy::missing_safety_doc)]

//! GTA VI 1.0.2.1 zh-Hant-HK native resource loader for VODKA 0.7.7.
//!
//! The title resolves localized strings by a 32-bit hash. That is not enough
//! for this project: R7 contains real hash collisions and selector-dependent
//! strings. This module keeps both the hash and the original string returned
//! by the title. Replacement strings are packed as UTF-8 with a trailing NUL
//! and remain valid for the lifetime of the process.

use std::ffi::{c_void, CStr};
use std::fmt::Write as FmtWrite;
use std::fs::OpenOptions;
use std::io::Write as IoWrite;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, AtomicUsize, Ordering};

const PACK_MAGIC: &[u8; 8] = b"GVHKPACK";
const PACK_VERSION: u32 = 2;
const HEADER_LEN: usize = 28;
const RECORD_LEN: usize = 24;
const FLAG_UNIQUE_HASH: u8 = 1;
const FLAG_COLLISION_HASH: u8 = 2;
const FLAG_AUTHORED_VARIANT: u8 = 4;

const DLL_PROCESS_ATTACH: u32 = 1;
const DLL_PROCESS_DETACH: u32 = 0;
const MEM_COMMIT: u32 = 0x1000;
const MEM_RESERVE: u32 = 0x2000;
const PAGE_EXECUTE_READ: u32 = 0x20;
const PAGE_EXECUTE_READWRITE: u32 = 0x40;
const LDR_DLL_NOTIFICATION_REASON_LOADED: u32 = 1;
const CODE_PAGE_LEN: usize = 4096;

// Verified against the static Xbox Series 1.0.2.1 image and VODKA 0.7.7.
const ENTRY_POINT_RVA: usize = 0x56A1EC8;
const ENTRY_POINT_SIG: [u8; 14] = [
    0x48, 0x83, 0xEC, 0x28, 0xE8, 0x0B, 0x00, 0x00, 0x00, 0x48, 0x83, 0xC4, 0x28, 0xE9,
];
const SITE_A_RVA: usize = 0x375D280;
const SITE_A_STOLEN_LEN: usize = 7;
const SITE_A_SIG: [u8; 12] = [
    0x56, 0x57, 0x53, 0x48, 0x83, 0xEC, 0x40, 0x45, 0x31, 0xC9, 0x31, 0xF6,
];
const SITE_B_RVA: usize = 0x0C3F49E;
const SITE_B_SIG_OFFSET: usize = 7;
const SITE_B_SIG: [u8; 15] = [
    0xFF, 0x50, 0x08, 0x84, 0xC0, 0x74, 0x05, 0x48, 0x8B, 0x7C, 0x24, 0x40, 0x8A, 0x4E, 0x2F,
];
const GET_USER_DEFAULT_LOCALE_IAT_RVA: usize = 0x6793A90;

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

#[repr(C)]
struct LdrDllLoadedNotificationData {
    flags: u32,
    full_dll_name: *const UnicodeString,
    base_dll_name: *const UnicodeString,
    dll_base: *mut c_void,
    size_of_image: u32,
}

type LdrNotificationCallback = unsafe extern "system" fn(
    u32,
    *const LdrDllLoadedNotificationData,
    *mut c_void,
);
type LdrRegisterDllNotificationFn = unsafe extern "system" fn(
    u32,
    LdrNotificationCallback,
    *mut c_void,
    *mut *mut c_void,
) -> i32;
type GetUserDefaultLocaleNameFn = unsafe extern "system" fn(*mut u16, i32) -> i32;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn DisableThreadLibraryCalls(module: *mut c_void) -> i32;
    fn GetModuleFileNameW(module: *mut c_void, filename: *mut u16, size: u32) -> u32;
    fn GetModuleHandleW(module_name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    fn GetCurrentProcess() -> *mut c_void;
    fn VirtualAlloc(address: *const c_void, size: usize, allocation: u32, protection: u32)
        -> *mut c_void;
    fn VirtualProtect(
        address: *const c_void,
        size: usize,
        protection: u32,
        old_protection: *mut u32,
    ) -> i32;
    fn FlushInstructionCache(process: *mut c_void, address: *const c_void, size: usize) -> i32;
}

#[derive(Clone, Copy)]
struct Entry {
    hash: u32,
    flags: u8,
    orig_offset: u32,
    orig_length: u32,
    hk_offset: u32,
    hk_length: u32,
}

struct Pack {
    bytes: Vec<u8>,
    entries: Vec<Entry>,
    total_positions: u32,
    unique_hashes: u32,
    collision_hashes: u32,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    OriginalExact,
    AlreadyHongKong,
    UniqueHashFallback,
    MissEmptyOriginal,
    MissUnknown,
    MissAmbiguousCollision,
}

static LOG_PATH: OnceLock<PathBuf> = OnceLock::new();
static MOD_DIR: OnceLock<PathBuf> = OnceLock::new();
static PACK: OnceLock<Pack> = OnceLock::new();
static IMAGE_BASE: AtomicUsize = AtomicUsize::new(0);
static IMAGE_SIZE: AtomicUsize = AtomicUsize::new(0);
static ATTACHED_TO_TITLE: AtomicBool = AtomicBool::new(false);
static ENTRY_RAN: AtomicBool = AtomicBool::new(false);
static ORIGINAL_ENTRY_FIVE: [u8; 5] = [0x48, 0x83, 0xEC, 0x28, 0xE8];
static STUB_PAGE: AtomicUsize = AtomicUsize::new(0);
static STUB_CURSOR: AtomicUsize = AtomicUsize::new(0);
static ORIG_GET_TEXT: AtomicUsize = AtomicUsize::new(0);

static HITS_A: AtomicU64 = AtomicU64::new(0);
static HITS_B: AtomicU64 = AtomicU64::new(0);
static EXACT_A: AtomicU64 = AtomicU64::new(0);
static EXACT_B: AtomicU64 = AtomicU64::new(0);
static ALREADY_HK: AtomicU64 = AtomicU64::new(0);
static UNIQUE_FALLBACK: AtomicU64 = AtomicU64::new(0);
static COLLISION_EXACT: AtomicU64 = AtomicU64::new(0);
static VARIANT_EXACT: AtomicU64 = AtomicU64::new(0);
static AMBIGUOUS: AtomicU64 = AtomicU64::new(0);
static MISSES: AtomicU64 = AtomicU64::new(0);
static DIAG_SERIAL: AtomicU32 = AtomicU32::new(0);

fn log_line(text: &str) {
    let Some(path) = LOG_PATH.get() else { return };
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
        let _ = file.write_all(text.as_bytes());
        if !text.ends_with('\n') {
            let _ = file.write_all(b"\n");
        }
    }
}

macro_rules! mod_log {
    ($($arg:tt)*) => {{
        let mut line = String::new();
        let _ = write!(line, "[GTAVI-ZHHK] ");
        let _ = writeln!(line, $($arg)*);
        log_line(&line);
    }};
}

impl Pack {
    fn load(path: &Path) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        if bytes.len() < HEADER_LEN {
            return Err(format!("pack too short: {} bytes", bytes.len()));
        }
        if &bytes[..8] != PACK_MAGIC {
            return Err("bad pack magic".to_owned());
        }
        let read_u32 = |at: usize| -> Result<u32, String> {
            let raw: [u8; 4] = bytes
                .get(at..at + 4)
                .ok_or_else(|| format!("truncated header at {at:#x}"))?
                .try_into()
                .map_err(|_| format!("truncated header at {at:#x}"))?;
            Ok(u32::from_le_bytes(raw))
        };
        let version = read_u32(8)?;
        if version != PACK_VERSION {
            return Err(format!("unsupported pack version {version}"));
        }
        let count = read_u32(12)? as usize;
        let total_positions = read_u32(16)?;
        let unique_hashes = read_u32(20)?;
        let collision_hashes = read_u32(24)?;
        let records_end = HEADER_LEN
            .checked_add(count.checked_mul(RECORD_LEN).ok_or("record count overflow")?)
            .ok_or("record table overflow")?;
        if records_end > bytes.len() {
            return Err(format!(
                "record table ends at {records_end:#x}, file is {:#x}",
                bytes.len()
            ));
        }
        let blob_len = bytes.len() - records_end;
        let mut entries = Vec::with_capacity(count);
        for i in 0..count {
            let at = HEADER_LEN + i * RECORD_LEN;
            let hash = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
            let flags = bytes[at + 4];
            let orig_offset = u32::from_le_bytes(bytes[at + 8..at + 12].try_into().unwrap());
            let orig_length = u32::from_le_bytes(bytes[at + 12..at + 16].try_into().unwrap());
            let hk_offset = u32::from_le_bytes(bytes[at + 16..at + 20].try_into().unwrap());
            let hk_length = u32::from_le_bytes(bytes[at + 20..at + 24].try_into().unwrap());
            let inside = |offset: u32, length: u32| -> bool {
                let Some(end) = (offset as usize)
                    .checked_add(length as usize)
                    .and_then(|v| v.checked_add(1))
                else {
                    return false;
                };
                end <= blob_len && bytes[records_end + end - 1] == 0
            };
            if !inside(orig_offset, orig_length) || !inside(hk_offset, hk_length) {
                return Err(format!("entry {i} points outside NUL-terminated blob"));
            }
            let orig = &bytes[records_end + orig_offset as usize
                ..records_end + orig_offset as usize + orig_length as usize];
            let hk = &bytes[records_end + hk_offset as usize
                ..records_end + hk_offset as usize + hk_length as usize];
            if std::str::from_utf8(orig).is_err() || std::str::from_utf8(hk).is_err() {
                return Err(format!("entry {i} contains invalid UTF-8"));
            }
            entries.push(Entry {
                hash,
                flags,
                orig_offset,
                orig_length,
                hk_offset,
                hk_length,
            });
        }
        if !entries.windows(2).all(|w| w[0].hash <= w[1].hash) {
            return Err("entries are not sorted by hash".to_owned());
        }
        Ok(Self {
            bytes,
            entries,
            total_positions,
            unique_hashes,
            collision_hashes,
        })
    }

    #[inline]
    fn orig(&self, entry: &Entry) -> &[u8] {
        let blob_start = HEADER_LEN + self.entries.len() * RECORD_LEN;
        &self.bytes[blob_start + entry.orig_offset as usize
            ..blob_start + (entry.orig_offset + entry.orig_length) as usize]
    }

    #[inline]
    fn hk_ptr(&self, entry: &Entry) -> *const u8 {
        unsafe {
            let blob_start = HEADER_LEN + self.entries.len() * RECORD_LEN;
            self.bytes.as_ptr().add(blob_start + entry.hk_offset as usize)
        }
    }

    #[inline]
    fn hk(&self, entry: &Entry) -> &[u8] {
        let blob_start = HEADER_LEN + self.entries.len() * RECORD_LEN;
        &self.bytes[blob_start + entry.hk_offset as usize
            ..blob_start + (entry.hk_offset + entry.hk_length) as usize]
    }

    fn candidates(&self, hash: u32) -> &[Entry] {
        let start = self.entries.partition_point(|e| e.hash < hash);
        let end = start + self.entries[start..].partition_point(|e| e.hash == hash);
        &self.entries[start..end]
    }

    /// Returns (decision, optional replacement pointer, matched entry flags).
    /// `orig` is read only up to its NUL byte.
    fn resolve(&self, hash: u32, orig: &[u8]) -> (Decision, *const u8, u8) {
        let candidates = self.candidates(hash);
        if candidates.is_empty() {
            return (Decision::MissUnknown, std::ptr::null(), 0);
        }
        for entry in candidates {
            if self.orig(entry) == orig {
                return (Decision::OriginalExact, self.hk_ptr(entry), entry.flags);
            }
        }
        for entry in candidates {
            if self.hk(entry) == orig {
                return (Decision::AlreadyHongKong, std::ptr::null(), entry.flags);
            }
        }
        if candidates.len() == 1 && candidates[0].flags & FLAG_UNIQUE_HASH != 0 {
            return (
                Decision::UniqueHashFallback,
                self.hk_ptr(&candidates[0]),
                candidates[0].flags,
            );
        }
        if candidates.len() > 1 {
            return (Decision::MissAmbiguousCollision, std::ptr::null(), 0);
        }
        if orig.is_empty() {
            return (Decision::MissEmptyOriginal, std::ptr::null(), 0);
        }
        (Decision::MissUnknown, std::ptr::null(), candidates[0].flags)
    }
}

fn escape_bytes(bytes: &[u8]) -> String {
    let text = String::from_utf8_lossy(bytes);
    let mut out = String::new();
    for ch in text.chars().take(90) {
        match ch {
            '\u{a0}' => out.push_str("<NBSP>"),
            '\n' => out.push_str("<LF>"),
            '\r' => out.push_str("<CR>"),
            '\t' => out.push_str("<TAB>"),
            c if c.is_control() => {
                let _ = write!(out, "<U+{:04X}>", c as u32);
            }
            c => out.push(c),
        }
    }
    if text.chars().count() > 90 {
        out.push_str("...");
    }
    out
}

fn counters_line() -> String {
    format!(
        "hits_a={} hits_b={} exact_a={} exact_b={} already_hk={} unique_fallback={} collision_exact={} variant_exact={} ambiguous={} misses={}",
        HITS_A.load(Ordering::Relaxed),
        HITS_B.load(Ordering::Relaxed),
        EXACT_A.load(Ordering::Relaxed),
        EXACT_B.load(Ordering::Relaxed),
        ALREADY_HK.load(Ordering::Relaxed),
        UNIQUE_FALLBACK.load(Ordering::Relaxed),
        COLLISION_EXACT.load(Ordering::Relaxed),
        VARIANT_EXACT.load(Ordering::Relaxed),
        AMBIGUOUS.load(Ordering::Relaxed),
        MISSES.load(Ordering::Relaxed),
    )
}

#[inline]
fn note_progress(site_b: bool) {
    let hits = if site_b {
        HITS_B.fetch_add(1, Ordering::Relaxed) + 1
    } else {
        HITS_A.fetch_add(1, Ordering::Relaxed) + 1
    };
    if hits <= 8 || hits == 100 || hits == 1_000 || hits % 10_000 == 0 {
        mod_log!(
            "resolve progress site={} hit={}: {}",
            if site_b { "B/widget" } else { "A/text" },
            hits,
            counters_line()
        );
    }
}

#[inline]
fn note_special(prefix: &str, hash: u32, flags: u8, orig: &[u8], result: *const u8, site_b: bool) {
    let serial = DIAG_SERIAL.fetch_add(1, Ordering::Relaxed);
    if serial >= 120 {
        return;
    }
    let hk = if result.is_null() {
        &b""[..]
    } else {
        unsafe { CStr::from_ptr(result.cast()).to_bytes() }
    };
    mod_log!(
        "{} site={} hash={:08x} flags={:#04x} orig=[{}] hk=[{}]",
        prefix,
        if site_b { "B/widget" } else { "A/text" },
        hash,
        flags,
        escape_bytes(orig),
        escape_bytes(hk)
    );
}

#[inline]
unsafe fn resolve_for_title(hash: u32, orig: *const u8, site_b: bool) -> *const u8 {
    if orig.is_null() {
        return orig;
    }
    note_progress(site_b);
    let Some(pack) = PACK.get() else {
        return orig;
    };
    let orig_bytes = unsafe { CStr::from_ptr(orig.cast()).to_bytes() };
    let (decision, result, flags) = pack.resolve(hash, orig_bytes);
    match decision {
        Decision::OriginalExact => {
            if site_b {
                EXACT_B.fetch_add(1, Ordering::Relaxed);
            } else {
                EXACT_A.fetch_add(1, Ordering::Relaxed);
            }
            if flags & FLAG_COLLISION_HASH != 0 {
                COLLISION_EXACT.fetch_add(1, Ordering::Relaxed);
            }
            if flags & FLAG_AUTHORED_VARIANT != 0 {
                VARIANT_EXACT.fetch_add(1, Ordering::Relaxed);
            }
            if flags & (FLAG_COLLISION_HASH | FLAG_AUTHORED_VARIANT) != 0 {
                note_special("EXACT_SPECIAL", hash, flags, orig_bytes, result, site_b);
            }
            result
        }
        Decision::AlreadyHongKong => {
            ALREADY_HK.fetch_add(1, Ordering::Relaxed);
            orig
        }
        Decision::UniqueHashFallback => {
            UNIQUE_FALLBACK.fetch_add(1, Ordering::Relaxed);
            if flags & (FLAG_COLLISION_HASH | FLAG_AUTHORED_VARIANT) != 0 {
                note_special("FALLBACK_SPECIAL", hash, flags, orig_bytes, result, site_b);
            }
            result
        }
        Decision::MissAmbiguousCollision => {
            AMBIGUOUS.fetch_add(1, Ordering::Relaxed);
            MISSES.fetch_add(1, Ordering::Relaxed);
            note_special("AMBIGUOUS_KEEP_ORIGINAL", hash, 0, orig_bytes, std::ptr::null(), site_b);
            orig
        }
        Decision::MissUnknown | Decision::MissEmptyOriginal => {
            MISSES.fetch_add(1, Ordering::Relaxed);
            orig
        }
    }
}

unsafe extern "win64" fn detour_get_text(ctx: *mut u8, hash: u32, raw: u8) -> *const u8 {
    let tramp = ORIG_GET_TEXT.load(Ordering::Acquire);
    let original_fn: unsafe extern "win64" fn(*mut u8, u32, u8) -> *const u8 =
        unsafe { std::mem::transmute(tramp) };
    let orig = unsafe { original_fn(ctx, hash, raw) };
    unsafe { resolve_for_title(hash, orig, false) }
}

unsafe extern "win64" fn detour_widget_text(hash: u32, orig: *const u8) -> *const u8 {
    unsafe { resolve_for_title(hash, orig, true) }
}

fn rel32_jump(from: usize, to: usize) -> Result<[u8; 5], String> {
    let displacement = to as i64 - (from as i64 + 5);
    let relative = i32::try_from(displacement)
        .map_err(|_| format!("rel32 out of range: {from:#x} -> {to:#x}"))?;
    let [a, b, c, d] = relative.to_le_bytes();
    Ok([0xE9, a, b, c, d])
}

unsafe fn write_code(address: usize, bytes: &[u8]) -> Result<(), String> {
    let mut old = 0u32;
    let ok = unsafe {
        VirtualProtect(
            address as *const c_void,
            bytes.len(),
            PAGE_EXECUTE_READWRITE,
            &mut old,
        )
    };
    if ok == 0 {
        return Err(format!("VirtualProtect RWX failed at {address:#x}"));
    }
    unsafe {
        std::ptr::copy_nonoverlapping(bytes.as_ptr(), address as *mut u8, bytes.len());
        VirtualProtect(address as *const c_void, bytes.len(), old, &mut old);
        FlushInstructionCache(GetCurrentProcess(), address as *const c_void, bytes.len());
    }
    Ok(())
}

unsafe fn alloc_near(image_base: usize, anchors: &[usize]) -> Result<usize, String> {
    let aligned = image_base & !0xFFFF;
    let in_range = |candidate: usize| {
        anchors.iter().all(|&anchor| {
            rel32_jump(anchor, candidate).is_ok()
                && rel32_jump(candidate + 512, anchor + 16).is_ok()
        })
    };
    for distance in (0x10_0000..0x7000_0000usize).step_by(0x10_0000) {
        for candidate in [aligned.checked_sub(distance), aligned.checked_add(distance)]
            .into_iter()
            .flatten()
        {
            if !in_range(candidate) {
                continue;
            }
            let got = unsafe {
                VirtualAlloc(
                    candidate as *const c_void,
                    CODE_PAGE_LEN,
                    MEM_COMMIT | MEM_RESERVE,
                    PAGE_EXECUTE_READWRITE,
                )
            } as usize;
            if got != 0 && in_range(got) {
                return Ok(got);
            }
        }
    }
    Err(format!("no executable page within rel32 reach of {image_base:#x}"))
}

unsafe fn install_entry_hook(
    image_base: usize,
    entry: usize,
    callback: unsafe extern "win64" fn(),
) -> Result<(), String> {
    let actual = unsafe { std::slice::from_raw_parts(entry as *const u8, ENTRY_POINT_SIG.len()) };
    if actual != ENTRY_POINT_SIG {
        return Err(format!("EntryPoint signature mismatch: {actual:02x?}"));
    }
    let anchors = [entry, image_base + SITE_A_RVA, image_base + SITE_B_RVA];
    let page = unsafe { alloc_near(image_base, &anchors)? };
    let mut stub = Vec::with_capacity(40);
    // Preserve all volatile argument registers and 16-byte stack alignment.
    stub.extend_from_slice(&[0x51, 0x52, 0x41, 0x50, 0x41, 0x51, 0x48, 0x83, 0xEC, 0x28]);
    stub.extend_from_slice(&[0x48, 0xB8]);
    stub.extend_from_slice(&(callback as usize as u64).to_le_bytes());
    stub.extend_from_slice(&[0xFF, 0xD0, 0x48, 0x83, 0xC4, 0x28]);
    stub.extend_from_slice(&[0x41, 0x59, 0x41, 0x58, 0x5A, 0x59]);
    stub.extend_from_slice(&rel32_jump(page + stub.len(), entry)?);
    unsafe {
        std::ptr::copy_nonoverlapping(stub.as_ptr(), page as *mut u8, stub.len());
        FlushInstructionCache(GetCurrentProcess(), page as *const c_void, stub.len());
    }
    STUB_PAGE.store(page, Ordering::Release);
    STUB_CURSOR.store((page + stub.len() + 15) & !15, Ordering::Release);
    let patch = rel32_jump(entry, page)?;
    unsafe { write_code(entry, &patch) }
}

unsafe fn install_prologue_hook(
    target: usize,
    expected: &[u8],
    stolen_len: usize,
    cursor: &mut usize,
    detour: usize,
    original_slot: &AtomicUsize,
) -> Result<(), String> {
    let actual = unsafe { std::slice::from_raw_parts(target as *const u8, expected.len()) };
    if actual != expected {
        return Err(format!(
            "prologue signature mismatch at {target:#x}: expected {expected:02x?}, found {actual:02x?}"
        ));
    }
    let trampoline = *cursor;
    let mut code = Vec::with_capacity(stolen_len + 5);
    code.extend_from_slice(&expected[..stolen_len]);
    code.extend_from_slice(&rel32_jump(trampoline + code.len(), target + stolen_len)?);
    let relay = (trampoline + code.len() + 11 + 15) & !15;
    let mut relay_code = Vec::with_capacity(12);
    relay_code.extend_from_slice(&[0x48, 0xB8]);
    relay_code.extend_from_slice(&(detour as usize as u64).to_le_bytes());
    relay_code.extend_from_slice(&[0xFF, 0xE0]);
    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), trampoline as *mut u8, code.len());
        std::ptr::copy_nonoverlapping(relay_code.as_ptr(), relay as *mut u8, relay_code.len());
    }
    original_slot.store(trampoline, Ordering::Release);
    *cursor = (relay + relay_code.len() + 15) & !15;
    let mut patch = vec![0x90u8; stolen_len];
    patch[..5].copy_from_slice(&rel32_jump(target, relay)?);
    unsafe { write_code(target, &patch) }
}

unsafe fn install_site_b_hook(
    patch_address: usize,
    cursor: &mut usize,
    detour: usize,
) -> Result<(), String> {
    let signature_address = patch_address - SITE_B_SIG_OFFSET;
    let actual = unsafe {
        std::slice::from_raw_parts(signature_address as *const u8, SITE_B_SIG.len())
    };
    if actual != SITE_B_SIG {
        return Err(format!(
            "Site B signature mismatch at {signature_address:#x}: {actual:02x?}"
        ));
    }
    let stub = *cursor;
    // Original instruction: mov rdi,[rsp+40h]. Supply hash and the original
    // pointer to the resolver; return its replacement in rdi and the saved slot.
    let mut code = Vec::with_capacity(48);
    code.extend_from_slice(&[0x8B, 0x4E, 0x28]); // mov ecx,[rsi+28h]
    code.extend_from_slice(&[0x48, 0x8B, 0x54, 0x24, 0x40]); // mov rdx,[rsp+40h]
    code.extend_from_slice(&[0x48, 0x83, 0xEC, 0x20]); // sub rsp,20h
    code.extend_from_slice(&[0x48, 0xB8]);
    code.extend_from_slice(&(detour as usize as u64).to_le_bytes());
    code.extend_from_slice(&[0xFF, 0xD0]); // call rax
    code.extend_from_slice(&[0x48, 0x83, 0xC4, 0x20]); // add rsp,20h
    code.extend_from_slice(&[0x48, 0x89, 0xC7]); // mov rdi,rax
    code.extend_from_slice(&[0x48, 0x89, 0x44, 0x24, 0x40]); // mov [rsp+40h],rax
    code.extend_from_slice(&rel32_jump(stub + code.len(), patch_address + 5)?);
    unsafe {
        std::ptr::copy_nonoverlapping(code.as_ptr(), stub as *mut u8, code.len());
    }
    *cursor = (stub + code.len() + 15) & !15;
    let patch = rel32_jump(patch_address, stub)?;
    unsafe { write_code(patch_address, &patch) }
}

unsafe fn query_effective_locale(base: usize) -> String {
    let slot = base + GET_USER_DEFAULT_LOCALE_IAT_RVA;
    let pointer = unsafe { *(slot as *const usize) };
    if pointer == 0 {
        return "(unresolved)".to_owned();
    }
    let query: GetUserDefaultLocaleNameFn = unsafe { std::mem::transmute(pointer) };
    let mut buffer = [0u16; 128];
    let units = unsafe { query(buffer.as_mut_ptr(), buffer.len() as i32) };
    if units <= 0 || units as usize > buffer.len() {
        return "(query failed)".to_owned();
    }
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

unsafe extern "win64" fn on_title_entry() {
    if ENTRY_RAN.swap(true, Ordering::AcqRel) {
        return;
    }
    let base = IMAGE_BASE.load(Ordering::Acquire);
    if let Err(e) = unsafe { write_code(base + ENTRY_POINT_RVA, &ORIGINAL_ENTRY_FIVE) } {
        mod_log!("FATAL: could not restore EntryPoint bytes: {e}");
        return;
    }
    let size = IMAGE_SIZE.load(Ordering::Acquire);
    let locale = unsafe { query_effective_locale(base) };
    let env_language = std::env::var("LARP_GAME_LANGUAGE").unwrap_or_else(|_| "(unset)".to_owned());
    mod_log!(
        "title entry: base={base:#x} size={size:#x} effective_locale='{locale}' LARP_GAME_LANGUAGE='{env_language}'"
    );
    let Some(dir) = MOD_DIR.get() else {
        mod_log!("FATAL: DLL directory unavailable");
        return;
    };
    let pack_path = dir.join("gtavi_zhhk.bin");
    let pack = match Pack::load(&pack_path) {
        Ok(p) => p,
        Err(e) => {
            mod_log!("FATAL: pack rejected: {e}");
            return;
        }
    };
    mod_log!(
        "pack loaded: {} (entries={}, source_positions={}, unique_hashes={}, collision_hashes={}, bytes={})",
        pack_path.display(),
        pack.entries.len(),
        pack.total_positions,
        pack.unique_hashes,
        pack.collision_hashes,
        pack.bytes.len()
    );
    let entry_count = pack.entries.len();
    let total_positions = pack.total_positions;
    if PACK.set(pack).is_err() {
        mod_log!("FATAL: pack already initialized");
        return;
    }
    let page = STUB_PAGE.load(Ordering::Acquire);
    let mut cursor = STUB_CURSOR.load(Ordering::Acquire);
    let site_a = base + SITE_A_RVA;
    let site_b_patch = base + SITE_B_RVA;
    let installed = unsafe {
        install_prologue_hook(
            site_a,
            &SITE_A_SIG,
            SITE_A_STOLEN_LEN,
            &mut cursor,
            detour_get_text as *const () as usize,
            &ORIG_GET_TEXT,
        )
        .and_then(|_| install_site_b_hook(site_b_patch, &mut cursor, detour_widget_text as *const () as usize))
    };
    if let Err(e) = installed {
        mod_log!("FATAL: text hook installation rejected: {e}");
        return;
    }
    STUB_CURSOR.store(cursor, Ordering::Release);
    let mut old = 0u32;
    unsafe {
        FlushInstructionCache(GetCurrentProcess(), page as *const c_void, CODE_PAGE_LEN);
        VirtualProtect(page as *const c_void, CODE_PAGE_LEN, PAGE_EXECUTE_READ, &mut old);
    }
    mod_log!(
        "STATUS=ACTIVE hooks=2 site_a={site_a:#x} site_b_patch={site_b_patch:#x} entries={entry_count} source_positions={total_positions} font_policy=original_title_font"
    );
}

fn title_image_name(data: &LdrDllLoadedNotificationData) -> Option<String> {
    if data.base_dll_name.is_null() {
        return None;
    }
    let name = unsafe { &*data.base_dll_name };
    if name.buffer.is_null() || name.length == 0 {
        return None;
    }
    let units = (name.length / 2) as usize;
    let value = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(name.buffer, units) });
    let lower = value.to_ascii_lowercase();
    (lower.starts_with("larp-image-")
        || lower.starts_with("victory-image-")
        || lower.starts_with("game_scarlett_master"))
    .then_some(value)
}

unsafe extern "system" fn on_dll_notify(
    reason: u32,
    data: *const LdrDllLoadedNotificationData,
    _context: *mut c_void,
) {
    if reason != LDR_DLL_NOTIFICATION_REASON_LOADED || data.is_null() {
        return;
    }
    if ATTACHED_TO_TITLE.load(Ordering::Acquire) {
        return;
    }
    let notification = unsafe { &*data };
    if notification.size_of_image < 64 * 1024 * 1024
        || notification.dll_base.is_null()
        || notification.size_of_image as usize <= ENTRY_POINT_RVA
    {
        return;
    }
    let Some(name) = title_image_name(notification) else { return };
    if ATTACHED_TO_TITLE.swap(true, Ordering::AcqRel) {
        return;
    }
    let base = notification.dll_base as usize;
    let size = notification.size_of_image as usize;
    IMAGE_BASE.store(base, Ordering::Release);
    IMAGE_SIZE.store(size, Ordering::Release);
    mod_log!("loader: detected mapped title '{name}' at {base:#x}, SizeOfImage={size:#x}");
    match unsafe { install_entry_hook(base, base + ENTRY_POINT_RVA, on_title_entry) } {
        Ok(()) => mod_log!("loader: armed EntryPoint trampoline at {:#x}", base + ENTRY_POINT_RVA),
        Err(e) => mod_log!("FATAL: EntryPoint trampoline rejected: {e}"),
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "system" fn DllMain(module: *mut c_void, reason: u32, _reserved: *mut c_void) -> i32 {
    if reason == DLL_PROCESS_ATTACH {
        unsafe { DisableThreadLibraryCalls(module) };
        let mut filename = [0u16; 1024];
        let n = unsafe { GetModuleFileNameW(module, filename.as_mut_ptr(), filename.len() as u32) } as usize;
        if n > 0 && n < filename.len() {
            let path = PathBuf::from(String::from_utf16_lossy(&filename[..n]));
            if let Some(dir) = path.parent() {
                let dir = dir.to_path_buf();
                let _ = LOG_PATH.set(dir.join("gtavi_zhhk_native.log"));
                let _ = MOD_DIR.set(dir);
                mod_log!("loader: DLL_PROCESS_ATTACH pid={} dll={}", std::process::id(), path.display());
            }
        }
        let ntdll_name: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
        let ntdll = unsafe { GetModuleHandleW(ntdll_name.as_ptr()) };
        if ntdll.is_null() {
            mod_log!("FATAL: ntdll not found");
            return 1;
        }
        let proc = unsafe { GetProcAddress(ntdll, b"LdrRegisterDllNotification\0".as_ptr()) };
        if proc.is_null() {
            mod_log!("FATAL: LdrRegisterDllNotification not found");
            return 1;
        }
        let register: LdrRegisterDllNotificationFn = unsafe { std::mem::transmute(proc) };
        let mut cookie: *mut c_void = std::ptr::null_mut();
        let status = unsafe { register(0, on_dll_notify, std::ptr::null_mut(), &mut cookie) };
        mod_log!("loader: notification armed status={status:#010x}");
    } else if reason == DLL_PROCESS_DETACH && ENTRY_RAN.load(Ordering::Acquire) {
        mod_log!("loader: process detach; final {}", counters_line());
    }
    1
}
