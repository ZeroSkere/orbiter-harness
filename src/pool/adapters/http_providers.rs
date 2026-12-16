use super::{detect_rate_limit_text, estimate_tokens, AdapterError, AdapterRequest, AdapterResponse};
use crate::config::SubscriptionProfile;
use crate::pool::keyring::resolve_api_key;
use serde_json::{json, Value};
use std::time::Duration;

fn http_client() -> Result<reqwest::Client, AdapterError> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(180))
        .build()
        .map_err(|e| AdapterError::Other(e.into()))
}

pub async fn check_gemini(profile: &SubscriptionProfile) -> (bool, String) {
    let Some(key) = resolve_api_key(&profile.name, profile.api_key_env.as_deref(), "GEMINI_API_KEY")
    else {
        return (false, "No GEMINI_API_KEY found in env or OS keyring".into());
    };
    let base = profile
        .base_url
        .as_deref()
        .unwrap_or("https://generativelanguage.googleapis.com");
    let url = format!("{base}/v1beta/models?key={key}&pageSize=1");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    match client.get(&url).send().await {
        Ok(r) if r.status().is_success() => (true, format!("Gemini API ready (model: {})", profile.model)),
        Ok(r) => (false, format!("Gemini API HTTP {}", r.status())),
        Err(e) => (false, format!("Gemini API error: {e}")),
    }
}

pub async fn run_gemini(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let key = resolve_api_key(&profile.name, profile.api_key_env.as_deref(), "GEMINI_API_KEY")
        .ok_or_else(|| {
            AdapterError::AuthFailed(format!(
                "missing Gemini API key for profile '{}' (set via `orbiter-harness pool set-key {}` or GEMINI_API_KEY)",
                profile.name, profile.name
            ))
        })?;
    let model = req
        .model_override
        .clone()
        .unwrap_or_else(|| profile.model.clone());
    let base = profile
        .base_url
        .as_deref()
        .unwrap_or("https://generativelanguage.googleapis.com");
    let url = format!("{base}/v1beta/models/{model}:generateContent?key={key}");

    let mut payload = json!({
        "contents": [{
            "role": "user",
            "parts": [{ "text": req.prompt }]
        }]
    });
    if let Some(sys) = &req.system_prompt {
        if !sys.trim().is_empty() {
            payload["systemInstruction"] = json!({
                "parts": [{ "text": sys }]
            });
        }
    }

    let resp = http_client()?
        .post(&url)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AdapterError::Unavailable(e.to_string()))?;

    let status = resp.status();
    let retry_after = resp
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    let text = resp.text().await.unwrap_or_default();

    if status.as_u16() == 429 || detect_rate_limit_text(&text) {
        return Err(AdapterError::RateLimited {
            message: text,
            retry_after_secs: retry_after.or(Some(profile.cooldown_secs)),
        });
    }
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err(AdapterError::AuthFailed(text));
    }
    if !status.is_success() {
        return Err(AdapterError::Other(anyhow::anyhow!(
            "Gemini API HTTP {status}: {text}"
        )));
    }

    let v: Value = serde_json::from_str(&text).map_err(|e| AdapterError::Other(e.into()))?;
    let output = v
        .pointer("/candidates/0/content/parts")
        .and_then(|p| p.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|part| part.get("text").and_then(|t| t.as_str()))
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();

    let tokens_in = v
        .pointer("/usageMetadata/promptTokenCount")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&req.prompt));
    let tokens_out = v
        .pointer("/usageMetadata/candidatesTokenCount")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&output));

    Ok(AdapterResponse {
        output,
        model_used: model,
        tokens_in,
        tokens_out,
        external_id: None,
        thinking: vec![],
        tool_calls: vec![],
    })
}

pub async fn check_openai_compat(profile: &SubscriptionProfile) -> (bool, String) {
    let base = profile
        .base_url
        .as_deref()
        .unwrap_or("https://api.openai.com/v1");
    let is_local = base.contains("127.0.0.1") || base.contains("localhost");
    let key = resolve_api_key(&profile.name, profile.api_key_env.as_deref(), "OPENAI_API_KEY");
    if key.is_none() && !is_local {
        return (false, "No OPENAI_API_KEY found in env or OS keyring".into());
    }
    let url = format!("{}/models", base.trim_end_matches('/'));
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(8))
        .build()
        .unwrap();
    let mut rb = client.get(&url);
    if let Some(k) = key {
        rb = rb.bearer_auth(k);
    }
    match rb.send().await {
        Ok(r) if r.status().is_success() => (true, format!("OpenAI-compat endpoint ready ({base})")),
        Ok(r) => (false, format!("Endpoint HTTP {}", r.status())),
        Err(e) => (false, format!("Endpoint unreachable: {e}")),
    }
}

