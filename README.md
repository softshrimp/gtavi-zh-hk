![GTA VI 繁體中文・香港｜柔軟的蝦](assets/readme-cover-zh-hk.png)

# GTA VI 香港繁體中文 · VODKA 原生 MOD

**柔軟的蝦**　·　香港繁體中文 `zh-Hant-HK`　·　Xbox Series 1.0.2.1 PC 移植：VODKA 0.7.5／0.7.7　·　[原生 MOD 下載](https://github.com/softshrimp/gtavi-zh-hk/releases/tag/v1.1.0-vodka-native.1)

以香港書面語為主，按角色、場景和功能加入適當的本地用語。原生 MOD 直接替換遊戲讀取到的官方台繁字串，使用原有中文字體，保留控制碼，不改遊戲檔案、存檔、VODKA、shader 或顯示驅動。

**版本 1.1.0 是預先發布版。VODKA 0.7.5 現時為推薦遊玩基線。** 官方 0.7.5 的實際日誌已確認 MOD 載入、兩個讀取點啟用及原文完全吻合命中。全量映射及技術載入不等於語義定稿已通過獨立驗收；未經實機遇到的衝突或分支有明確標示，詳見[原生套件說明](native/README.md)。

## 下載

- [完整 ZIP：安裝 EXE、MOD DLL、全量文字套件及核對報告](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v1.1.0-vodka-native.1/GTA-VI-HK-Vodka-Native-v1.1.0.zip)
- [安裝器 EXE](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v1.1.0-vodka-native.1/Install-GTAVI-ZHHK.exe)、[MOD DLL](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v1.1.0-vodka-native.1/gtavi_zhhk_native.dll)、[全量文字套件](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v1.1.0-vodka-native.1/gtavi_zhhk.bin)
- [下載檔案 SHA-256](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v1.1.0-vodka-native.1/SHA256SUMS.txt)

建議下載完整 ZIP。安裝器、DLL 及 `.bin` 必須放在同一資料夾；只下載 EXE 不足以安裝。GitHub 的 Source code 壓縮檔只含源碼及文本紀錄，不含遊戲或文字套件二進位。

## VODKA 0.7.5 安裝

1. 關閉遊戲，把完整 ZIP 解壓到獨立資料夾。
2. 在該資料夾開啟 PowerShell。`--mods-dir` 指向 `vodka.exe` 旁的 `mods` 資料夾，不是 GTA VI 遊戲資料夾。

```powershell
.\Install-GTAVI-ZHHK.exe --mods-dir "D:\你的 VODKA 資料夾\mods"
```

3. 安裝器建立 `mods`，複製 `gtavi_zhhk_native.dll`、`gtavi_zhhk.bin` 及安裝清單，再逐個回讀 SHA-256。
4. 以官方繁體中文（台灣）字庫作基礎啟動 VODKA 0.7.5。原生日誌應有 `STATUS=ACTIVE hooks=2`，並記錄全量套件 `entries=529185 source_positions=579496`。

已安裝到 `%LOCALAPPDATA%\VODKA` 的版本可雙擊 EXE，用預設目標。狀態及卸載：

```powershell
.\Install-GTAVI-ZHHK.exe --status --mods-dir "D:\你的 VODKA 資料夾\mods"
.\Install-GTAVI-ZHHK.exe --uninstall --mods-dir "D:\你的 VODKA 資料夾\mods"
```

安裝器 1.1.0 支援官方 Windows x64 VODKA 0.7.5 及 0.7.7。它只安裝港繁資源；VODKA／D3D12 Runtime 須自行準備。VODKA 0.7.7 曾在本項目 AMD RX 6650 XT 測試機出現 GPU 閃退，完全關閉 MOD 仍重現；0.7.5 實玩回報正常並有上述載入證據。這是本機相容性結果，並非所有硬件的保證。若命令列版 0.7.5 顯示 `0x887E0003`，先完成該版本的 D3D12 Agility Runtime 設定。

## 全量映射與分支

套件由凍結 R7 港譯定稿生成，覆蓋 579,496 個位置。529,073 個主位置使用港譯，50,373 個原樣保留，50 個選擇器相關主列沿用官方文字。

| 項目 | 靜態核實數量 |
|---|---:|
| 已編碼鍵（主位置加淨增分支，去重後） | 529,185 |
| 共用 32-bit 雜湊的衝突 | 37 組、74 個位置 |
| 有分支的 parent／分支 | 272／775 |
| 已改寫分支 | 190（156 `SELECTOR_DELTA`、34 `PROPOSE`） |
| 原樣保留分支 | 585 |

執行時同時核對雜湊及完整官方台繁原文位元組，包括空格、U+00A0、時間及車輛名稱。衝突原文不明確時保留原文，不猜套另一行。完整分派、核對報告及限制見 [`native/README.md`](native/README.md)。

## 原生實作

[`native/src/lib.rs`](native/src/lib.rs) 在標題映像載入後，以已核實入口特徵安裝兩個讀取點：A/text 先呼叫遊戲原本解析，再按雜湊及原文查表；B/widget 直接按遊戲傳入的雜湊及原文查表。找不到已核實映像或入口特徵便不安裝。它是開源的 GPL-3.0-or-later 元件；官方 VODKA 0.7.5 與 0.7.7 的 native mod loader 相同，DLL 本體沿用已在兩版實測的 R7 二進位。新版只更新安裝器、支援說明、版本證據及發布包。

核對材料：[安裝器測試](native/installer_tests.txt)、[0.7.5 官方執行檔載入證據](native/runtime_evidence.json)、[全量解算模型核對](native/static_verification.json)、[套件回讀報告](native/pack_report.json)。已知限制：0.7.5 自動紀錄只到標題階段並命中 B/widget；已編排衝突及選擇器分支仍屬全量靜態核對，未宣稱自然遊玩逐條遇到。獨立 Claude／Agy 最終放行亦未宣稱完成。

---

## 舊版：PC 移植 Beta 1（LAR1 實驗路徑）

**柔軟的蝦**　·　香港繁體中文 `zh-Hant-HK`　·　[Beta 1 下載](https://github.com/softshrimp/gtavi-zh-hk/releases/tag/v0.1.0-beta.1)　·　[收錄範圍](#舊版收錄範圍)　·　[40 組翻譯對照](#40-組翻譯對照)　·　[安裝前](#舊版安裝前)

柔軟的蝦製作的非官方香港繁中語言包，以香港書面語為主，按角色和語境加入本地用語。適用目標為 Xbox Series 1.0.2.1 的 PC 移植測試環境，暫以 Vodka 為目標。只供 Windows 測試，不能直接安裝到 Xbox 主機。

**尚未通過實機驗收。** 已完成差異檔回讀及安裝器隔離測試。遊戲內的載入、字形、字幕、任務提示及 50 個指定案例的 63 個位置均未經實機驗證。全量語義覆核仍在進行。建議使用獨立測試副本。

### 舊版下載

- [直接下載 EXE 安裝程式](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/GTA-VI-HK-Beta1.exe)
- [下載完整 ZIP，內含 CMD、EXE 及說明](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/GTA-VI-HK-Beta1.zip)
- [SHA-256 校驗值](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/SHA256SUMS.txt)

GitHub 的 Source code 壓縮檔只含程式碼。EXE 內置香港繁中差異資源，未經數碼簽署。請先以 PowerShell 的 `Get-FileHash .\GTA-VI-HK-Beta1.exe` 核對下載檔案。

### 舊版收錄範圍

![Beta 1 共收錄 529,002 個替換鍵，包括 472,153 句對白、41,248 項介面文字、15,530 項社交內容及 71 個說話人名稱](assets/statistics-beta1-overview.svg)

以 579,496 個位置為基準。50,373 個位置沿用原值。另有 71 個位置共用同一識別碼但譯法有別，50 個位置會按條件顯示不同文字。為免套錯譯文，這 121 個位置暫時保留官方文字。

![十組香港用語的對照數字，保全改保安涉及 719 個字串，搞定改搞掂涉及 626 個字串](assets/statistics-beta1-hk.svg)

統計取自 Beta 1 安裝包實際收錄的字串。逐條比較官方繁中與港譯，原詞出現次數減少、對應港詞出現次數增加，才計入該組。同一句出現兩次「的士」也只計一次。一句可以同時涉及多組用詞。

### 40 組翻譯對照

「倒車」跟「掉頭」差一個動作，「走到梯子旁」跟「沿梯子爬下去」也會把人帶到不同地方。以下先列出影響玩家判斷的提示，再看人物怎樣說話，以及地圖上會出現哪些香港譯名。

> 以下涉及少量任務內容及粗口。為方便閱讀，表內隱去字幕時間和顏色碼，按鍵代碼以「〔按鍵〕」表示。遊戲檔保留原有代碼。不同地區的用詞各有習慣，表內亦收錄純粹為香港讀者調整的譯法。

#### 任務提示與操作（12 例）

| 英文原文 | 官方繁中（台灣） | 香港繁中（Beta 1） | 用意 |
|---|---|---|---|
| Back up! Reverse! Get us out of here! | 後退！快掉頭！帶我們出去！ | **倒車！快倒車！帶我們離開這裏！** | 倒車與掉頭是兩個動作。 |
| Pull the truck around back. | 把貨車反過來停。 | **把貨車開到屋後** | around back 指屋後，沒有指定車頭朝向。 |
| Go, get down that ladder. | 快，過去梯子那邊。 | **快，沿那道梯子爬下去** | 要沿梯子向下爬，走到旁邊還未完成。 |
| Let's take that ladder, drop in from the roof. | 走樓梯上去，從屋頂下降。 | **我們爬那條梯子上去，從屋頂下去** | ladder 是要爬的梯子。 |
| Get us in the air, pull back on the wheel! | 快起飛，把方向舵往後拉！ | **把駕駛盤往後拉，拉起機頭，快起飛！** | 說清楚拉動駕駛盤後機頭的反應。 |
| Dock's right there. Just gotta pull her up. | 碼頭就在那邊，直接拉上去就行。 | **碼頭就在那裏，把船靠過去泊好就行了** | 這裏的 her 指船，動作是靠泊。 |
| Level 1 | 等級 1 | **一樓** | 這個位置指樓層。 |
| Press 〔按鍵〕 to go to your items | 按 〔按鍵〕 前往物品所在位置 | **按〔按鍵〕切換至輪盤的物品頁** | 按鍵切換輪盤頁面，毋須前往地圖上的位置。 |
| Escort Sexyy Red to the dance floor | 護送 Sexyy Red 到專區 | **護送 Sexyy Red 到舞池** | 目的地是舞池。 |
| Open Nate's trunk | 打開內森的車廂 | **打開尼特的車尾箱** | trunk 指車尾箱。 |
| Remove Dr. Bill | 搬移比爾醫生 | **從車尾箱抬出比爾醫生** | 這一步要把人從車尾箱抬出來。 |
| Clear the cargo ship | 清空貨船 | **肅清貨船上的敵人** | 交代要處理的是船上的敵人。 |

#### 人物對白與語氣（10 例）

| 英文原文 | 官方繁中（台灣） | 香港繁中（Beta 1） |
|---|---|---|
| Damn it, we're fucked! This thing ain't movin'... | 可惡，我們慘了！這東西動不了了... | **頂，我們這次大鑊了！這東西動不了……** |
| You did not just touch my phone... you fucked up! | 你居然敢碰我的手機...你死定了！ | **你居然敢碰我的手機……這次你大鑊了！** |
| Could've been worse. Could've been one of us. | 本來情況可能更糟。搞不好死的是我們。 | **還算好彩，死的可能是我們其中一個** |
| Hang on, baby girl! Let momma handle this for ya. | 慢著，小寶貝！交給媽咪來處理吧。 | **等等，寶貝女！讓阿媽替你搞掂！** |
| Hey I got this! Does it not look like I got this? | 喂，我來處理！我看起來像不行嗎？ | **喂，我能搞掂！我看起來像搞不掂嗎？** |
| 'Ey, good shit, homie. You handled my light work! | 欸，幹得好，朋友。你幫了我一點小忙！ | **喂，好波，兄弟！你替我搞掂了這點小事！** |
| You better be able to back this shit up! | 你最好是別只會嘴炮！ | **你最好真有那個本事，別只會吹水！** |
| I thought you ran away! Come on, let's do it. | 我還以為你落跑了！來吧，繼續打。 | **我還以為你走佬了！來吧，繼續打** |
| Damn, you better at running than fighting! | 哇咧，你逃跑比打架還厲害！ | **頂，你走佬可比打架在行多了！** |
| Shit, that's the cops. Time to fucking go! | 靠，是警察，媽的該閃了！ | **頂，是差人！快點走佬！** |

#### 香港日常用語與介面（8 例）

| 英文原文 | 官方繁中（台灣） | 香港繁中（Beta 1） |
|---|---|---|
| Elevator | 電梯 | **升降機** |
| Motorcycle | 機車 | **電單車** |
| Police Station | 警察局 | **警署** |
| Taxi service | 計程車服務 | **的士服務** |
| Ice Cream | 冰淇淋 | **雪糕** |
| Tattoo Parlor | 刺青店 | **紋身店** |
| Pool Cue | 撞球桿 | **桌球棍** |
| Key Fob | 遙控鑰匙 | **車匙遙控器** |

#### 人名、街道與地標（10 例）

| 英文原文 | 官方繁中（台灣） | 香港繁中（Beta 1） |
|---|---|---|
| Wade Howard | 偉德．霍華 | **韋德．侯活** |
| Brian Heder | 布萊恩．黑德爾 | **拜仁．赫德** |
| Big Mike | 大邁克 | **大米高** |
| Vicki | 維琪 | **維姬** |
| Mandy | 曼蒂 | **文迪** |
| Vinewood Beach | 好麥塢沙灘 | **維恩活海灘** |
| Alligator Pear Ln | 鱷梨巷 | **牛油果徑** |
| Bush Ct | 布希小環路 | **布殊里** |
| Flamingo Island | 火鶴島 | **紅鶴島** |
| Watson Bay | 華森灣 | **屈臣灣** |

### 舊版安裝前

需要 Windows 10 或 11、.NET Framework 4.8、遊戲原有的繁體中文資源和已配置的相容文字載入器。載入器須支援 [LAR1](https://github.com/Tetn5/GTA6-Arabic/blob/main/tools/vodka_mod/src/packs.rs) 及自訂 pack_path。此包不含遊戲、Vodka、第三方 DLL 或字體。**只有 Vodka 並不足夠。** 安裝器只檢查指定檔名，不會驗證 DLL 來源、執行 DLL 或替你下載載入器。請勿將其他 DLL 改名冒充。

1. 關閉遊戲，備份測試副本的 mods 資料夾。確認裏面已有可信且相容的 `gta6_arabic_fr.dll`。
2. 雙擊 EXE，選「是」，選取上述 mods 資料夾，確認路徑。使用 ZIP 的話，先完整解壓，再雙擊 `Install-HK.cmd` 或 EXE。
3. 安裝器會新增 `zh-Hant-HK.lar1.bin` 及 `gta6_arabic_fr.ini`。已有同名檔案時會停止，不會覆寫。缺少相容環境時請暫緩安裝。
4. 選擇遊戲的繁體中文。若未見港譯，請檢查載入器日誌是否匹配 zh-TW、讀取 529,002 個鍵並沿用原生中文字體。未能確認兼容性時請移除本版。

### 舊版移除及命令列

關閉遊戲，雙擊 EXE，選「否」並選取原本的 mods 資料夾。只會移除與本版完全吻合的兩個檔案。若內容已修改，安裝器會停止，請先保留個人設定。

亦可在命令提示字元執行以下其中一行。請換上自己的資料夾路徑，CMD 和 EXE 須放在一起。

```bat
Install-HK.cmd --install "D:\Vodka\mods"
Install-HK.cmd --verify "D:\Vodka\mods"
Install-HK.cmd --uninstall "D:\Vodka\mods"
```

回傳碼 0 表示檔案操作成功，1 表示操作失敗，2 表示參數或檔案不齊。驗證只涵蓋兩個已安裝檔案。安裝器不會啟動遊戲。

### 回報問題

如發現問題，請在 Issues 提供遊戲及載入器版本、場景、重現步驟、實際文字及預期效果。請勿上載遊戲原檔、存檔或含私人資料的完整日誌。

### 舊版建置及測試

`Installer.cs` 為安裝器原始碼。可用已安裝的 Beta 1 差異檔重新建置。建置腳本會核對資源雜湊。測試腳本只在臨時目錄操作，使用空殼檔案測試載入器存在檢查，不會載入 DLL。

```powershell
.\Build.ps1 -Resource "D:\Vodka\mods\zh-Hant-HK.lar1.bin" -Output .\build
.\Test.ps1 -Package .\build
```

此非官方項目與 Rockstar Games、Take-Two Interactive 及相關商標持有人沒有隸屬關係。
