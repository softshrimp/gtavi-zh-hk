@echo off
setlocal DisableDelayedExpansion
if not exist "%~dp0GTA-VI-HK-Beta1.exe" (
 echo Extract all files first. GTA-VI-HK-Beta1.exe is required.
 exit /b 2
)
if "%~1"=="" (
 "%~dp0GTA-VI-HK-Beta1.exe"
) else (
 "%~dp0GTA-VI-HK-Beta1.exe" "%~1" "%~2"
)
set "rc=%errorlevel%"
if "%rc%"=="0" exit /b 0
echo Operation failed. Check the path, loader and existing files. Run the EXE for interactive help.
exit /b %rc%
