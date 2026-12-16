use crate::config::GateConfig;
use anyhow::Result;
use serde::Serialize;
use std::path::Path;
use std::time::{Duration, Instant};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct GateOutcome {
    pub name: String,
    pub passed: bool,
    pub exit_code: i32,
    pub duration_ms: u64,
    pub output: String,
}

pub async fn run_gate(gate: &GateConfig, working_dir: &Path) -> Result<GateOutcome> {
    let start = Instant::now();
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args(["-NoProfile", "-Command", &gate.command]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", &gate.command]);
        c
    };
    cmd.current_dir(working_dir);

    let fut = cmd.output();
    match tokio::time::timeout(Duration::from_secs(gate.timeout_secs), fut).await {
        Ok(Ok(out)) => {
            let stdout = String::from_utf8_lossy(&out.stdout);
            let stderr = String::from_utf8_lossy(&out.stderr);
            let combined = format!("{stdout}\n{stderr}").trim().to_string();
            Ok(GateOutcome {
                name: gate.name.clone(),
                passed: out.status.success(),
                exit_code: out.status.code().unwrap_or(-1),
                duration_ms: start.elapsed().as_millis() as u64,
                output: truncate_output(&combined, 4000),
            })
        }
        Ok(Err(e)) => Ok(GateOutcome {
            name: gate.name.clone(),
            passed: false,
            exit_code: -1,
            duration_ms: start.elapsed().as_millis() as u64,
            output: format!("failed to start gate '{}': {e}", gate.command),
        }),
        Err(_) => Ok(GateOutcome {
            name: gate.name.clone(),
            passed: false,
            exit_code: 124,
            duration_ms: start.elapsed().as_millis() as u64,
            output: format!("gate timed out after {}s", gate.timeout_secs),
        }),
    }
}

fn truncate_output(s: &str, max_chars: usize) -> String {
    if s.len() <= max_chars {
        s.to_string()
    } else {
        let tail = &s[s.len().saturating_sub(max_chars)..];
        format!("...[truncated]...\n{tail}")
    }
}
