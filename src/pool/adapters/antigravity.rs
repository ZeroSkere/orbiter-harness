use super::{
    detect_rate_limit_text, estimate_tokens, AdapterError, AdapterRequest, AdapterResponse,
    ToolCallTrace,
};
use crate::config::{ensure_profile_dir, SubscriptionProfile};
use serde_json::{json, Value};
use std::time::Duration;
use tokio::process::Command;

fn ls_session_file() -> Option<std::path::PathBuf> {
    dirs::home_dir().map(|h| h.join(".orbiter-harness").join("ls_session.json"))
}

fn save_ls_session(addr: &str, csrf: &str) {
    if let Some(path) = ls_session_file() {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let payload = json!({
            "address": addr,
            "csrf_token": csrf,
            "updated_at": chrono::Utc::now().to_rfc3339(),
        });
        let _ = std::fs::write(path, payload.to_string());
    }
}

fn load_saved_ls_session() -> Option<(String, String)> {
    let path = ls_session_file()?;
    let raw = std::fs::read_to_string(path).ok()?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    let addr = v.get("address")?.as_str()?.trim().to_string();
    let csrf = v.get("csrf_token")?.as_str()?.trim().to_string();
    if addr.is_empty() || csrf.is_empty() {
        return None;
    }
    Some((addr, csrf))
}

fn ls_env() -> Option<(String, String)> {
    if let (Ok(addr), Ok(csrf)) = (
        std::env::var("ANTIGRAVITY_LS_ADDRESS"),
        std::env::var("ANTIGRAVITY_CSRF_TOKEN"),
    ) {
        if !addr.trim().is_empty() && !csrf.trim().is_empty() {
            save_ls_session(&addr, &csrf);
            return Some((addr, csrf));
        }
    }
    load_saved_ls_session()
}

pub async fn list_ls_conversations(page_size: u32) -> Vec<Value> {
    let Some((addr, csrf)) = ls_env() else {
        return vec![];
    };
    let url = format!("http://{addr}/product.v1.ConversationService/ListConversations");
    let client = match reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .build()
    {
        Ok(c) => c,
        Err(_) => return vec![],
    };
    match client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Connect-Protocol-Version", "1")
        .header("x-antigravity-csrf-token", csrf)
        .json(&json!({ "pageSize": page_size, "includeArchived": false }))
        .send()
        .await
    {
        Ok(r) if r.status().is_success() => r
            .json::<Value>()
            .await
            .ok()
            .and_then(|v| v.get("conversations").and_then(|c| c.as_array()).cloned())
            .unwrap_or_default(),
        _ => vec![],
    }
}

pub async fn check_ls() -> (bool, String) {
    let Some((addr, csrf)) = ls_env() else {
        return (
            false,
            "ANTIGRAVITY_LS_ADDRESS / ANTIGRAVITY_CSRF_TOKEN not set in current shell".into(),
        );
    };
    let url = format!("http://{addr}/product.v1.ConversationService/ListConversations");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .unwrap();
    match client
        .post(&url)
        .header("Content-Type", "application/json")
        .header("Connect-Protocol-Version", "1")
        .header("x-antigravity-csrf-token", csrf)
        .json(&json!({ "pageSize": 1 }))
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            (true, format!("Connected to Antigravity LS at {addr}"))
        }
        Ok(resp) => (false, format!("Antigravity LS HTTP {}", resp.status())),
        Err(e) => (false, format!("Antigravity LS unreachable: {e}")),
    }
}

