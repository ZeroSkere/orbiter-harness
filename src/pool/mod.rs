pub mod adapters;
pub mod keyring;

use crate::config::{HarnessConfig, RoutingStrategy, SubscriptionProfile};
use adapters::{AdapterError, AdapterRequest, AdapterResponse, HealthResult};
use anyhow::{anyhow, Result};
use serde::Serialize;
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
struct ProfileRuntime {
    active_tasks: u32,
    total_requests: u64,
    total_failures: u64,
    total_tokens_in: u64,
    total_tokens_out: u64,
    cooldown_until: Option<Instant>,
    last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ProfileSnapshot {
    pub name: String,
    pub label: String,
    pub provider: String,
    pub model: String,
    pub enabled: bool,
    pub roles: Vec<String>,
    pub priority: u32,
    pub max_concurrency: u32,
    pub active_tasks: u32,
    pub total_requests: u64,
    pub total_failures: u64,
    pub total_tokens_in: u64,
    pub total_tokens_out: u64,
    pub estimated_cost_usd: f64,
    pub cooldown_remaining_secs: u64,
    pub status: String,
    pub last_error: Option<String>,
}

#[derive(Clone)]
pub struct SubscriptionPool {
    inner: Arc<Mutex<PoolInner>>,
}

struct PoolInner {
    routing: RoutingStrategy,
    profiles: Vec<SubscriptionProfile>,
    runtime: HashMap<String, ProfileRuntime>,
    rr_cursor: usize,
}

impl SubscriptionPool {
    pub fn from_config(cfg: &HarnessConfig) -> Self {
        Self {
            inner: Arc::new(Mutex::new(PoolInner {
                routing: cfg.routing.clone(),
                profiles: cfg.subscriptions.clone(),
                runtime: HashMap::new(),
                rr_cursor: 0,
            })),
        }
    }

    pub fn reload(&self, cfg: &HarnessConfig) {
        let mut inner = self.inner.lock().unwrap();
        inner.routing = cfg.routing.clone();
        inner.profiles = cfg.subscriptions.clone();
    }

    pub fn snapshots(&self) -> Vec<ProfileSnapshot> {
        let inner = self.inner.lock().unwrap();
        let now = Instant::now();
        inner
            .profiles
            .iter()
            .map(|p| {
                let rt = inner.runtime.get(&p.name);
                let cooldown_remaining = rt
                    .and_then(|r| r.cooldown_until)
                    .and_then(|until| until.checked_duration_since(now))
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let active_tasks = rt.map(|r| r.active_tasks).unwrap_or(0);
                let tokens_in = rt.map(|r| r.total_tokens_in).unwrap_or(0);
                let tokens_out = rt.map(|r| r.total_tokens_out).unwrap_or(0);
                let cost = (tokens_in as f64 / 1_000_000.0) * p.cost_per_m_in
                    + (tokens_out as f64 / 1_000_000.0) * p.cost_per_m_out;
                let status = if !p.enabled {
                    "disabled"
                } else if cooldown_remaining > 0 {
                    "cooldown"
                } else if active_tasks >= p.max_concurrency {
                    "saturated"
                } else if active_tasks > 0 {
                    "busy"
                } else {
                    "ready"
                };

                ProfileSnapshot {
                    name: p.name.clone(),
                    label: if p.label.is_empty() {
                        p.name.clone()
                    } else {
                        p.label.clone()
                    },
                    provider: p.provider.as_str().to_string(),
                    model: p.model.clone(),
                    enabled: p.enabled,
                    roles: p.roles.clone(),
                    priority: p.priority,
                    max_concurrency: p.max_concurrency,
                    active_tasks,
                    total_requests: rt.map(|r| r.total_requests).unwrap_or(0),
                    total_failures: rt.map(|r| r.total_failures).unwrap_or(0),
                    total_tokens_in: tokens_in,
                    total_tokens_out: tokens_out,
                    estimated_cost_usd: (cost * 10000.0).round() / 10000.0,
                    cooldown_remaining_secs: cooldown_remaining,
                    status: status.to_string(),
                    last_error: rt.and_then(|r| r.last_error.clone()),
                }
            })
            .collect()
    }