pub async fn run_openai_compat(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let base = profile
        .base_url
        .as_deref()
        .unwrap_or("https://api.openai.com/v1");
    let is_local = base.contains("127.0.0.1") || base.contains("localhost");
    let key = resolve_api_key(&profile.name, profile.api_key_env.as_deref(), "OPENAI_API_KEY");
    if key.is_none() && !is_local {
        return Err(AdapterError::AuthFailed(format!(
            "missing API key for profile '{}'",
            profile.name
        )));
    }
    let model = req
        .model_override
        .clone()
        .unwrap_or_else(|| profile.model.clone());
    let url = format!("{}/chat/completions", base.trim_end_matches('/'));

    let mut messages = Vec::new();
    if let Some(sys) = &req.system_prompt {
        if !sys.trim().is_empty() {
            messages.push(json!({ "role": "system", "content": sys }));
        }
    }
    messages.push(json!({ "role": "user", "content": req.prompt }));

    let mut rb = http_client()?.post(&url).json(&json!({
        "model": model,
        "messages": messages,
    }));
    if let Some(k) = key {
        rb = rb.bearer_auth(k);
    }

    let resp = rb
        .send()
        .await
        .map_err(|e| AdapterError::Unavailable(e.to_string()))?;

    let status = resp.status();
    let retry_after = resp
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    let text = resp.text().await.unwrap_or_default();

    if status.as_u16() == 429 || detect_rate_limit_text(&text) {
        return Err(AdapterError::RateLimited {
            message: text,
            retry_after_secs: retry_after.or(Some(profile.cooldown_secs)),
        });
    }
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err(AdapterError::AuthFailed(text));
    }
    if !status.is_success() {
        return Err(AdapterError::Other(anyhow::anyhow!(
            "OpenAI-compat HTTP {status}: {text}"
        )));
    }

    let v: Value = serde_json::from_str(&text).map_err(|e| AdapterError::Other(e.into()))?;
    let output = v
        .pointer("/choices/0/message/content")
        .and_then(|s| s.as_str())
        .unwrap_or_default()
        .to_string();
    let tokens_in = v
        .pointer("/usage/prompt_tokens")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&req.prompt));
    let tokens_out = v
        .pointer("/usage/completion_tokens")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&output));

    Ok(AdapterResponse {
        output,
        model_used: model,
        tokens_in,
        tokens_out,
        external_id: v.get("id").and_then(|s| s.as_str()).map(|s| s.to_string()),
        thinking: vec![],
        tool_calls: vec![],
    })
}

pub async fn check_anthropic(profile: &SubscriptionProfile) -> (bool, String) {
    let Some(_) = resolve_api_key(
        &profile.name,
        profile.api_key_env.as_deref(),
        "ANTHROPIC_API_KEY",
    ) else {
        return (false, "No ANTHROPIC_API_KEY found in env or OS keyring".into());
    };
    (true, format!("Anthropic API key configured (model: {})", profile.model))
}

pub async fn run_anthropic(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> Result<AdapterResponse, AdapterError> {
    let key = resolve_api_key(
        &profile.name,
        profile.api_key_env.as_deref(),
        "ANTHROPIC_API_KEY",
    )
    .ok_or_else(|| {
        AdapterError::AuthFailed(format!("missing Anthropic API key for '{}'", profile.name))
    })?;
    let model = req
        .model_override
        .clone()
        .unwrap_or_else(|| profile.model.clone());
    let base = profile
        .base_url
        .as_deref()
        .unwrap_or("https://api.anthropic.com");
    let url = format!("{}/v1/messages", base.trim_end_matches('/'));

    let mut body = json!({
        "model": model,
        "max_tokens": 4096,
        "messages": [{ "role": "user", "content": req.prompt }]
    });
    if let Some(sys) = &req.system_prompt {
        if !sys.trim().is_empty() {
            body["system"] = json!(sys);
        }
    }

    let resp = http_client()?
        .post(&url)
        .header("x-api-key", key)
        .header("anthropic-version", "2023-06-01")
        .json(&body)
        .send()
        .await
        .map_err(|e| AdapterError::Unavailable(e.to_string()))?;

    let status = resp.status();
    let retry_after = resp
        .headers()
        .get("retry-after")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok());
    let text = resp.text().await.unwrap_or_default();

    if status.as_u16() == 429 || status.as_u16() == 529 || detect_rate_limit_text(&text) {
        return Err(AdapterError::RateLimited {
            message: text,
            retry_after_secs: retry_after.or(Some(profile.cooldown_secs)),
        });
    }
    if status.as_u16() == 401 || status.as_u16() == 403 {
        return Err(AdapterError::AuthFailed(text));
    }
    if !status.is_success() {
        return Err(AdapterError::Other(anyhow::anyhow!(
            "Anthropic HTTP {status}: {text}"
        )));
    }

    let v: Value = serde_json::from_str(&text).map_err(|e| AdapterError::Other(e.into()))?;
    let output = v
        .get("content")
        .and_then(|c| c.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|item| item.get("text").and_then(|t| t.as_str()))
                .collect::<Vec<_>>()
                .join("")
        })
        .unwrap_or_default();
    let tokens_in = v
        .pointer("/usage/input_tokens")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&req.prompt));
    let tokens_out = v
        .pointer("/usage/output_tokens")
        .and_then(|n| n.as_u64())
        .unwrap_or_else(|| estimate_tokens(&output));

    Ok(AdapterResponse {
        output,
        model_used: model,
        tokens_in,
        tokens_out,
        external_id: v.get("id").and_then(|s| s.as_str()).map(|s| s.to_string()),
        thinking: vec![],
        tool_calls: vec![],
    })
}
