use super::{detect_rate_limit_text, estimate_tokens, AdapterError, AdapterRequest, AdapterResponse};
use crate::config::SubscriptionProfile;
use std::path::Path;
use tokio::process::Command;

pub async fn check_cli_agent(profile: &SubscriptionProfile, cwd: &Path) -> (bool, String) {
    let Some(bin) = profile.command.as_deref() else {
        return (false, "No command configured on cli-agent profile".into());
    };
    match Command::new(bin)
        .arg("--version")
        .current_dir(cwd)
        .output()
        .await
    {
        Ok(out) if out.status.success() => (
            true,
            format!(
                "{bin} ready ({})",
                String::from_utf8_lossy(&out.stdout).trim()
            ),
        ),
        Ok(out) => (
            true,
            format!(
                "{bin} reachable (status {})",
                out.status.code().unwrap_or(-1)
            ),
        ),
        Err(e) => (false, format!("'{bin}' not found: {e}")),
    }
}

pub async fn run_cli_agent(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let bin = profile.command.as_deref().ok_or_else(|| {
        AdapterError::Unavailable(format!(
            "profile '{}' has no command configured",
            profile.name
        ))
    })?;

    let full_prompt = match &req.system_prompt {
        Some(sys) if !sys.trim().is_empty() => format!("{sys}\n\n{}", req.prompt),
        _ => req.prompt.clone(),
    };

    let mut cmd = Command::new(bin);
    cmd.current_dir(&req.working_dir);
    if let Some(dir) = &profile.profile_dir {
        if !dir.trim().is_empty() {
            cmd.env("HOME", dir);
            cmd.env("USERPROFILE", dir);
        }
    }
    for (k, v) in &profile.extra_env {
        cmd.env(k, v);
    }

    let mut prompt_injected = false;
    for arg in &profile.args {
        if arg.contains("{prompt}") {
            cmd.arg(arg.replace("{prompt}", &full_prompt));
            prompt_injected = true;
        } else {
            cmd.arg(arg);
        }
    }
    if !prompt_injected {
        cmd.arg(&full_prompt);
    }

    let out = cmd
        .output()
        .await
        .map_err(|e| AdapterError::Unavailable(format!("failed to launch '{bin}': {e}")))?;

    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let combined = format!("{stdout}\n{stderr}");

    if detect_rate_limit_text(&combined) {
        return Err(AdapterError::RateLimited {
            message: stderr.trim().to_string(),
            retry_after_secs: Some(profile.cooldown_secs),
        });
    }
    if !out.status.success() {
        return Err(AdapterError::Other(anyhow::anyhow!(
            "{bin} exited {}: {}",
            out.status,
            stderr.trim()
        )));
    }

    let output = stdout.trim().to_string();
    Ok(AdapterResponse {
        tokens_in: estimate_tokens(&full_prompt),
        tokens_out: estimate_tokens(&output),
        output,
        model_used: req
            .model_override
            .clone()
            .unwrap_or_else(|| profile.model.clone()),
        external_id: None,
        thinking: vec![],
        tool_calls: vec![],
    })
}
