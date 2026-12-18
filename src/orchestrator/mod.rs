pub mod gate;
pub mod worktree;

use crate::browser_bridge::BrowserBridge;
use crate::config::{GateConfig, HarnessConfig, RecipeConfig};
use crate::pool::adapters::AdapterRequest;
use crate::pool::SubscriptionPool;
use crate::store::{RunRecord, Store};
use anyhow::Result;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;
use tokio::sync::{broadcast, watch};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSpec {
    pub title: String,
    pub prompt: String,
    #[serde(default = "default_role")]
    pub role: String,
    #[serde(default)]
    pub subscription: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub repo_path: Option<String>,
    #[serde(default)]
    pub use_worktree: bool,
    #[serde(default)]
    pub recipe: Option<String>,
    #[serde(default)]
    pub gates: Vec<GateConfig>,
    #[serde(default)]
    pub max_gate_retries: Option<u32>,
}

fn default_role() -> String {
    "coder".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwarmFile {
    #[serde(default)]
    pub repo_path: Option<String>,
    #[serde(default)]
    pub use_worktrees: bool,
    #[serde(default)]
    pub recipe: Option<String>,
    pub tasks: Vec<TaskSpec>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LiveEvent {
    pub run_id: String,
    pub kind: String,
    pub message: String,
    pub status: Option<String>,
    pub timestamp: String,
}

#[derive(Clone)]
pub struct Orchestrator {
    pub config: Arc<Mutex<HarnessConfig>>,
    pub pool: SubscriptionPool,
    pub store: Store,
    pub browser: BrowserBridge,
    pub events_tx: broadcast::Sender<LiveEvent>,
    active_cancels: Arc<Mutex<HashMap<String, watch::Sender<bool>>>>,
}

impl Orchestrator {
    pub fn new(cfg: HarnessConfig, store: Store) -> Self {
        let pool = SubscriptionPool::from_config(&cfg);
        let (events_tx, _) = broadcast::channel(512);
        Self {
            config: Arc::new(Mutex::new(cfg)),
            pool,
            store,
            browser: BrowserBridge::new(),
            events_tx,
            active_cancels: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn reload_config(&self, cfg: HarnessConfig) {
        self.pool.reload(&cfg);
        *self.config.lock().unwrap() = cfg;
    }

    pub fn subscribe(&self) -> broadcast::Receiver<LiveEvent> {
        self.events_tx.subscribe()
    }

    pub(crate) fn emit(&self, run_id: &str, kind: &str, message: &str, status: Option<&str>) {
        let _ = self.store.append_event(run_id, kind, message);
        let _ = self.events_tx.send(LiveEvent {
            run_id: run_id.to_string(),
            kind: kind.to_string(),
            message: message.to_string(),
            status: status.map(String::from),
            timestamp: Utc::now().to_rfc3339(),
        });
    }

    /// Register a cancellation channel for a run (used by the agent loop so Abort / kill-switch work).
    pub(crate) fn register_cancel(&self, run_id: &str) -> watch::Receiver<bool> {
        let (tx, rx) = watch::channel(false);
        self.active_cancels
            .lock()
            .unwrap()
            .insert(run_id.to_string(), tx);
        rx
    }

    pub(crate) fn clear_cancel(&self, run_id: &str) {
        self.active_cancels.lock().unwrap().remove(run_id);
    }

    pub fn abort_run(&self, run_id: &str) -> bool {
        if let Some(tx) = self.active_cancels.lock().unwrap().remove(run_id) {
            let _ = tx.send(true);
            self.emit(run_id, "abort", "Abort signal sent by user", Some("aborted"));
            true
        } else {
            false
        }
    }

    pub fn abort_all(&self) -> usize {
        let mut map = self.active_cancels.lock().unwrap();
        let count = map.len();
        for (id, tx) in map.drain() {
            let _ = tx.send(true);
            self.emit(&id, "abort", "Global kill-switch triggered", Some("aborted"));
        }
        count
    }

    fn resolve_recipe(&self, name: Option<&str>) -> Option<RecipeConfig> {
        let target = name?;
        let cfg = self.config.lock().unwrap();
        cfg.recipes
            .iter()
            .find(|r| r.name.eq_ignore_ascii_case(target))
            .cloned()
    }

    /// Spawn a task asynchronously in the background and return its RunRecord immediately.
    pub fn spawn_task(&self, spec: TaskSpec) -> Result<RunRecord> {
        let run_id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let repo_path = spec
            .repo_path
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .to_string_lossy()
                    .to_string()
            });

        let record = RunRecord {
            id: run_id.clone(),
            title: spec.title.clone(),
            prompt: spec.prompt.clone(),
            role: spec.role.clone(),
            status: "queued".to_string(),
            subscription: spec.subscription.clone(),
            model: spec.model.clone(),
            repo_path,
            worktree_path: None,
            branch: None,
            output: String::new(),
            error: None,
            tokens_in: 0,
            tokens_out: 0,
            latency_ms: 0,
            context_pct: 0,
            gate_status: "none".to_string(),
            thinking: vec![],
            tool_calls: vec![],
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.insert_run(&record)?;

        let (cancel_tx, cancel_rx) = watch::channel(false);
        self.active_cancels
            .lock()
            .unwrap()
            .insert(run_id.clone(), cancel_tx);

        let orch = self.clone();
        let rec_clone = record.clone();
        tokio::spawn(async move {
            orch.execute_task_inner(rec_clone, spec, cancel_rx).await;
        });

        Ok(record)
    }

    /// Execute a single task and await its completion (used by CLI `run`).
    pub async fn run_task_sync(&self, spec: TaskSpec) -> Result<RunRecord> {
        let run_id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let repo_path = spec
            .repo_path
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| {
                std::env::current_dir()
                    .unwrap_or_else(|_| PathBuf::from("."))
                    .to_string_lossy()
                    .to_string()
            });

        let record = RunRecord {
            id: run_id.clone(),
            title: spec.title.clone(),
            prompt: spec.prompt.clone(),
            role: spec.role.clone(),
            status: "queued".to_string(),
            subscription: spec.subscription.clone(),
            model: spec.model.clone(),
            repo_path,
            worktree_path: None,
            branch: None,
            output: String::new(),
            error: None,
            tokens_in: 0,
            tokens_out: 0,
            latency_ms: 0,
            context_pct: 0,
            gate_status: "none".to_string(),
            thinking: vec![],
            tool_calls: vec![],
            created_at: now.clone(),
            updated_at: now,
        };
        self.store.insert_run(&record)?;
        let (cancel_tx, cancel_rx) = watch::channel(false);
        self.active_cancels
            .lock()
            .unwrap()
            .insert(run_id.clone(), cancel_tx);

        self.execute_task_inner(record, spec, cancel_rx).await;
        Ok(self.store.get_run(&run_id)?.unwrap())
    }

    async fn execute_task_inner(
        &self,
        mut record: RunRecord,
        spec: TaskSpec,
        mut cancel_rx: watch::Receiver<bool>,
    ) {
        let start = Instant::now();
        record.status = "running".to_string();
        let _ = self.store.update_run(&record);
        self.emit(&record.id, "start", &format!("Starting task '{}'", record.title), Some("running"));

        let recipe = self.resolve_recipe(spec.recipe.as_deref());
        let use_worktree = spec.use_worktree
            || recipe.as_ref().map(|r| r.use_worktrees).unwrap_or(false);
        let gates: Vec<GateConfig> = if !spec.gates.is_empty() {
            spec.gates.clone()
        } else {
            recipe.as_ref().map(|r| r.gates.clone()).unwrap_or_default()
        };
        let max_retries = spec
            .max_gate_retries
            .or_else(|| recipe.as_ref().map(|r| r.max_gate_retries))
            .unwrap_or(1);

        let repo_root = PathBuf::from(&record.repo_path);
        let mut working_dir = repo_root.clone();

        if use_worktree {
            let wt_base = self.config.lock().unwrap().worktree_dir.clone();
            match worktree::create_worktree(&repo_root, &wt_base, &record.id, &record.title).await {
                Ok((wt_path, branch)) => {
                    record.worktree_path = Some(wt_path.to_string_lossy().to_string());
                    record.branch = Some(branch.clone());
                    working_dir = wt_path;
                    let _ = self.store.update_run(&record);
                    self.emit(
                        &record.id,
                        "worktree",
                        &format!("Isolated git worktree ready on branch '{branch}'"),
                        None,
                    );
                }
                Err(e) => {
                    self.emit(
                        &record.id,
                        "warn",
                        &format!("Worktree skipped ({e}); continuing in repo root"),
                        None,
                    );
                }
            }
        }

        let mut current_prompt = spec.prompt.clone();
        let compact_threshold = self.config.lock().unwrap().compact_threshold_pct;
        let mut attempt: u32 = 0;

        loop {
            if *cancel_rx.borrow() {
                record.status = "aborted".to_string();
                record.latency_ms = start.elapsed().as_millis() as u64;
                let _ = self.store.update_run(&record);
                self.active_cancels.lock().unwrap().remove(&record.id);
                return;
            }

            let req = AdapterRequest {
                title: record.title.clone(),
                prompt: current_prompt.clone(),
                system_prompt: Some(format!(
                    "You are an autonomous Orbiter Harness worker (role: {}). Working directory: {}. Be concise, complete the task, and report exact changes.",
                    record.role,
                    working_dir.display()
                )),
                model_override: spec.model.clone(),
                working_dir: working_dir.clone(),
                tags: vec!["orbiter-harness".to_string(), record.role.clone()],
            };

            let run_id_ref = record.id.clone();
            let orch_ref = self.clone();
            let exec_fut = self.pool.execute_with_failover(
                &record.role,
                spec.subscription.as_deref(),
                &req,
                move |kind, msg| {
                    orch_ref.emit(&run_id_ref, kind, msg, None);
                },
            );

            let res = tokio::select! {
                _ = cancel_rx.changed() => {
                    record.status = "aborted".to_string();
                    record.latency_ms = start.elapsed().as_millis() as u64;
                    let _ = self.store.update_run(&record);
                    self.active_cancels.lock().unwrap().remove(&record.id);
                    return;
                }
                r = exec_fut => r,
            };

            match res {
                Ok((sub_name, resp)) => {
                    record.subscription = Some(sub_name.clone());
                    record.model = Some(resp.model_used.clone());
                    record.tokens_in += resp.tokens_in;
                    record.tokens_out += resp.tokens_out;
                    record.output = resp.output;
                    if !resp.thinking.is_empty() {
                        record.thinking = resp.thinking;
                    }
                    if !resp.tool_calls.is_empty() {
                        record.tool_calls = resp.tool_calls;
                    }
                    // Estimate context pressure against 128k nominal window
                    let total_tok = record.tokens_in + record.tokens_out;
                    let pct = ((total_tok as f64 / 128_000.0) * 100.0).min(100.0) as u8;
                    record.context_pct = pct;
                    if pct >= compact_threshold {
                        self.emit(
                            &record.id,
                            "context",
                            &format!(
                                "Context pressure at {pct}% (>= {compact_threshold}%): recommend /compact before next chained turn"
                            ),
                            None,
                        );
                    }
                    self.emit(
                        &record.id,
                        "response",
                        &format!(
                            "Completed turn via '{sub_name}' ({} in / {} out tokens)",
                            resp.tokens_in, resp.tokens_out
                        ),
                        None,
                    );
                }
                Err(e) => {
                    record.status = "failed".to_string();
                    record.error = Some(e.to_string());
                    record.latency_ms = start.elapsed().as_millis() as u64;
                    let _ = self.store.update_run(&record);
                    self.emit(&record.id, "error", &e.to_string(), Some("failed"));
                    self.active_cancels.lock().unwrap().remove(&record.id);
                    return;
                }
            }

            if gates.is_empty() {
                record.gate_status = "none".to_string();
                record.status = "done".to_string();
                break;
            }

            let mut all_passed = true;
            let mut failure_summary = String::new();
            for g in &gates {
                self.emit(
                    &record.id,
                    "gate",
                    &format!("Running verification gate '{}' (`{}`)...", g.name, g.command),
                    None,
                );
                match gate::run_gate(g, &working_dir).await {
                    Ok(outcome) if outcome.passed => {
                        self.emit(
                            &record.id,
                            "gate",
                            &format!("Gate '{}' PASSED in {}ms", outcome.name, outcome.duration_ms),
                            None,
                        );
                    }
                    Ok(outcome) => {
                        all_passed = false;
                        self.emit(
                            &record.id,
                            "gate",
                            &format!(
                                "Gate '{}' FAILED (exit {}) in {}ms",
                                outcome.name, outcome.exit_code, outcome.duration_ms
                            ),
                            None,
                        );
                        failure_summary.push_str(&format!(
                            "\n--- Gate '{}' failed (exit {}) ---\n{}\n",
                            outcome.name, outcome.exit_code, outcome.output
                        ));
                    }
                    Err(e) => {
                        all_passed = false;
                        failure_summary.push_str(&format!("\n--- Gate '{}' error: {e} ---\n", g.name));
                    }
                }
            }

            if all_passed {
                record.gate_status = "passed".to_string();
                record.status = "done".to_string();
                break;
            }

            attempt += 1;
            if attempt > max_retries {
                record.gate_status = "failed".to_string();
                record.status = "failed".to_string();
                record.error = Some(format!(
                    "Verification gates failed after {} retries:{failure_summary}",
                    max_retries
                ));
                break;
            }

            self.emit(
                &record.id,
                "retry",
                &format!("Auto-repair attempt {attempt}/{max_retries} using gate failure output"),
                None,
            );
            current_prompt = format!(
                "Original task:\n{}\n\nVerification gates failed with the following output. Fix the issues:\n{}",
                spec.prompt, failure_summary
            );
        }

        record.latency_ms = start.elapsed().as_millis() as u64;
        let _ = self.store.update_run(&record);
        self.emit(
            &record.id,
            "done",
            &format!(
                "Run finished with status '{}' in {}ms",
                record.status, record.latency_ms
            ),
            Some(&record.status),
        );
        self.active_cancels.lock().unwrap().remove(&record.id);
    }
}
