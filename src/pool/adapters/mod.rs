pub mod antigravity;
pub mod cli_agent;
pub mod http_providers;

use crate::config::{ProviderKind, SubscriptionProfile};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct AdapterRequest {
    pub title: String,
    pub prompt: String,
    pub system_prompt: Option<String>,
    pub model_override: Option<String>,
    pub working_dir: std::path::PathBuf,
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ToolCallTrace {
    pub name: String,
    pub summary: String,
}

#[derive(Debug, Clone)]
pub struct AdapterResponse {
    pub output: String,
    pub model_used: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    #[allow(dead_code)]
    pub external_id: Option<String>,
    pub thinking: Vec<String>,
    pub tool_calls: Vec<ToolCallTrace>,
}

#[derive(Debug)]
pub enum AdapterError {
    RateLimited {
        message: String,
        retry_after_secs: Option<u64>,
    },
    AuthFailed(String),
    Unavailable(String),
    Other(anyhow::Error),
}

impl std::fmt::Display for AdapterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RateLimited { message, .. } => write!(f, "rate limited / quota exhausted: {message}"),
            Self::AuthFailed(m) => write!(f, "authentication failed: {m}"),
            Self::Unavailable(m) => write!(f, "provider unavailable: {m}"),
            Self::Other(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for AdapterError {}

#[derive(Debug, Clone, serde::Serialize)]
pub struct HealthResult {
    pub profile: String,
    pub provider: String,
    pub healthy: bool,
    pub latency_ms: u64,
    pub detail: String,
}

pub async fn execute(
    profile: &SubscriptionProfile,
    req: &AdapterRequest,
) -> std::result::Result<AdapterResponse, AdapterError> {
    match profile.provider {
        ProviderKind::AntigravityLs => antigravity::run_ls(profile, req).await,
        ProviderKind::AgyProfile => antigravity::run_agy_profile(profile, req).await,
        ProviderKind::GeminiApi => http_providers::run_gemini(profile, req).await,
        ProviderKind::OpenAiCompat => http_providers::run_openai_compat(profile, req).await,
        ProviderKind::AnthropicApi => http_providers::run_anthropic(profile, req).await,
        ProviderKind::CliAgent => cli_agent::run_cli_agent(profile, req).await,
    }
}

pub async fn health_check(profile: &SubscriptionProfile, cwd: &Path) -> HealthResult {
    let start = std::time::Instant::now();
    let (healthy, detail) = match profile.provider {
        ProviderKind::AntigravityLs => antigravity::check_ls().await,
        ProviderKind::AgyProfile => antigravity::check_agy_profile(profile).await,
        ProviderKind::GeminiApi => http_providers::check_gemini(profile).await,
        ProviderKind::OpenAiCompat => http_providers::check_openai_compat(profile).await,
        ProviderKind::AnthropicApi => http_providers::check_anthropic(profile).await,
        ProviderKind::CliAgent => cli_agent::check_cli_agent(profile, cwd).await,
    };
    HealthResult {
        profile: profile.name.clone(),
        provider: profile.provider.as_str().to_string(),
        healthy,
        latency_ms: start.elapsed().as_millis() as u64,
        detail,
    }
}

pub fn estimate_tokens(text: &str) -> u64 {
    ((text.len() as f64) / 4.0).ceil() as u64
}

pub fn detect_rate_limit_text(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("429")
        || lower.contains("rate limit")
        || lower.contains("quota exceeded")
        || lower.contains("resource_exhausted")
        || lower.contains("too many requests")
        || lower.contains("overloaded")
}
