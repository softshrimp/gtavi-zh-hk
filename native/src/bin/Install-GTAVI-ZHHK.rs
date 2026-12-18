//! Offline installer and rollback utility for the VODKA native zh-Hant-HK mod.

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

const VERSION: &str = "1.1.0";
const DLL_NAME: &str = "gtavi_zhhk_native.dll";
const PACK_NAME: &str = "gtavi_zhhk.bin";
const MANIFEST_NAME: &str = "gtavi_zhhk_install.json";
const DLL_SHA256: &str = "e023b15da29dd187b3661855e6250ef3983e6e1e3448052be1a5d09ab11fdf77";
const PACK_SHA256: &str = "857aea5bee54afa9c74e6eeb8ea18296d8ecdc3fb0758ea38355ba73f1ea9dc1";
const DLL_LEN: u64 = 287232;
const PACK_LEN: u64 = 59383708;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Install,
    Uninstall,
    Status,
}

struct Options {
    mode: Mode,
    mods_dir: Option<PathBuf>,
    force: bool,
}

fn usage() {
    println!(
        "GTA VI 1.0.2.1 zh-Hant-HK / VODKA native mod installer {VERSION}

用法：
  Install-GTAVI-ZHHK.exe
      安裝到 %LOCALAPPDATA%\\VODKA\\mods。
  Install-GTAVI-ZHHK.exe --mods-dir <資料夾>
      安裝到指定 mods 資料夾。
  Install-GTAVI-ZHHK.exe --status [--mods-dir <資料夾>]
      核對已安裝檔案及 SHA-256。
  Install-GTAVI-ZHHK.exe --uninstall [--mods-dir <資料夾>]
      移除本安裝器建立且雜湊仍吻合的檔案。

選項：
  --force    備份並替換不同版本的同名檔案。
  --help     顯示本說明。

請保持 Install-GTAVI-ZHHK.exe、{DLL_NAME} 及 {PACK_NAME} 在同一資料夾。
支援官方 Windows x64 VODKA 0.7.5 及 0.7.7。0.7.5 可攜版請用 --mods-dir 指向 vodka.exe 旁的 mods 資料夾；
已安裝版本一般使用預設 %LOCALAPPDATA%\\VODKA\\mods。
遊戲使用官方繁體中文（台灣）作基礎語系。關閉遊戲後安裝，再啟動 VODKA。"
    );
}

fn parse() -> Result<Options, String> {
    let mut mode = Mode::Install;
    let mut mods_dir = None;
    let mut force = false;
    let mut args = env::args_os().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_string_lossy().as_ref() {
            "--help" | "-h" | "/?" => {
                usage();
                std::process::exit(0);
            }
            "--uninstall" => mode = Mode::Uninstall,
            "--status" => mode = Mode::Status,
            "--force" => force = true,
            "--mods-dir" => {
                let value = args.next().ok_or("--mods-dir 需要資料夾路徑")?;
                mods_dir = Some(PathBuf::from(value));
            }
            other => return Err(format!("不認識的參數：{other}")),
        }
    }
    if force && mode != Mode::Install {
        return Err("--force 只可用於安裝".to_owned());
    }
    Ok(Options {
        mode,
        mods_dir,
        force,
    })
}

fn default_mods_dir() -> Result<PathBuf, String> {
    if let Some(value) = env::var_os("GTAVI_ZHHK_MODS_DIR").filter(|v| !v.is_empty()) {
        return Ok(PathBuf::from(value));
    }
    let local = env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .ok_or("找不到 LOCALAPPDATA；請用 --mods-dir 指定資料夾")?;
    let vodka = PathBuf::from(local).join("VODKA");
    if !vodka.is_dir() {
        return Err(format!(
            "找不到 VODKA 安裝資料夾 {}；請先安裝 VODKA，或用 --mods-dir 指定資料夾",
            vodka.display()
        ));
    }
    Ok(vodka.join("mods"))
}

