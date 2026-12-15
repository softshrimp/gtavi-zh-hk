# GTA VI 香港繁體中文 · Beta 1

柔軟的蝦製作的非官方香港繁中語言包，以香港書面語為主，按角色和語境加入本地用語。適用目標為 Xbox Series 1.0.2.1 的 PC 移植測試環境，暫以 Vodka 為目標。只供 Windows 測試，不能直接安裝到 Xbox 主機。

**尚未通過實機驗收。** 已完成差異檔回讀及安裝器隔離測試。遊戲內的載入、字形、字幕、任務提示及 50 個指定案例的 63 個位置均未經實機驗證。全量語義覆核仍在進行。建議使用獨立測試副本。

## 下載

- [直接下載 EXE 安裝程式](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/GTA-VI-HK-Beta1.exe)
- [下載完整 ZIP，內含 CMD、EXE 及說明](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/GTA-VI-HK-Beta1.zip)
- [SHA-256 校驗值](https://github.com/softshrimp/gtavi-zh-hk/releases/download/v0.1.0-beta.1/SHA256SUMS.txt)

GitHub 的 Source code 壓縮檔只含程式碼。EXE 內置香港繁中差異資源，未經數碼簽署。請先以 PowerShell 的 `Get-FileHash .\GTA-VI-HK-Beta1.exe` 核對下載檔案。

## 安裝前

需要 Windows 10 或 11、.NET Framework 4.8、遊戲原有的繁體中文資源和已配置的相容文字載入器。載入器須支援 [LAR1](https://github.com/Tetn5/GTA6-Arabic/blob/main/tools/vodka_mod/src/packs.rs) 及自訂 pack_path。此包不含遊戲、Vodka、第三方 DLL 或字體。**只有 Vodka 並不足夠。** 安裝器只檢查指定檔名，不會驗證 DLL 來源、執行 DLL 或替你下載載入器。請勿將其他 DLL 改名冒充。

1. 關閉遊戲，備份測試副本的 mods 資料夾。確認裏面已有可信且相容的 `gta6_arabic_fr.dll`。
2. 雙擊 EXE，選「是」，選取上述 mods 資料夾，確認路徑。使用 ZIP 的話，先完整解壓，再雙擊 `Install-HK.cmd` 或 EXE。
3. 安裝器會新增 `zh-Hant-HK.lar1.bin` 及 `gta6_arabic_fr.ini`。已有同名檔案時會停止，不會覆寫。缺少相容環境時請暫緩安裝。
4. 選擇遊戲的繁體中文。若未見港譯，請檢查載入器日誌是否匹配 zh-TW、讀取 529,002 個鍵並沿用原生中文字體。未能確認兼容性時請移除本版。

## 移除及命令列

關閉遊戲，雙擊 EXE，選「否」並選取原本的 mods 資料夾。只會移除與本版完全吻合的兩個檔案。若內容已修改，安裝器會停止，請先保留個人設定。

亦可在命令提示字元執行以下其中一行。請換上自己的資料夾路徑，CMD 和 EXE 須放在一起。

```bat
Install-HK.cmd --install "D:\Vodka\mods"
Install-HK.cmd --verify "D:\Vodka\mods"
Install-HK.cmd --uninstall "D:\Vodka\mods"
```

回傳碼 0 表示檔案操作成功，1 表示操作失敗，2 表示參數或檔案不齊。驗證只涵蓋兩個已安裝檔案。安裝器不會啟動遊戲。

## 覆蓋範圍

以 579,496 個位置為基準，差異包收錄 529,002 個鍵，50,373 個位置沿用原值。為避免替換錯誤，71 個跨表衝突位置及 50 個多分支位置暫時保留官方文字。部分場景可能仍見台灣用語。

如發現問題，請在 Issues 提供遊戲及載入器版本、場景、重現步驟、實際文字及預期效果。請勿上載遊戲原檔、存檔或含私人資料的完整日誌。

## 建置及測試

`Installer.cs` 為安裝器原始碼。可用已安裝的 Beta 1 差異檔重新建置。建置腳本會核對資源雜湊。測試腳本只在臨時目錄操作，使用空殼檔案測試載入器存在檢查，不會載入 DLL。

```powershell
.\Build.ps1 -Resource "D:\Vodka\mods\zh-Hant-HK.lar1.bin" -Output .\build
.\Test.ps1 -Package .\build
```

此非官方項目與 Rockstar Games、Take-Two Interactive 及相關商標持有人沒有隸屬關係。
