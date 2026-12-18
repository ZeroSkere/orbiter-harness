//! Self-contained Windows installer for Orbiter Harness + Orbiter CLI (`orbiter-harness-setup.exe`).
//! Installs into %LOCALAPPDATA%\OrbiterHarness\bin, adds `orbiter`, `orb`, and `orbiter-harness`
//! to the user PATH, creates a Start Menu shortcut, and starts Orbiter Harness in the System Tray.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

#[cfg(all(windows, feature = "bundle-setup"))]
const HARNESS_EXE: &[u8] = include_bytes!("../../target/release/orbiter-harness.exe");

#[cfg(all(windows, feature = "bundle-setup"))]
const WEBVIEW2_DLL: &[u8] = include_bytes!("../../target/release/WebView2Loader.dll");

fn pause_on_exit() {
    println!("\nPress Enter to close...");
    let mut s = String::new();
    let _ = io::stdin().read_line(&mut s);
}

fn main() {
    if !cfg!(windows) {
        eprintln!("orbiter-harness-setup.exe is for Windows. On macOS/Linux run:");
        eprintln!("  curl -fsSL https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.sh | sh");
        std::process::exit(1);
    }

    println!();
    println!("  ORBITER HARNESS v0.6.0 — Windows Setup");
    println!("  Autonomous Coding-Agent CLI + Desktop Harness (100% Rust)");
    println!("  ---------------------------------------------------------");

    let local_app_data = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("AppData")
            .join("Local")
            .to_string_lossy()
            .to_string()
    });
    let bin_dir = PathBuf::from(&local_app_data)
        .join("OrbiterHarness")
        .join("bin");

    println!("  [1/5] Stopping any running Orbiter Harness instance...");
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-Process -Name 'orbiter-harness' -ErrorAction SilentlyContinue | Stop-Process -Force -ErrorAction SilentlyContinue",
        ])
        .status();
    std::thread::sleep(std::time::Duration::from_millis(300));

    if let Err(e) = fs::create_dir_all(&bin_dir) {
        eprintln!("  ERROR: Failed to create {}: {e}", bin_dir.display());
        pause_on_exit();
        std::process::exit(1);
    }

    let exe_dest = bin_dir.join("orbiter-harness.exe");
    let dll_dest = bin_dir.join("WebView2Loader.dll");

    println!("  [2/5] Installing binaries into {}...", bin_dir.display());
    #[cfg(all(windows, feature = "bundle-setup"))]
    {
        if let Err(e) = fs::write(&exe_dest, HARNESS_EXE) {
            eprintln!("  ERROR: Failed to write orbiter-harness.exe: {e}");
            pause_on_exit();
            std::process::exit(1);
        }
        if let Err(e) = fs::write(&dll_dest, WEBVIEW2_DLL) {
            eprintln!("  ERROR: Failed to write WebView2Loader.dll: {e}");
            pause_on_exit();
            std::process::exit(1);
        }
    }

    #[cfg(not(all(windows, feature = "bundle-setup")))]
    {
        let current_dir = std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));
        let src_exe = current_dir.join("orbiter-harness.exe");
        let src_dll = current_dir.join("WebView2Loader.dll");
        if src_exe.exists() {
            let _ = fs::copy(&src_exe, &exe_dest);
            if src_dll.exists() {
                let _ = fs::copy(&src_dll, &dll_dest);
            }
        } else {
            eprintln!("  ERROR: Setup binary built without --features bundle-setup and no adjacent orbiter-harness.exe found.");
            pause_on_exit();
            std::process::exit(1);
        }
    }

    println!("  [3/5] Creating global CLI shims (orbiter, orb)...");
    let shim = "@echo off\r\nif \"%~1\"==\"\" (\r\n  \"%~dp0orbiter-harness.exe\" cli --agent\r\n) else (\r\n  \"%~dp0orbiter-harness.exe\" %*\r\n)\r\n";
    let _ = fs::write(bin_dir.join("orbiter.cmd"), shim);
    let _ = fs::write(bin_dir.join("orb.cmd"), shim);

    println!("  [4/5] Adding to user PATH and creating Start Menu shortcut...");
    let bin_str = bin_dir.to_string_lossy().replace('\'', "''");
    let exe_str = exe_dest.to_string_lossy().replace('\'', "''");
    let ps_script = format!(
        r#"
$bin = '{bin_str}'
$exe = '{exe_str}'
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
$parts = ($cur -split ';') | Where-Object {{ $_ -and ($_ -ne $bin) }}
$next = ($bin + ';' + ($parts -join ';'))
[Environment]::SetEnvironmentVariable('Path', $next, 'User')

try {{
  $wsh = New-Object -ComObject WScript.Shell
  $startMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Orbiter Harness.lnk'
  $sc = $wsh.CreateShortcut($startMenu)
  $sc.TargetPath = $exe
  $sc.Arguments = 'app'
  $sc.WorkingDirectory = $env:USERPROFILE
  $sc.Description = 'Orbiter Harness — Autonomous Coding Agent & Multi-Subscription Orchestrator'
  $sc.Save()
}} catch {{}}
"#
    );
    let _ = Command::new("powershell")
        .args(["-NoProfile", "-Command", &ps_script])
        .status();

    println!("  [5/5] Launching Orbiter Harness in System Tray...");
    let _ = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Start-Process -FilePath '{exe_str}' -ArgumentList 'app','--background' -WindowStyle Hidden"),
        ])
        .status();

    println!();
    println!("  Installation complete!");
    println!("  - Open any new CMD or PowerShell and run:  orbiter");
    println!("  - Or run a persistent coding loop:         orbiter loop \"fix tests\" --until \"cargo test\"");
    println!("  - Desktop app is running in your Windows System Tray (127.0.0.1:4747).");
    let _ = io::stdout().flush();

    if !std::env::args().any(|a| a == "--silent" || a == "-s") {
        pause_on_exit();
    }
}