pub async fn run_ls(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let Some((addr, csrf)) = ls_env() else {
        return Err(AdapterError::Unavailable(
            "Antigravity LS env vars (ANTIGRAVITY_LS_ADDRESS, ANTIGRAVITY_CSRF_TOKEN) not present. Launch from Antigravity or configure an agy-profile / API subscription.".into(),
        ));
    };

    let model = req
        .model_override
        .clone()
        .unwrap_or_else(|| profile.model.clone());
    let full_prompt = req.prompt.clone();

    let mut body = json!({
        "title": req.title,
        "model": model,
        "tags": req.tags,
        "prompt": [{ "text": full_prompt }]
    });
    if let Ok(project_id) = std::env::var("ANTIGRAVITY_PROJECT_ID") {
        if !project_id.trim().is_empty() {
            body["projectId"] = json!(project_id);
        }
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| AdapterError::Other(e.into()))?;

    let create_url = format!("http://{addr}/product.v1.ConversationService/CreateConversation");
    let resp = client
        .post(&create_url)
        .header("Content-Type", "application/json")
        .header("Connect-Protocol-Version", "1")
        .header("x-antigravity-csrf-token", &csrf)
        .json(&body)
        .send()
        .await
        .map_err(|e| AdapterError::Unavailable(e.to_string()))?;

    let status = resp.status();
    let text = resp.text().await.unwrap_or_default();
    if status.as_u16() == 429 || detect_rate_limit_text(&text) {
        return Err(AdapterError::RateLimited {
            message: text,
            retry_after_secs: Some(profile.cooldown_secs),
        });
    }
    if !status.is_success() {
        return Err(AdapterError::Other(anyhow::anyhow!(
            "Antigravity ConversationService HTTP {status}: {text}"
        )));
    }

    let v: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!({}));
    let conv_id = v
        .pointer("/conversation/id")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string());

    // Poll GetConversation briefly until IDLE or timeout (up to 120s)
    let mut summary = String::new();
    if let Some(ref cid) = conv_id {
        let get_url = format!("http://{addr}/product.v1.ConversationService/GetConversation");
        for _ in 0..60 {
            tokio::time::sleep(Duration::from_secs(2)).await;
            if let Ok(r) = client
                .post(&get_url)
                .header("Content-Type", "application/json")
                .header("Connect-Protocol-Version", "1")
                .header("x-antigravity-csrf-token", &csrf)
                .json(&json!({ "conversationId": cid }))
                .send()
                .await
            {
                if let Ok(val) = r.json::<Value>().await {
                    let run_state = val
                        .pointer("/state/runState")
                        .and_then(|s| s.as_str())
                        .unwrap_or("");
                    if let Some(s) = val.pointer("/state/summary").and_then(|s| s.as_str()) {
                        if !s.is_empty() {
                            summary = s.to_string();
                        }
                    }
                    if run_state == "RUN_STATE_IDLE" {
                        break;
                    }
                }
            }
        }
    }

    let (transcript_reply, real_model, real_in, real_out, thinking, tool_calls) = conv_id
        .as_deref()
        .and_then(read_transcript_reply)
        .unwrap_or((None, None, 0, 0, vec![], vec![]));

    let output = if let Some(reply) = transcript_reply {
        reply
    } else if !summary.is_empty() {
        format!(
            "[Antigravity conversation {}]\n{}",
            conv_id.as_deref().unwrap_or("unknown"),
            summary
        )
    } else {
        format!(
            "Antigravity conversation dispatched (id: {}). Open in Antigravity to inspect full transcript.",
            conv_id.as_deref().unwrap_or("unknown")
        )
    };

    Ok(AdapterResponse {
        tokens_in: if real_in > 0 { real_in } else { estimate_tokens(&full_prompt) },
        tokens_out: if real_out > 0 { real_out } else { estimate_tokens(&output) },
        output,
        model_used: real_model.unwrap_or(model),
        external_id: conv_id,
        thinking,
        tool_calls,
    })
}

