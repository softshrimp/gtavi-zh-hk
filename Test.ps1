param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference='Stop'
$folder=Join-Path ([IO.Path]::GetTempPath()) ('HK 測試 '+[guid]::NewGuid())
$null=New-Item -ItemType Directory -Path $folder
$exe=Join-Path $Package 'GTA-VI-HK-Beta1.exe'
$cmd=Join-Path $Package 'Install-HK.cmd'
function Assert-InstallerCode($mode,$expected,$useCmd){
 if($useCmd){
  & $cmd $mode $folder | Out-Null
  $result=$LASTEXITCODE
 } else {
  $result=(Start-Process -FilePath $exe -ArgumentList $mode,('"{0}"' -f $folder) -WindowStyle Hidden -Wait -PassThru).ExitCode
 }
 if($result -ne $expected){throw "$mode CMD=$useCmd got $result expected $expected"}
 Write-Output "OK $mode CMD=$useCmd exit=$result"
}
$bin=Join-Path $folder 'zh-Hant-HK.lar1.bin'
$ini=Join-Path $folder 'gta6_arabic_fr.ini'
$dll=Join-Path $folder 'gta6_arabic_fr.dll'
Assert-InstallerCode --install 1 $true
if(@(Get-ChildItem -LiteralPath $folder).Count){throw 'Unexpected writes'}
Assert-InstallerCode --stage 0 $false
if((Get-FileHash -LiteralPath $bin).Hash -ne 'dda6cb33172cfc0fd2060e7f00914cdc6e8290517e2394c818761bf4fd11230c'){throw 'Wrong data'}
Assert-InstallerCode --verify 0 $true
Assert-InstallerCode --stage 1 $true
$bytes=[IO.File]::ReadAllBytes($ini)
[IO.File]::AppendAllText($ini,'user-change')
Assert-InstallerCode --uninstall 1 $false
if(!(Test-Path -LiteralPath $bin) -or !([IO.File]::ReadAllText($ini).EndsWith('user-change'))){throw 'Modified files lost'}
[IO.File]::WriteAllBytes($ini,$bytes)
Assert-InstallerCode --uninstall 0 $true
[IO.File]::WriteAllText($dll,'test sentinel only')
Assert-InstallerCode --install 0 $true
Assert-InstallerCode --verify 0 $false
Assert-InstallerCode --install 1 $false
Assert-InstallerCode --uninstall 0 $false
if(@(Get-ChildItem -LiteralPath $folder).Count -ne 1 -or [IO.File]::ReadAllText($dll) -ne 'test sentinel only'){throw 'Unexpected residue'}
Remove-Item -LiteralPath $dll
Remove-Item -LiteralPath $folder
Write-Output 'PASS. Isolated file operations only. No loader executed.'
