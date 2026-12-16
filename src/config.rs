use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum ProviderKind {
    /// Local Antigravity Language Server (ConversationService HTTP+JSON)
    AntigravityLs,
    /// Isolated Antigravity CLI (`agy`) profile directory for multi-account subscriptions
    AgyProfile,
    /// Google Gemini API (BYOK)
    GeminiApi,
    /// OpenAI / OpenRouter / Ollama OpenAI-compatible HTTP API
    OpenAiCompat,
    /// Anthropic Messages API
    AnthropicApi,
    /// External CLI agent runner (`codex`, `claude`, `opencode`, custom)
    CliAgent,
}

impl ProviderKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AntigravityLs => "antigravity-ls",
            Self::AgyProfile => "agy-profile",
            Self::GeminiApi => "gemini-api",
            Self::OpenAiCompat => "openai-compat",
            Self::AnthropicApi => "anthropic-api",
            Self::CliAgent => "cli-agent",
        }
    }

    pub fn parse(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "antigravity" | "antigravity-ls" | "ls" => Ok(Self::AntigravityLs),
            "agy" | "agy-profile" => Ok(Self::AgyProfile),
            "gemini" | "gemini-api" => Ok(Self::GeminiApi),
            "openai" | "openai-compat" | "openrouter" | "ollama" => Ok(Self::OpenAiCompat),
            "anthropic" | "anthropic-api" | "claude-api" => Ok(Self::AnthropicApi),
            "cli" | "cli-agent" | "codex" | "claude" | "opencode" => Ok(Self::CliAgent),
            other => anyhow::bail!(
                "unknown provider '{other}'. Expected: antigravity-ls, agy-profile, gemini-api, openai-compat, anthropic-api, cli-agent"
            ),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum RoutingStrategy {
    RoleBased,
    Failover,
    LeastLoaded,
    RoundRobin,
}

impl Default for RoutingStrategy {
    fn default() -> Self {
        Self::RoleBased
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SubscriptionProfile {
    pub name: String,
    pub provider: ProviderKind,
    #[serde(default = "default_enabled")]
    pub enabled: bool,
    /// Plan/account label shown in UI (e.g. "Personal Ultra", "Workspace Team", "GCP PAYG", "BYOK")
    #[serde(default)]
    pub label: String,
    /// Default model ID or tier alias (e.g. "gemini-4-neon", "pro", "flash", "gemini-2.5-pro", "gpt-5")
    #[serde(default = "default_model")]
    pub model: String,
    /// Roles this subscription is preferred for (e.g. ["planner", "coder", "reviewer", "any"])
    #[serde(default = "default_roles")]
    pub roles: Vec<String>,
    /// Lower number = higher priority during failover
    #[serde(default = "default_priority")]
    pub priority: u32,
    /// Max concurrent tasks allowed on this subscription
    #[serde(default = "default_concurrency")]
    pub max_concurrency: u32,
    /// Cooldown seconds applied automatically on 429 / quota exhaustion
    #[serde(default = "default_cooldown")]
    pub cooldown_secs: u64,
    /// Optional API base URL (for OpenRouter, Ollama, custom endpoints)
    #[serde(default)]
    pub base_url: Option<String>,
    /// Optional env var name holding the API key (checked before OS keyring)
    #[serde(default)]
    pub api_key_env: Option<String>,
    /// Optional isolated home/config directory (for `agy-profile`, `codex`, `claude`)
    #[serde(default)]
    pub profile_dir: Option<String>,
    /// Optional CLI binary + base args for `cli-agent` or `agy-profile`
    #[serde(default)]
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional extra environment variables passed to CLI subprocesses
    #[serde(default)]
    pub extra_env: HashMap<String, String>,
    /// Approximate cost per 1M input / output tokens (USD) for telemetry
    #[serde(default)]
    pub cost_per_m_in: f64,
    #[serde(default)]
    pub cost_per_m_out: f64,
}

fn default_enabled() -> bool {
    true
}
fn default_model() -> String {
    "flash".to_string()
}
fn default_roles() -> Vec<String> {
    vec!["any".to_string()]
}
fn default_priority() -> u32 {
    10
}
fn default_concurrency() -> u32 {
    3
}
fn default_cooldown() -> u64 {
    90
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GateConfig {
    pub name: String,
    pub command: String,
    #[serde(default = "default_gate_timeout")]
    pub timeout_secs: u64,
}

fn default_gate_timeout() -> u64 {
    180
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeConfig {
    pub name: String,
    pub description: String,
    #[serde(default)]
    pub default_role: String,
    #[serde(default = "default_true")]
    pub use_worktrees: bool,
    #[serde(default = "default_max_retries")]
    pub max_gate_retries: u32,
    #[serde(default)]
    pub gates: Vec<GateConfig>,
}

fn default_true() -> bool {
    true
}
fn default_max_retries() -> u32 {
    2
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HarnessConfig {
    #[serde(default = "default_port")]
    pub port: u16,
    #[serde(default)]
    pub routing: RoutingStrategy,
    #[serde(default = "default_compact_threshold")]
    pub compact_threshold_pct: u8,
    #[serde(default = "default_worktree_dir")]
    pub worktree_dir: String,
    #[serde(default)]
    pub subscriptions: Vec<SubscriptionProfile>,
    #[serde(default)]
    pub recipes: Vec<RecipeConfig>,
}

fn default_port() -> u16 {
    4747
}
fn default_compact_threshold() -> u8 {
    75
}
fn default_worktree_dir() -> String {
    ".orbiter-worktrees".to_string()
}

impl Default for HarnessConfig {
    fn default() -> Self {
        Self {
            port: default_port(),
            routing: RoutingStrategy::RoleBased,
            compact_threshold_pct: default_compact_threshold(),
            worktree_dir: default_worktree_dir(),
            subscriptions: vec![SubscriptionProfile {
                name: "antigravity-local".to_string(),
                provider: ProviderKind::AntigravityLs,
                enabled: true,
                label: "Antigravity Local Session".to_string(),
                model: "flash".to_string(),
                roles: vec!["any".to_string(), "planner".to_string(), "coder".to_string()],
                priority: 1,
                max_concurrency: 4,
                cooldown_secs: 60,
                base_url: None,
                api_key_env: None,
                profile_dir: None,
                command: None,
                args: vec![],
                extra_env: HashMap::new(),
                cost_per_m_in: 0.0,
                cost_per_m_out: 0.0,
            }],
            recipes: vec![
                RecipeConfig {
                    name: "rust-verify".to_string(),
                    description: "Implement in isolated git worktree and verify with cargo test".to_string(),
                    default_role: "coder".to_string(),
                    use_worktrees: true,
                    max_gate_retries: 2,
                    gates: vec![GateConfig {
                        name: "cargo-test".to_string(),
                        command: "cargo test".to_string(),
                        timeout_secs: 180,
                    }],
                },
                RecipeConfig {
                    name: "web-verify".to_string(),
                    description: "Implement web changes in isolated worktree and run npm test".to_string(),
                    default_role: "coder".to_string(),
                    use_worktrees: true,
                    max_gate_retries: 2,
                    gates: vec![GateConfig {
                        name: "npm-test".to_string(),
                        command: "npm test".to_string(),
                        timeout_secs: 180,
                    }],
                },
                RecipeConfig {
                    name: "fast-turbo".to_string(),
                    description: "Parallel execution without test gates for rapid research or drafts".to_string(),
                    default_role: "any".to_string(),
                    use_worktrees: false,
                    max_gate_retries: 0,
                    gates: vec![],
                },
            ],
        }
    }
}

pub fn home_dir() -> PathBuf {
    if let Ok(custom) = std::env::var("ORBITER_HARNESS_HOME") {
        if !custom.trim().is_empty() {
            return PathBuf::from(custom);
        }
    }
    dirs::home_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(".orbiter-harness")
}

pub fn config_path() -> PathBuf {
    home_dir().join("config.toml")
}

pub fn db_path() -> PathBuf {
    home_dir().join("state.json")
}

pub fn profiles_root() -> PathBuf {
    home_dir().join("profiles")
}

pub fn load_config() -> Result<HarnessConfig> {
    let path = config_path();
    if !path.exists() {
        let cfg = HarnessConfig::default();
        save_config(&cfg)?;
        return Ok(cfg);
    }
    let raw = fs::read_to_string(&path)
        .with_context(|| format!("failed to read config at {}", path.display()))?;
    let cfg: HarnessConfig = toml::from_str(&raw)
        .with_context(|| format!("failed to parse TOML config at {}", path.display()))?;
    Ok(cfg)
}

pub fn save_config(cfg: &HarnessConfig) -> Result<()> {
    let dir = home_dir();
    fs::create_dir_all(&dir)?;
    let path = config_path();
    let content = toml::to_string_pretty(cfg)?;
    fs::write(&path, content)
        .with_context(|| format!("failed to write config at {}", path.display()))?;
    Ok(())
}

/// Detect installed Orbiter Computer-Use binary if available
pub fn detect_orbiter_exe() -> Option<PathBuf> {
    let home = dirs::home_dir()?;
    let candidate = home
        .join(".gemini")
        .join("config")
        .join("plugins")
        .join("orbiter")
        .join("bin")
        .join(if cfg!(windows) { "orbiter.exe" } else { "orbiter" });
    if candidate.exists() {
        Some(candidate)
    } else {
        None
    }
}

pub fn sanitize_slug(input: &str) -> String {
    let mut out = String::with_capacity(input.len().min(40));
    let mut prev_dash = false;
    for ch in input.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
        if out.len() >= 36 {
            break;
        }
    }
    let trimmed = out.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "task".to_string()
    } else {
        trimmed
    }
}

pub fn ensure_profile_dir(name: &str) -> Result<PathBuf> {
    let dir = profiles_root().join(sanitize_slug(name));
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn resolve_repo_root(repo: Option<&str>) -> PathBuf {
    match repo {
        Some(p) if !p.trim().is_empty() => Path::new(p).to_path_buf(),
        _ => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    }
}
