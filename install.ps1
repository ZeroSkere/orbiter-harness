# Orbiter Harness one-line installer for Windows x64
# Installs the native Desktop Harness (System Tray) + Autonomous Coding-Agent CLI (`orbiter`, `orb`, `orbiter-harness`)
# Usage: irm https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.ps1 | iex

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Utf8NoBom = New-Object System.Text.UTF8Encoding $false
$Repo = "ZeroSkere/orbiter-harness"
$BinDir = Join-Path $env:LOCALAPPDATA "OrbiterHarness\bin"
$PluginDir = Join-Path $env:USERPROFILE ".gemini\config\plugins\orbiter-harness"
$SkillDir = Join-Path $PluginDir "skills\orbiter-harness"
$ExePath = Join-Path $BinDir "orbiter-harness.exe"
$DllPath = Join-Path $BinDir "WebView2Loader.dll"
$ExePosix = $ExePath.Replace("\", "/")

Write-Host "`n  ORBITER HARNESS — Installing Autonomous Coding-Agent CLI & Desktop Harness..." -ForegroundColor Cyan

Get-Process -Name "orbiter-harness" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 250

New-Item -ItemType Directory -Force -Path $BinDir, $PluginDir, $SkillDir | Out-Null

$ZipUrl = "https://github.com/$Repo/releases/latest/download/orbiter-harness-windows-x64-portable.zip"
$ExeUrl = "https://github.com/$Repo/releases/latest/download/orbiter-harness-windows-x64.exe"
$RawBase = "https://raw.githubusercontent.com/$Repo/main/antigravity-plugin"

Write-Host "  [1/5] Downloading Orbiter Harness portable package..." -ForegroundColor Gray
$TmpZip = Join-Path $env:TEMP "orbiter-harness-portable.zip"
try {
    Invoke-WebRequest -Uri $ZipUrl -OutFile $TmpZip -UseBasicParsing
    Expand-Archive -Path $TmpZip -DestinationPath $BinDir -Force
    Remove-Item $TmpZip -Force -ErrorAction SilentlyContinue
} catch {
    Write-Host "  Portable zip unavailable, trying standalone exe..." -ForegroundColor Yellow
    Invoke-WebRequest -Uri $ExeUrl -OutFile $ExePath -UseBasicParsing
}

Write-Host "  [2/5] Creating global CLI commands (orbiter, orb, orbiter-harness)..." -ForegroundColor Gray
$Shim = "@echo off`r`nif `"%~1`"==`"`" (`r`n  `"%~dp0orbiter-harness.exe`" cli --agent`r`n) else (`r`n  `"%~dp0orbiter-harness.exe`" %*`r`n)`r`n"
[System.IO.File]::WriteAllText((Join-Path $BinDir "orbiter.cmd"), $Shim, $Utf8NoBom)
[System.IO.File]::WriteAllText((Join-Path $BinDir "orb.cmd"), $Shim, $Utf8NoBom)

Write-Host "  [3/5] Installing Antigravity plugin manifest & MCP config..." -ForegroundColor Gray
try {
    Invoke-WebRequest -Uri "$RawBase/plugin.json" -OutFile (Join-Path $PluginDir "plugin.json") -UseBasicParsing
    Invoke-WebRequest -Uri "$RawBase/skills/orbiter-harness/SKILL.md" -OutFile (Join-Path $SkillDir "SKILL.md") -UseBasicParsing
    $McpJson = @"
{
  "mcpServers": {
    "orbiter-harness": {
      "command": "$ExePosix",
      "args": ["mcp"]
    }
  }
}
"@
    [System.IO.File]::WriteAllText((Join-Path $PluginDir "mcp_config.json"), "$McpJson`n", $Utf8NoBom)
} catch {
    Write-Host "  (Skipped optional Antigravity plugin download)" -ForegroundColor DarkGray
}

Write-Host "  [4/5] Adding $BinDir to user PATH..." -ForegroundColor Gray
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
$Parts = ($UserPath -split ";") | Where-Object { $_ -and ($_ -ne $BinDir) }
$NewPath = ($BinDir + ";" + ($Parts -join ";"))
[Environment]::SetEnvironmentVariable("Path", $NewPath, "User")

Write-Host "  [5/5] Creating Start Menu shortcut & starting background tray..." -ForegroundColor Gray
try {
    $Wsh = New-Object -ComObject WScript.Shell
    $Sc = $Wsh.CreateShortcut((Join-Path $env:APPDATA "Microsoft\Windows\Start Menu\Programs\Orbiter Harness.lnk"))
    $Sc.TargetPath = $ExePath
    $Sc.Arguments = "app"
    $Sc.WorkingDirectory = $env:USERPROFILE
    $Sc.Save()
} catch {}

if (Test-Path $ExePath) {
    Start-Process -FilePath $ExePath -ArgumentList "app","--background" -WindowStyle Hidden
}

Write-Host "`n  Installed! Open a new CMD or PowerShell and run:" -ForegroundColor Green
Write-Host "    orbiter                                     # Launch Autonomous Coding-Agent CLI" -ForegroundColor White
Write-Host "    orbiter loop `"fix tests`" --until `"cargo test`"  # Persistent loop until verified" -ForegroundColor White
Write-Host "    orbiter app                                 # Open Desktop Harness UI`n" -ForegroundColor White
