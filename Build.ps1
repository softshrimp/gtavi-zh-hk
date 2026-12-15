param([Parameter(Mandatory)][string]$Resource,[Parameter(Mandatory)][string]$Output)
$ErrorActionPreference='Stop'
if((Get-FileHash -LiteralPath $Resource).Hash -ne 'dda6cb33172cfc0fd2060e7f00914cdc6e8290517e2394c818761bf4fd11230c'){throw 'Unexpected LAR1 file'}
$dest=[IO.Directory]::CreateDirectory($Output).FullName
$tmp=Join-Path $dest ('payload-'+[guid]::NewGuid()+'.gz')
try {
 $target=[IO.File]::Open($tmp,[IO.FileMode]::CreateNew)
 try {
  $gz=[IO.Compression.GZipStream]::new($target,[IO.Compression.CompressionMode]::Compress)
  try {$data=[IO.File]::OpenRead($Resource);try {$data.CopyTo($gz)} finally {$data.Dispose()}} finally {$gz.Dispose()}
 } finally {$target.Dispose()}
 & "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:winexe /optimize+ /codepage:65001 /reference:System.Windows.Forms.dll "/resource:$tmp,HK.gz" "/out:$dest\GTA-VI-HK-Beta1.exe" "$PSScriptRoot\Installer.cs"
 if($LASTEXITCODE -ne 0){throw 'Compilation failed'}
 Copy-Item -LiteralPath "$PSScriptRoot\Install-HK.cmd" -Destination $dest
} finally {if(Test-Path -LiteralPath $tmp){Remove-Item -LiteralPath $tmp}}
