# Package extension/ into a clean Chrome Web Store .zip (excluding docs/temp files)
$ErrorActionPreference = "Stop"
$Root = Split-Path -Parent $PSScriptRoot
$ExtDir = Join-Path $Root "extension"
$Manifest = Get-Content (Join-Path $ExtDir "manifest.json") -Raw | ConvertFrom-Json
$Version = $Manifest.version
$OutDir = Join-Path $Root "dist"
$ZipPath = Join-Path $OutDir "orbiter-harness-extension-v$Version.zip"
$Stage = Join-Path $env:TEMP "orbiter-harness-ext-stage"

if (Test-Path $Stage) { Remove-Item $Stage -Recurse -Force }
New-Item -ItemType Directory -Force -Path $Stage, $OutDir | Out-Null

Copy-Item (Join-Path $ExtDir "*") $Stage -Recurse -Force
Remove-Item (Join-Path $Stage "CHROMEWEBSTORE.md") -Force -ErrorAction SilentlyContinue
if (Test-Path $ZipPath) { Remove-Item $ZipPath -Force }

Compress-Archive -Path (Join-Path $Stage "*") -DestinationPath $ZipPath
Remove-Item $Stage -Recurse -Force

Write-Host "Packaged clean CWS archive: $ZipPath ($((Get-Item $ZipPath).Length) bytes)" -ForegroundColor Green