/// Read the real assistant reply, model ID, thinking blocks, tool calls, and token counts from Antigravity's transcript.jsonl.
fn read_transcript_reply(
    conv_id: &str,
) -> Option<(
    Option<String>,
    Option<String>,
    u64,
    u64,
    Vec<String>,
    Vec<ToolCallTrace>,
)> {
    let home = dirs::home_dir()?;
    let path = home
        .join(".gemini")
        .join("antigravity")
        .join("brain")
        .join(conv_id)
        .join(".system_generated")
        .join("logs")
        .join("transcript.jsonl");
    let raw = std::fs::read_to_string(path).ok()?;
    let mut last_reply: Option<String> = None;
    let mut last_model: Option<String> = None;
    let mut total_in: u64 = 0;
    let mut total_out: u64 = 0;
    let mut thinking_blocks: Vec<String> = Vec::new();
    let mut tool_calls: Vec<ToolCallTrace> = Vec::new();

    for line in raw.lines() {
        let Ok(v) = serde_json::from_str::<Value>(line) else {
            continue;
        };
        if v.get("source").and_then(|s| s.as_str()) == Some("MODEL") {
            if let Some(m) = v.get("model").and_then(|s| s.as_str()) {
                last_model = Some(m.to_string());
            }
            if let Some(i) = v.get("input_tokens").and_then(|n| n.as_u64()) {
                total_in += i;
            }
            if let Some(o) = v.get("output_tokens").and_then(|n| n.as_u64()) {
                total_out += o;
            }
            if v.get("type").and_then(|t| t.as_str()) == Some("PLANNER_RESPONSE") {
                if let Some(th) = v.get("thinking").and_then(|s| s.as_str()) {
                    let trimmed = th.trim();
                    if !trimmed.is_empty() {
                        thinking_blocks.push(trimmed.chars().take(1800).collect());
                    }
                }
                if let Some(arr) = v.get("tool_calls").and_then(|a| a.as_array()) {
                    for tc in arr {
                        let name = tc
                            .get("name")
                            .and_then(|s| s.as_str())
                            .unwrap_or("tool")
                            .to_string();
                        let summary = tc
                            .get("args")
                            .map(|a| a.to_string().chars().take(180).collect::<String>())
                            .unwrap_or_default();
                        tool_calls.push(ToolCallTrace { name, summary });
                    }
                }
                if let Some(c) = v.get("content").and_then(|s| s.as_str()) {
                    if !c.trim().is_empty() {
                        last_reply = Some(c.trim().to_string());
                    }
                }
            }
        }
    }
    Some((
        last_reply,
        last_model,
        total_in,
        total_out,
        thinking_blocks,
        tool_calls,
    ))
}

pub async fn check_agy_profile(profile: &SubscriptionProfile) -> (bool, String) {
    let bin = profile.command.as_deref().unwrap_or("agy");
    match Command::new(bin).arg("--version").output().await {
        Ok(out) if out.status.success() => {
            let ver = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let dir = profile
                .profile_dir
                .clone()
                .unwrap_or_else(|| format!("~/.orbiter-harness/profiles/{}", profile.name));
            (true, format!("{bin} ready ({ver}) | profile: {dir}"))
        }
        Ok(out) => (
            false,
            format!(
                "{bin} exited {}: {}",
                out.status,
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ),
        Err(_) => (
            false,
            format!("'{bin}' not found in PATH. Install Antigravity CLI (`agy`) to use isolated multi-account profiles."),
        ),
    }
}

pub async fn run_agy_profile(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let bin = profile.command.as_deref().unwrap_or("agy");
    let profile_dir = match &profile.profile_dir {
        Some(p) if !p.trim().is_empty() => std::path::PathBuf::from(p),
        _ => ensure_profile_dir(&profile.name).map_err(AdapterError::Other)?,
    };

    let full_prompt = match &req.system_prompt {
        Some(sys) if !sys.trim().is_empty() => format!("{sys}\n\n{}", req.prompt),
        _ => req.prompt.clone(),
    };

    let mut cmd = Command::new(bin);
    cmd.current_dir(&req.working_dir);
    // Isolate official CLI config/profile directory per subscription
    cmd.env("HOME", &profile_dir);
    cmd.env("USERPROFILE", &profile_dir);
    cmd.env("XDG_CONFIG_HOME", profile_dir.join(".config"));
    for (k, v) in &profile.extra_env {
        cmd.env(k, v);
    }

    if profile.args.is_empty() {
        cmd.arg("-p").arg(&full_prompt);
    } else {
        for a in &profile.args {
            cmd.arg(a.replace("{prompt}", &full_prompt));
        }
        if !profile.args.iter().any(|a| a.contains("{prompt}")) {
            cmd.arg(&full_prompt);
        }
    }

    let out = cmd.output().await.map_err(|e| {
        AdapterError::Unavailable(format!("failed to spawn '{bin}': {e}"))
    })?;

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