    /// Select ordered candidate subscriptions for a given role and optional pinned profile.
    pub fn select_candidates(
        &self,
        role: &str,
        preferred_profile: Option<&str>,
    ) -> Vec<SubscriptionProfile> {
        let mut inner = self.inner.lock().unwrap();
        let now = Instant::now();

        if let Some(pin) = preferred_profile {
            if let Some(p) = inner
                .profiles
                .iter()
                .find(|p| p.name == pin && p.enabled)
                .cloned()
            {
                return vec![p];
            }
        }

        let mut eligible: Vec<SubscriptionProfile> = inner
            .profiles
            .iter()
            .filter(|p| {
                if !p.enabled {
                    return false;
                }
                let rt = inner.runtime.get(&p.name);
                let in_cooldown = rt
                    .and_then(|r| r.cooldown_until)
                    .map(|u| u > now)
                    .unwrap_or(false);
                let saturated = rt.map(|r| r.active_tasks >= p.max_concurrency).unwrap_or(false);
                !in_cooldown && !saturated
            })
            .cloned()
            .collect();

        if eligible.is_empty() {
            // Fallback: include enabled profiles even if saturated so caller can still try
            eligible = inner
                .profiles
                .iter()
                .filter(|p| p.enabled)
                .cloned()
                .collect();
        }

        let role_lower = role.to_ascii_lowercase();
        match inner.routing {
            RoutingStrategy::RoleBased => {
                eligible.sort_by_key(|p| {
                    let role_match = p.roles.iter().any(|r| {
                        let rl = r.to_ascii_lowercase();
                        rl == role_lower || rl == "any" || rl == "*"
                    });
                    let exact_match = p
                        .roles
                        .iter()
                        .any(|r| r.eq_ignore_ascii_case(&role_lower));
                    let active = inner
                        .runtime
                        .get(&p.name)
                        .map(|r| r.active_tasks)
                        .unwrap_or(0);
                    (
                        if exact_match { 0 } else if role_match { 1 } else { 2 },
                        p.priority,
                        active,
                    )
                });
            }
            RoutingStrategy::Failover => {
                eligible.sort_by_key(|p| p.priority);
            }
            RoutingStrategy::LeastLoaded => {
                eligible.sort_by_key(|p| {
                    let active = inner
                        .runtime
                        .get(&p.name)
                        .map(|r| r.active_tasks)
                        .unwrap_or(0);
                    (active, p.priority)
                });
            }
            RoutingStrategy::RoundRobin => {
                if !eligible.is_empty() {
                    let shift = inner.rr_cursor % eligible.len();
                    inner.rr_cursor = inner.rr_cursor.wrapping_add(1);
                    eligible.rotate_left(shift);
                }
            }
        }

        eligible
    }

    fn acquire(&self, name: &str) {
        let mut inner = self.inner.lock().unwrap();
        let rt = inner.runtime.entry(name.to_string()).or_default();
        rt.active_tasks += 1;
        rt.total_requests += 1;
    }

    fn release_success(&self, name: &str, tokens_in: u64, tokens_out: u64) {
        let mut inner = self.inner.lock().unwrap();
        let rt = inner.runtime.entry(name.to_string()).or_default();
        rt.active_tasks = rt.active_tasks.saturating_sub(1);
        rt.total_tokens_in += tokens_in;
        rt.total_tokens_out += tokens_out;
        rt.last_error = None;
    }

    fn release_failure(&self, name: &str, err: &str, cooldown_secs: Option<u64>) {
        let mut inner = self.inner.lock().unwrap();
        let rt = inner.runtime.entry(name.to_string()).or_default();
        rt.active_tasks = rt.active_tasks.saturating_sub(1);
        rt.total_failures += 1;
        rt.last_error = Some(err.to_string());
        if let Some(secs) = cooldown_secs {
            rt.cooldown_until = Some(Instant::now() + Duration::from_secs(secs));
        }
    }