fn sha256(data: &[u8]) -> [u8; 32] {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4,
        0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe,
        0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f,
        0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7,
        0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc,
        0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b,
        0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116,
        0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
        0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab,
        0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut tail = Vec::with_capacity(128);
    tail.extend_from_slice(data);
    tail.push(0x80);
    while tail.len() % 64 != 56 {
        tail.push(0);
    }
    tail.extend_from_slice(&bit_len.to_be_bytes());
    for block in tail.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(block[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        for (slot, value) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(value);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn file_hash(path: &Path) -> Result<(u64, String), String> {
    let bytes = fs::read(path).map_err(|e| format!("讀取 {} 失敗：{e}", path.display()))?;
    Ok((bytes.len() as u64, hex(&sha256(&bytes))))
}

fn verify_payload(path: &Path, expected_hash: &str, expected_len: u64) -> Result<(), String> {
    let (len, hash) = file_hash(path)?;
    if len != expected_len || hash != expected_hash {
        return Err(format!(
            "{} 長度或 SHA-256 不符；拒絕安裝。\n  預期 {expected_len} bytes / {expected_hash}\n  實際 {len} bytes / {hash}",
            path.display()
        ));
    }
    Ok(())
}

fn payload_dir() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| format!("找不到安裝器路徑：{e}"))?;
    exe.parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "安裝器路徑沒有上層資料夾".to_owned())
}

fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), String> {
    let file_name = target.file_name().unwrap_or_default().to_string_lossy();
    let temp = target.with_file_name(format!(".{file_name}.zhhk-tmp-{}", std::process::id()));
    let result = (|| -> Result<(), String> {
        let mut file = fs::File::create(&temp).map_err(|e| format!("建立 {} 失敗：{e}", temp.display()))?;
        file.write_all(bytes).map_err(|e| format!("寫入 {} 失敗：{e}", temp.display()))?;
        file.sync_all().map_err(|e| format!("同步 {} 失敗：{e}", temp.display()))?;
        drop(file);
        fs::rename(&temp, target).map_err(|e| format!("替換 {} 失敗：{e}", target.display()))
    })();
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

fn manifest_bytes() -> Vec<u8> {
    let timestamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    format!(
        "{{\n  \"product\": \"GTA VI 1.0.2.1 zh-Hant-HK native resource for VODKA 0.7.5 and 0.7.7\",\n  \"installer_version\": \"{VERSION}\",\n  \"desktop_spec\": \"Xbox Series 1.0.2.1 (larp image b99f876b74d4a77f)\",\n  \"installed_unix_seconds\": {timestamp},\n  \"files\": [\n    {{\"name\": \"{DLL_NAME}\", \"sha256\": \"{DLL_SHA256}\", \"bytes\": {DLL_LEN}}},\n    {{\"name\": \"{PACK_NAME}\", \"sha256\": \"{PACK_SHA256}\", \"bytes\": {PACK_LEN}}}\n  ]\n}}\n"
    )
    .into_bytes()
}

fn install(options: &Options, dir: &Path) -> Result<(), String> {
    let source_dir = payload_dir()?;
    let dll_source = source_dir.join(DLL_NAME);
    let pack_source = source_dir.join(PACK_NAME);
    verify_payload(&dll_source, DLL_SHA256, DLL_LEN)?;
    verify_payload(&pack_source, PACK_SHA256, PACK_LEN)?;
    fs::create_dir_all(dir).map_err(|e| format!("建立 {} 失敗：{e}", dir.display()))?;
    let dll_target = dir.join(DLL_NAME);
    let pack_target = dir.join(PACK_NAME);
    let manifest_target = dir.join(MANIFEST_NAME);
    let mut different = Vec::new();
    for (name, target, expected_hash) in [
        (DLL_NAME, &dll_target, DLL_SHA256),
        (PACK_NAME, &pack_target, PACK_SHA256),
    ] {
        if target.exists() {
            let (_len, hash) = file_hash(target)?;
            if hash != expected_hash {
                different.push((name, target.clone(), hash));
            }
        }
    }
    if !different.is_empty() && !options.force {
        for (name, path, hash) in &different {
            eprintln!("同名檔案 {name} 已存在，但 SHA-256 不同：{hash}\n  {}", path.display());
        }
        return Err("未覆寫任何檔案。確認要備份並替換時，請加 --force。".to_owned());
    }
    for (_name, path, _hash) in &different {
        let backup = path.with_file_name(format!(
            "{}.pre-zhhk.bak",
            path.file_name().unwrap_or_default().to_string_lossy()
        ));
        if backup.exists() {
            return Err(format!("備份檔已存在，未改動任何檔案：{}", backup.display()));
        }
    }
    // Verify all inputs before the first change to the destination.
    let dll_bytes = fs::read(&dll_source).map_err(|e| e.to_string())?;
    let pack_bytes = fs::read(&pack_source).map_err(|e| e.to_string())?;
    if different.is_empty() {
        println!("VODKA mods 資料夾：{}", dir.display());
        println!("{DLL_NAME}：已安裝，SHA-256 吻合。");
        println!("{PACK_NAME}：已安裝，SHA-256 吻合。");
    } else {
        for (_name, path, _hash) in &different {
            let backup = path.with_file_name(format!(
                "{}.pre-zhhk.bak",
                path.file_name().unwrap_or_default().to_string_lossy()
            ));
            fs::rename(path, &backup).map_err(|e| format!("備份 {} 失敗：{e}", path.display()))?;
        }
    }
    for (target, bytes, expected_hash, expected_len) in [
        (&dll_target, &dll_bytes, DLL_SHA256, DLL_LEN),
        (&pack_target, &pack_bytes, PACK_SHA256, PACK_LEN),
    ] {
        if !target.exists() {
            write_atomic(target, bytes)?;
        }
        let (len, hash) = file_hash(target)?;
        if len != expected_len || hash != expected_hash {
            return Err(format!("安裝後回讀失敗：{}", target.display()));
        }
        println!("已安裝並回讀核實 {} ({len} bytes, SHA-256 {hash})", target.display());
    }
    write_atomic(&manifest_target, &manifest_bytes())?;
    println!("\n完成。關閉遊戲後重新啟動 VODKA；遊戲以官方繁體中文（台灣）字庫作基礎。");
    println!("執行 --uninstall 可移除本安裝器寫入的檔案。");
    Ok(())
}

fn status(dir: &Path) -> Result<(), String> {
    let mut all_ok = true;
    for (name, expected_hash, expected_len) in [
        (DLL_NAME, DLL_SHA256, DLL_LEN),
        (PACK_NAME, PACK_SHA256, PACK_LEN),
    ] {
        let path = dir.join(name);
        if !path.is_file() {
            println!("{name}: 未安裝");
            all_ok = false;
            continue;
        }
        let (len, hash) = file_hash(&path)?;
        if len == expected_len && hash == expected_hash {
            println!("{name}: 已安裝，SHA-256 吻合 ({len} bytes)");
        } else {
            println!("{name}: 檔案不同 ({len} bytes, SHA-256 {hash})");
            all_ok = false;
        }
    }
    println!("mods 資料夾：{}", dir.display());
    if all_ok { Ok(()) } else { Err("安裝狀態不完整或版本不同".to_owned()) }
}

fn uninstall(dir: &Path) -> Result<(), String> {
    let manifest = dir.join(MANIFEST_NAME);
    if !manifest.is_file() {
        return Err(format!("找不到本安裝器的清單 {}；未移除任何檔案。", manifest.display()));
    }
    for (name, expected_hash, expected_len) in [
        (DLL_NAME, DLL_SHA256, DLL_LEN),
        (PACK_NAME, PACK_SHA256, PACK_LEN),
    ] {
        let path = dir.join(name);
        if !path.exists() {
            println!("{name}: 已不存在");
            continue;
        }
        let (len, hash) = file_hash(&path)?;
        if len == expected_len && hash == expected_hash {
            fs::remove_file(&path).map_err(|e| format!("移除 {} 失敗：{e}", path.display()))?;
            println!("已移除 {name}");
        } else {
            return Err(format!(
                "{name} 的 SHA-256 已改變；保留檔案，停止移除。請先確認是否由其他版本更新。"
            ));
        }
    }
    fs::remove_file(&manifest).map_err(|e| format!("移除安裝清單失敗：{e}"))?;
    println!("已移除安裝清單。遊戲產生的 gtavi_zhhk_native.log 保留作核對紀錄。");
    Ok(())
}

fn run() -> Result<(), String> {
    let options = parse()?;
    let dir = match &options.mods_dir {
        Some(path) => {
            if path.as_os_str().is_empty() {
                return Err("--mods-dir 路徑為空".to_owned());
            }
            path.clone()
        }
        None => default_mods_dir()?,
    };
    match options.mode {
        Mode::Install => install(&options, &dir),
        Mode::Status => status(&dir),
        Mode::Uninstall => uninstall(&dir),
    }
}

fn main() -> ExitCode {
    let _ = io::stdout().flush();
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("錯誤：{message}");
            ExitCode::from(1)
        }
    }
}
