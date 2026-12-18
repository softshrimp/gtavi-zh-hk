# GTA VI 1.0.2.1 繁體中文（香港）VODKA 原生 MOD

版本 1.1.0，支援官方 Windows x64 VODKA 0.7.5 及 0.7.7。0.7.5 是現時推薦的遊玩基線。MOD 直接改寫遊戲讀取到的字串，不修改遊戲檔案、字體、存檔、VODKA 執行檔或 shader。

本目錄保存原生源碼、建置輸入及發布核對報告。大型文字套件 `gtavi_zhhk.bin`、已編譯 DLL 及安裝 EXE 置於 GitHub Releases，不納入 Git 歷史。以下安裝路徑以已解壓的發布 ZIP 為準。

## 下載與安裝

完整 ZIP 已包含安裝器、MOD DLL、全量文字套件、授權及核對報告。解壓整個資料夾後才安裝，不要把 EXE 單獨移走。

### VODKA 0.7.5 可攜版

目標資料夾是 `vodka.exe` 所在的 VODKA 資料夾，不是 GTA VI 遊戲資料夾。

```powershell
.\Install-GTAVI-ZHHK.exe --mods-dir "D:\你的 VODKA 資料夾\mods"
```

例如：

```powershell
.\Install-GTAVI-ZHHK.exe --mods-dir "D:\Downloads\GTA-VI-SteamRIP.com\vodka-win64\mods"
```

安裝器會建立 `mods` 資料夾，寫入 `gtavi_zhhk_native.dll`、`gtavi_zhhk.bin` 及安裝清單，再逐個回讀 SHA-256。完成後關閉遊戲，以官方繁體中文（台灣）字庫作基礎重新啟動 VODKA 0.7.5。

### 已安裝的 VODKA

雙擊 `Install-GTAVI-ZHHK.exe`，或直接執行而不加參數，會安裝至 `%LOCALAPPDATA%\VODKA\mods`。於 VODKA 的 Mods 頁按 Refresh，清單應見到 `gtavi_zhhk_native.dll`，然後按 Play。

若使用 VODKA 的 Extra mods folder，請把 `--mods-dir` 指向該資料夾；它會被優先搜尋。安裝前先關閉遊戲。

### 狀態、更新及卸載

```powershell
.\Install-GTAVI-ZHHK.exe --status --mods-dir "D:\你的 VODKA 資料夾\mods"
.\Install-GTAVI-ZHHK.exe --uninstall --mods-dir "D:\你的 VODKA 資料夾\mods"
```

安裝器 1.1.0 的 DLL 及文字套件與 R7 相同。若目標已有相同檔案，重裝會核對雜湊，不會重寫。同名但內容不同時會拒絕覆寫；確認由舊版更新時可加 `--force`，原檔會保留為 `.pre-zhhk.bak`。卸載只會移除 SHA-256 仍完全吻合的受管檔案，保留 MOD 日誌及備份。

## 支援版本

| 元件 | 已核實版本 |
|---|---|
| VODKA | 官方 Windows x64 0.7.5；0.7.7 已有 R7 載入及替換紀錄 |
| 遊戲 | Xbox Series 1.0.2.1，映像 `larp-image-b99f876b74d4a77f.dll`，SizeOfImage `0x0b06d000` |
| 文字基礎 | 官方繁體中文（台灣）`zh-TW`；不改用 GTA V 字體 |

本機的官方 VODKA 0.7.5 執行檔 SHA-256 為 `515e2af1bbc04fd883da3e09d1cadbeea08d98d00512f2847443d778a55262d`。在 0.7.5 的獨立目錄測試中，VODKA 日誌記錄 `vodka::mods: mod loaded`，MOD 日誌記錄 `STATUS=ACTIVE hooks=2`、529,185 個 entries、來源 579,496 個 positions，以及實際 UI 讀取點命中。該次只觀察到標題階段，細節見 `runtime_evidence.json`。

VODKA 官方 README 將 NVIDIA RTX 列為已測試 Windows 配置，AMD Radeon 屬 experimental。本項目測試機曾於 0.7.7 出現 GPU device removal，關閉所有 MOD 後仍重現；使用者實玩 0.7.5 後回報可正常運行且 MOD 可用。所以本包以 0.7.5 為推薦基線。這是本機結果，並非對所有顯示卡、驅動或系統的保證。

若 0.7.5 命令列直接啟動時出現 `The D3D12 SDK version configuration of the host exe is invalid. (0x887E0003)`，先完成該 VODKA 版本的 Runtime／D3D12 Agility 安裝或使用可正常啟動的完整安裝目錄。此錯誤發生在 VODKA host 建立顯示裝置時，與港譯內容無關。本包不包含或修改 Microsoft、AMD、NVIDIA、Intel 或 VODKA 的執行檔。

## 全量映射

套件由凍結的 R7 港譯定稿建立，原始模型有 2,347 個原生表、579,496 個位置。

| R7 狀態 | 位置數 |
|---|---:|
| 港譯 `PROPOSE` | 529,073 |
| 原樣保留 `KEEP_ORIGINAL` | 50,373 |
| 選擇器相關 `HOLD_VARIANTS` 主列 | 50 |

