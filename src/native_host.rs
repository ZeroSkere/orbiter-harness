use crate::config::home_dir;
use anyhow::{anyhow, Context, Result};
use serde_json::{json, Value};
use std::io::{self, Read, Write};
use std::path::PathBuf;

pub const NATIVE_HOST_NAME: &str = "com.zeroskere.orbiter_harness";

/// Run Chrome Native Messaging Host loop (4-byte little-endian length-prefixed JSON on stdin/stdout).
/// Proxies messages from the Chrome extension directly to the local Orbiter Harness HTTP engine.
pub async fn run_native_host(port: u16) -> Result<()> {
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::new();
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();

    loop {
        let mut len_buf = [0u8; 4];
        if stdin.read_exact(&mut len_buf).is_err() {
            break;
        }
        let msg_len = u32::from_le_bytes(len_buf) as usize;
        if msg_len == 0 || msg_len > 10 * 1024 * 1024 {
            break;
        }
        let mut payload = vec![0u8; msg_len];
        if stdin.read_exact(&mut payload).is_err() {
            break;
        }
        let req: Value = serde_json::from_slice(&payload).unwrap_or_else(|_| json!({}));
        let reply = handle_native_message(&client, &base, req).await;
        write_native_message(&mut stdout, &reply)?;
    }
    Ok(())
}

async fn handle_native_message(client: &reqwest::Client, base: &str, msg: Value) -> Value {
    let kind = msg.get("type").and_then(|v| v.as_str()).unwrap_or("");
    match kind {
        "ping" => json!({ "ok": true, "host": NATIVE_HOST_NAME, "version": env!("CARGO_PKG_VERSION") }),
        "heartbeat" => {
            let body = msg.get("payload").cloned().unwrap_or_else(|| json!({}));
            match client.post(format!("{base}/api/browser/heartbeat")).json(&body).send().await {
                Ok(r) if r.status().is_success() => json!({ "ok": true }),
                Ok(r) => json!({ "ok": false, "error": format!("HTTP {}", r.status()) }),
                Err(e) => json!({ "ok": false, "error": e.to_string() }),
            }
        }
        "poll" => match client.get(format!("{base}/api/browser/commands")).send().await {
            Ok(r) => r.json::<Value>().await.unwrap_or_else(|_| json!({ "commands": [] })),
            Err(e) => json!({ "commands": [], "error": e.to_string() }),
        },
        "result" => {
            let body = msg.get("payload").cloned().unwrap_or_else(|| json!({}));
            match client.post(format!("{base}/api/browser/results")).json(&body).send().await {
                Ok(r) if r.status().is_success() => json!({ "ok": true }),
                Ok(r) => json!({ "ok": false, "error": format!("HTTP {}", r.status()) }),
                Err(e) => json!({ "ok": false, "error": e.to_string() }),
            }
        }
        other => json!({ "ok": false, "error": format!("unknown native message type '{other}'") }),
    }
}

fn write_native_message(stdout: &mut impl Write, val: &Value) -> Result<()> {
    let bytes = serde_json::to_vec(val)?;
    let len = (bytes.len() as u32).to_le_bytes();
    stdout.write_all(&len)?;
    stdout.write_all(&bytes)?;
    stdout.flush()?;
    Ok(())
}

/// Write Chrome/Edge Native Messaging host manifest and register it in Windows HKCU (or ~/.config on Unix).
pub fn install_native_host(extension_id: &str) -> Result<PathBuf> {
    let exe = std::env::current_exe().context("cannot determine current executable path")?;
    let host_dir = home_dir().join("native-host");
    std::fs::create_dir_all(&host_dir)?;

    #[cfg(windows)]
    let launcher_path = {
        let bat = host_dir.join("orbiter-harness-host.bat");
        std::fs::write(&bat, format!("@echo off\r\n\"{}\" native-host\r\n", exe.display()))?;
        bat
    };
    #[cfg(not(windows))]
    let launcher_path = {
        let sh = host_dir.join("orbiter-harness-host.sh");
        std::fs::write(&sh, format!("#!/bin/sh\nexec \"{}\" native-host\n", exe.display()))?;
        sh
    };

    let manifest_path = host_dir.join(format!("{NATIVE_HOST_NAME}.json"));
    let manifest = json!({
        "name": NATIVE_HOST_NAME,
        "description": "Orbiter Harness Native Messaging Host for Chromium Extension",
        "path": launcher_path.to_string_lossy(),
        "type": "stdio",
        "allowed_origins": [format!("chrome-extension://{extension_id}/")]
    });
    std::fs::write(&manifest_path, serde_json::to_string_pretty(&manifest)?)?;

    #[cfg(windows)]
    {
        for reg_key in [
            format!("HKCU\\Software\\Google\\Chrome\\NativeMessagingHosts\\{NATIVE_HOST_NAME}"),
            format!("HKCU\\Software\\Microsoft\\Edge\\NativeMessagingHosts\\{NATIVE_HOST_NAME}"),
        ] {
            let status = std::process::Command::new("reg")
                .args(["add", &reg_key, "/ve", "/t", "REG_SZ", "/d"])
                .arg(&manifest_path)
                .arg("/f")
                .status()
                .map_err(|e| anyhow!("failed to invoke reg.exe: {e}"))?;
            if !status.success() {
                anyhow::bail!("reg.exe failed for {reg_key}");
            }
        }
    }

    Ok(manifest_path)
}