    /// Execute a request with automatic multi-subscription failover on 429 / quota exhaustion / unavailability.
    pub async fn execute_with_failover<F>(
        &self,
        role: &str,
        preferred_profile: Option<&str>,
        req: &AdapterRequest,
        mut on_event: F,
    ) -> Result<(String, AdapterResponse)>
    where
        F: FnMut(&str, &str),
    {
        let candidates = self.select_candidates(role, preferred_profile);
        if candidates.is_empty() {
            return Err(anyhow!(
                "no enabled subscriptions in pool. Add one with `orbiter-harness pool add`."
            ));
        }

        let mut errors = Vec::new();
        for profile in candidates {
            on_event(
                "route",
                &format!(
                    "Dispatching via subscription '{}' ({} / {})",
                    profile.name,
                    profile.provider.as_str(),
                    profile.model
                ),
            );
            self.acquire(&profile.name);
            match adapters::execute(&profile, req).await {
                Ok(resp) => {
                    self.release_success(&profile.name, resp.tokens_in, resp.tokens_out);
                    return Ok((profile.name, resp));
                }
                Err(AdapterError::RateLimited {
                    message,
                    retry_after_secs,
                }) => {
                    let cd = retry_after_secs.unwrap_or(profile.cooldown_secs);
                    self.release_failure(&profile.name, &message, Some(cd));
                    on_event(
                        "failover",
                        &format!(
                            "Subscription '{}' hit rate limit/quota -> cooldown {}s, failing over to next profile",
                            profile.name, cd
                        ),
                    );
                    errors.push(format!("{}: rate-limited ({message})", profile.name));
                }
                Err(AdapterError::Unavailable(msg)) => {
                    self.release_failure(&profile.name, &msg, Some(30));
                    on_event(
                        "failover",
                        &format!(
                            "Subscription '{}' unavailable ({msg}) -> failing over",
                            profile.name
                        ),
                    );
                    errors.push(format!("{}: unavailable ({msg})", profile.name));
                }
                Err(AdapterError::AuthFailed(msg)) => {
                    self.release_failure(&profile.name, &msg, Some(120));
                    on_event(
                        "failover",
                        &format!(
                            "Subscription '{}' auth failed -> failing over",
                            profile.name
                        ),
                    );
                    errors.push(format!("{}: auth failed ({msg})", profile.name));
                }
                Err(AdapterError::Other(e)) => {
                    let msg = e.to_string();
                    self.release_failure(&profile.name, &msg, None);
                    on_event(
                        "error",
                        &format!("Subscription '{}' failed: {msg}", profile.name),
                    );
                    errors.push(format!("{}: {msg}", profile.name));
                }
            }
        }

        Err(anyhow!(
            "all candidate subscriptions failed:\n  - {}",
            errors.join("\n  - ")
        ))
    }

    pub async fn health_check_all(&self, cwd: &Path) -> Vec<HealthResult> {
        let profiles = {
            let inner = self.inner.lock().unwrap();
            inner.profiles.clone()
        };
        let mut handles = Vec::new();
        for p in profiles {
            let cwd_buf = cwd.to_path_buf();
            handles.push(tokio::spawn(async move {
                adapters::health_check(&p, &cwd_buf).await
            }));
        }
        let mut results = Vec::new();
        for h in handles {
            if let Ok(r) = h.await {
                results.push(r);
            }
        }
        results
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::ProviderKind;

    fn sample_profile(name: &str, roles: Vec<&str>, priority: u32) -> SubscriptionProfile {
        SubscriptionProfile {
            name: name.into(),
            provider: ProviderKind::GeminiApi,
            enabled: true,
            label: name.into(),
            model: "gemini-2.5-pro".into(),
            roles: roles.into_iter().map(String::from).collect(),
            priority,
            max_concurrency: 2,
            cooldown_secs: 60,
            base_url: None,
            api_key_env: None,
            profile_dir: None,
            command: None,
            args: vec![],
            extra_env: HashMap::new(),
            cost_per_m_in: 0.0,
            cost_per_m_out: 0.0,
        }
    }

    #[test]
    fn role_based_routing_prefers_exact_role_then_priority() {
        let mut cfg = HarnessConfig::default();
        cfg.routing = RoutingStrategy::RoleBased;
        cfg.subscriptions = vec![
            sample_profile("general-1", vec!["any"], 1),
            sample_profile("planner-ultra", vec!["planner"], 5),
            sample_profile("coder-team", vec!["coder"], 2),
        ];
        let pool = SubscriptionPool::from_config(&cfg);
        let cands = pool.select_candidates("planner", None);
        assert_eq!(cands[0].name, "planner-ultra");
        assert_eq!(cands[1].name, "general-1");
    }

    #[test]
    fn cooldown_excludes_rate_limited_subscription() {
        let mut cfg = HarnessConfig::default();
        cfg.routing = RoutingStrategy::Failover;
        cfg.subscriptions = vec![
            sample_profile("sub-a", vec!["any"], 1),
            sample_profile("sub-b", vec!["any"], 2),
        ];
        let pool = SubscriptionPool::from_config(&cfg);
        pool.acquire("sub-a");
        pool.release_failure("sub-a", "429", Some(120));
        let cands = pool.select_candidates("coder", None);
        assert_eq!(cands.len(), 1);
        assert_eq!(cands[0].name, "sub-b");
    }
}