`gtavi_zhhk.bin` 有 529,185 個已編碼鍵，覆蓋 529,073 個主位置及 112 個需要改字的分支後去重。每筆保留官方台繁原文字節指紋，回傳 UTF-8 指標供遊戲原有中文字體顯示。

### 雜湊衝突

R7 全庫有 37 組、74 個位置共用 32-bit 雜湊，每組兩個位置。套件為 37 組提供 71 個已編碼項目，其餘位置按 R7 結果保留原文。執行時同時核對雜湊及官方台繁原文：

- 原文指紋完全吻合：傳回該位置的港譯。
- 傳回的原字串已經等於港譯：原樣傳回，不重複改寫。
- 衝突組原文無法辨識：保留官方原文，不猜測，也不套用同組另一條譯文。

### 多分支位置

775 個分支分屬 272 個 parent。R7 的 190 個改寫分支（156 個 `SELECTOR_DELTA`、34 個 `PROPOSE`）及 585 個保留原文分支全部納入靜態核對。529,073 個主列映射加 190 個改寫分支映射，共 529,263 項需求；相同「原文指紋至港譯」去重後淨增 112 個分支記錄，總數 529,185。585 個保留原文的分支無須另加譯文記錄。

分支原文差異包括前後空格、不換行空格 U+00A0、時間及車輛名稱。分派使用完整原始位元組，不修剪空白，也不以長度相近猜測。

## 原生元件

MOD 在標題映像載入後安裝兩個讀取點：

- A/text：文字表查詢。先呼叫遊戲原本解析，再以雜湊及原文查港譯。
- B/widget：介面文字解析。以遊戲傳入的雜湊及原文查港譯。

程式只讀取套件、不寫入遊戲原表，也不修改存檔。DLL 在找不到已核實映像或入口特徵時會停止安裝讀取點。套件放於 DLL 同目錄；如把 DLL 移到別的資料夾，須同時移動 `gtavi_zhhk.bin`。

每次程序附加會在同目錄的 `gtavi_zhhk_native.log` 追加紀錄，包括映像、鉤子、載入數量、階段命中計數，以及最多 120 條特殊原文／結果指紋。一般原文保留或未命中未必有逐字紀錄。

## 驗證範圍

- `static_verification.json`：以凍結 R7 SQLite 對 579,496 個位置及 775 個分支作全量解算模型核對。
- `pack_report.json`：打包後回讀記錄、原文指紋、空白及控制碼。
- `installer_tests.txt`：新版安裝器 1.1.0 的乾淨安裝、重複安裝、狀態、卸載、衝突拒絕、備份替換、損壞套件拒絕實測。
- `runtime_evidence.json`：VODKA 0.7.5 的官方版本識別、MOD 實際載入、狀態、命中計數及其限制。

R7 的 0.7.7 紀錄曾顯示官方台繁亮度提示換成港譯。0.7.5 本次自動測試只到標題階段，日誌確認 B/widget 的原文完全吻合命中 3 次，未以截圖核對該次畫面的每一個字。已編排的衝突或選擇器分支在已知日誌仍屬靜態核實，未宣稱自然遊玩已全部遇到。全量映射、技術載入與語義定稿的獨立驗收不是同一回事；本包以預先發布版本提供，讓用家實測及回報。

## 套件內容

| 檔案 | 用途 |
|---|---|
| `Install-GTAVI-ZHHK.exe` | 安裝、狀態、強制備份替換及卸載 |
| `gtavi_zhhk_native.dll` | VODKA 原生 MOD |
| `gtavi_zhhk.bin` | 全量原文指紋及港譯資料 |
| `README.md` | 本說明 |
| `LICENSE.txt` | GPL-3.0-or-later |
| `SHA256SUMS.txt` | 套件檔案雜湊 |
| `pack_report.json`、`static_verification.json`、`runtime_evidence.json`、`installer_tests.txt` | 核對及實測紀錄 |

## 源碼建置

本發布以 Rust 1.100.1、`x86_64-pc-windows-gnu` 建置。DLL 無第三方 crate 依賴，Cargo 清單及鎖檔已列於本目錄。於 `native` 資料夾可執行 `cargo build --release` 建置 CDYLIB 及安裝器；安裝器內嵌 DLL、文字套件的大小及 SHA-256，重新建置 DLL 後須先更新 `src/bin/Install-GTAVI-ZHHK.rs` 的常數，再用重建的 DLL 及完整套件執行 `--mods-dir` 隔離測試。發布的 1.1.0 安裝器嵌有 R7 凍結 DLL 及套件雜湊，不重新編寫文字資料。

`src/lib.rs` 保留 R7 源碼原文，所以檔首註解只寫最初目標 VODKA 0.7.7。其後以同一份未改原始碼編譯的 R7 DLL 在官方 0.7.5 實測合格；發布包沒有重建或替換該 DLL。

此非官方項目與 Rockstar Games、Take-Two Interactive 或 VODKA 作者沒有隸屬關係。請勿上載遊戲原檔、存檔或含私人資料的完整日誌到公開 Issue。
