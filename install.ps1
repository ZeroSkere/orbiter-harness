# Orbiter Harness one-line installer for Windows x64
# 100% Rust multi-subscription agent orchestrator for Antigravity

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12

$Utf8NoBom = New-Object System.Text.UTF8Encoding $false
$Repo = "ZeroSkere/orbiter-harness"
$PluginDir = Join-Path $env:USERPROFILE ".gemini\config\plugins\orbiter-harness"
$BinDir = Join-Path $PluginDir "bin"
$SkillDir = Join-Path $PluginDir "skills\orbiter-harness"
$ExePath = Join-Path $BinDir "orbiter-harness.exe"
$ExePosix = $ExePath.Replace("\", "/")

Write-Host "`n  ORBITER HARNESS - Installing 100% Rust Antigravity Orchestrator..." -ForegroundColor DarkYellow

Get-Process -Name "orbiter-harness" -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 200

New-Item -ItemType Directory -Force -Path $BinDir, $SkillDir | Out-Null

$ReleaseUrl = "https://github.com/$Repo/releases/latest/download/orbiter-harness-windows-x64.exe"
$RawBase = "https://raw.githubusercontent.com/$Repo/main/antigravity-plugin"

Write-Host "  [1/4] Downloading orbiter-harness-windows-x64.exe..." -ForegroundColor Gray
try {
    Invoke-WebRequest -Uri $ReleaseUrl -OutFile $ExePath -UseBasicParsing
} catch {
    Write-Host "  Release binary not published yet. Building from source requires Rust (cargo install --git https://github.com/$Repo)." -ForegroundColor Yellow
    throw
}

Write-Host "  [2/4] Downloading Antigravity plugin manifest & skill..." -ForegroundColor Gray
Invoke-WebRequest -Uri "$RawBase/plugin.json" -OutFile (Join-Path $PluginDir "plugin.json") -UseBasicParsing
Invoke-WebRequest -Uri "$RawBase/skills/orbiter-harness/SKILL.md" -OutFile (Join-Path $SkillDir "SKILL.md") -UseBasicParsing

Write-Host "  [3/4] Writing Antigravity MCP config..." -ForegroundColor Gray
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

Write-Host "  [4/4] Adding $BinDir to user PATH..." -ForegroundColor Gray
$UserPath = [Environment]::GetEnvironmentVariable("Path", "User")
if ($UserPath -notlike "*$BinDir*") {
    [Environment]::SetEnvironmentVariable("Path", "$UserPath;$BinDir", "User")
}

Write-Host "`n  Done! Run 'orbiter-harness doctor' or 'orbiter-harness app' in a new terminal.`n" -ForegroundColor Green
