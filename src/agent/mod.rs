//! Orbiter coding-agent loop.
//!
//! The agent works in a loop: each iteration the model is shown the goal, the tool
//! protocol and the compacted history; it answers with `[TOOL]{json}[/TOOL]` blocks
//! which the harness executes in a sandboxed working directory, feeding the results
//! back. The loop **only ends** when the agent calls `done` *and* the verification
//! gates (if any) pass â€” plain-text answers are never accepted as completion; the
//! harness nudges the agent to keep working instead.

pub mod tools;

use crate::config::GateConfig;
use crate::orchestrator::{gate, worktree, Orchestrator};
use crate::pool::adapters::{AdapterRequest, ToolCallTrace};
use crate::store::RunRecord;
use anyhow::Result;
use chrono::Utc;
use serde_json::Value;
use std::collections::{BTreeSet, VecDeque};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tools::{clip, describe_call, execute_tool, ApprovalPolicy, Approver};
use uuid::Uuid;

/// Present in every agent prompt; if a reply contains it, the model just echoed the prompt.
const PROMPT_MARKER: &str = "ORBITER-AGENT-PROTOCOL-V1";
const MAX_CALLS_PER_TURN: usize = 8;
const KEEP_FULL_ITEMS: usize = 14;

#[derive(Debug, Clone)]
pub struct AgentConfig {
    pub goal: String,
    pub title: Option<String>,
    pub role: String,
    pub subscription: Option<String>,
    pub model: Option<String>,
    pub repo_path: PathBuf,
    pub use_worktree: bool,
    /// Hard cap on loop iterations (model turns).
    pub max_iterations: u32,
    /// How many consecutive replies without any tool call are tolerated before giving up.
    pub max_nudges: u32,
    /// Commands that must all pass before `done` is accepted.
    pub verify: Vec<GateConfig>,
    /// How many times `done` may be rejected by verification before the run fails.
    pub max_verify_failures: u32,
    pub policy: ApprovalPolicy,
}

impl AgentConfig {
    pub fn new(goal: impl Into<String>, repo_path: PathBuf) -> Self {
        Self {
            goal: goal.into(),
            title: None,
            role: "coder".to_string(),
            subscription: None,
            model: None,
            repo_path,
            use_worktree: false,
            max_iterations: 40,
            max_nudges: 3,
            verify: vec![],
            max_verify_failures: 6,
            policy: ApprovalPolicy::Auto,
        }
    }
}

#[derive(Debug, Clone)]
pub enum AgentEvent {
    Started { run_id: String, working_dir: String },
    Iteration { n: u32, max: u32 },
    ModelCallStart { subscription: String, model: String },
    ModelCallEnd { subscription: String, model: String, tokens_in: u64, tokens_out: u64 },
    Thought(String),
    ToolCall { name: String, summary: String },
    ToolResult { #[allow(dead_code)] name: String, ok: bool, summary: String },
    Nudge(String),
    VerifyStart { name: String, command: String },
    VerifyResult { name: String, passed: bool, detail: String },
    Done(String),
    Stopped { reason: String },
}

impl AgentEvent {
    fn kind_message(&self) -> (&'static str, String) {
        match self {
            Self::Started { working_dir, .. } => ("agent", format!("Agent started in {working_dir}")),
            Self::Iteration { n, max } => ("agent", format!("Iteration {n}/{max}")),
            Self::ModelCallStart { subscription, model } => {
                ("agent", format!("Waiting for model ({subscription} Â· {model})â€¦"))
            }
            Self::ModelCallEnd { subscription, model, tokens_in, tokens_out } => (
                "response",
                format!("Turn via '{subscription}' Â· {model} ({tokens_in} in / {tokens_out} out tokens)"),
            ),
            Self::Thought(t) => ("thought", clip(t, 300)),
            Self::ToolCall { summary, .. } => ("tool", summary.clone()),
            Self::ToolResult { ok, summary, .. } => ("tool", format!("{} {summary}", if *ok { "âœ“" } else { "âœ—" })),
            Self::Nudge(m) => ("nudge", m.clone()),
            Self::VerifyStart { name, command } => ("gate", format!("Verifying '{name}': {command}")),
            Self::VerifyResult { name, passed, detail } => (
                "gate",
                format!("Verification '{name}' {} {detail}", if *passed { "PASSED" } else { "FAILED" }),
            ),
            Self::Done(s) => ("agent", format!("Agent finished: {}", clip(s, 200))),
            Self::Stopped { reason } => ("agent", format!("Agent stopped: {reason}")),
        }
    }
}

enum Who {
    Assistant,
    Tool,
    Harness,
}

struct Item {
    who: Who,
    text: String,
}

impl Orchestrator {
    /// Create (and persist) the run record for an agent run so callers can return its id immediately.
    pub fn new_agent_record(&self, cfg: &AgentConfig) -> Result<RunRecord> {
        let now = Utc::now().to_rfc3339();
        let title = cfg
            .title
            .clone()
            .unwrap_or_else(|| cfg.goal.chars().take(48).collect());
        let rec = RunRecord {
            id: Uuid::new_v4().to_string(),
            title,
            prompt: cfg.goal.clone(),
            role: cfg.role.clone(),
            status: "queued".to_string(),
            subscription: cfg.subscription.clone(),
            model: cfg.model.clone(),
            repo_path: cfg.repo_path.to_string_lossy().to_string(),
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
        self.store.insert_run(&rec)?;
        Ok(rec)
    }

    /// Run the agent loop to completion and return the final record.
    pub async fn run_agent(
        &self,
        cfg: AgentConfig,
        on_event: &mut (dyn FnMut(AgentEvent) + Send),
        approver: Option<&Approver>,
    ) -> Result<RunRecord> {
        let record = self.new_agent_record(&cfg)?;
        Ok(self.execute_agent(record, cfg, on_event, approver).await)
    }

    fn notify(&self, run_id: &str, on_event: &mut (dyn FnMut(AgentEvent) + Send), ev: AgentEvent) {
        let (kind, msg) = ev.kind_message();
        self.emit(run_id, kind, &msg, None);
        on_event(ev);
    }

    pub async fn execute_agent(
        &self,
        mut record: RunRecord,
        cfg: AgentConfig,
        on_event: &mut (dyn FnMut(AgentEvent) + Send),
        approver: Option<&Approver>,
    ) -> RunRecord {
        let start = Instant::now();
        let run_id = record.id.clone();
        let mut cancel_rx = self.register_cancel(&run_id);

        record.status = "running".to_string();
        let _ = self.store.update_run(&record);

        let mut working_dir = cfg.repo_path.clone();
        if cfg.use_worktree {
            let wt_base = self.config.lock().unwrap().worktree_dir.clone();
            match worktree::create_worktree(&cfg.repo_path, &wt_base, &run_id, &record.title).await {
                Ok((wt_path, branch)) => {
                    record.worktree_path = Some(wt_path.to_string_lossy().to_string());
                    record.branch = Some(branch.clone());
                    working_dir = wt_path;
                    let _ = self.store.update_run(&record);
                    self.emit(&run_id, "worktree", &format!("Isolated git worktree ready on branch '{branch}'"), None);
                }
                Err(e) => {
                    self.emit(&run_id, "warn", &format!("Worktree skipped ({e}); working in repo root"), None);
                }
            }
        }

        self.notify(
            &run_id,
            on_event,
            AgentEvent::Started {
                run_id: run_id.clone(),
                working_dir: working_dir.to_string_lossy().to_string(),
            },
        );

        let snapshot = snapshot_dir(&working_dir);
        let sub_label = cfg.subscription.clone().unwrap_or_else(|| "auto".to_string());
        let model_label = cfg.model.clone().unwrap_or_else(|| "default".to_string());

        let mut items: Vec<Item> = Vec::new();
        let mut touched: BTreeSet<String> = BTreeSet::new();
        let mut iteration: u32 = 0;
        let mut nudges: u32 = 0;
        let mut verify_failures: u32 = 0;
        let mut model_errors: u32 = 0;
        let mut audit_challenged = false;
        let mut ran_ok_command = false;
        let mut recent_calls: VecDeque<String> = VecDeque::new();
        let mut final_summary: Option<String> = None;
        let mut stop_reason: Option<String> = None;
        let mut last_text = String::new();
        let mut aborted = false;

        'outer: loop {
            if *cancel_rx.borrow() {
                aborted = true;
                break;
            }
            if iteration >= cfg.max_iterations {
                stop_reason = Some(format!(
                    "reached the iteration limit ({}) before the task was verified complete",
                    cfg.max_iterations
                ));
                break;
            }
            iteration += 1;
            self.notify(&run_id, on_event, AgentEvent::Iteration { n: iteration, max: cfg.max_iterations });

            let prompt = build_prompt(&cfg, &working_dir, &snapshot, &touched, &items);
            let est_tokens = (prompt.len() / 4) as u64;
            record.context_pct = ((est_tokens as f64 / 128_000.0) * 100.0).min(100.0) as u8;

            let req = AdapterRequest {
                title: record.title.clone(),
                prompt,
                system_prompt: None,
                model_override: cfg.model.clone(),
                working_dir: working_dir.clone(),
                tags: vec!["orbiter-harness".to_string(), "agent".to_string(), cfg.role.clone()],
            };

            self.notify(
                &run_id,
                on_event,
                AgentEvent::ModelCallStart { subscription: sub_label.clone(), model: model_label.clone() },
            );

            let orch_ref = self.clone();
            let rid = run_id.clone();
            let fut = self.pool.execute_with_failover(
                &cfg.role,
                cfg.subscription.as_deref(),
                &req,
                move |kind, msg| orch_ref.emit(&rid, kind, msg, None),
            );
            let res = tokio::select! {
                _ = cancel_rx.changed() => {
                    aborted = true;
                    break 'outer;
                }
                r = fut => r,
            };

            let (sub_name, resp) = match res {
                Ok(pair) => pair,
                Err(e) => {
                    model_errors += 1;
                    iteration -= 1; // a failed model call is not a turn of progress
                    if model_errors > 2 {
                        stop_reason = Some(format!("model call failed repeatedly: {e}"));
                        break;
                    }
                    self.emit(&run_id, "warn", &format!("Model call failed ({e}); retryingâ€¦"), None);
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    continue;
                }
            };

            if resp.output.contains(PROMPT_MARKER) {
                // The LS returned our own prompt instead of a reply.
                model_errors += 1;
                iteration -= 1;
                if model_errors > 2 {
                    stop_reason = Some("the model kept echoing the prompt instead of answering".to_string());
                    break;
                }
                self.emit(&run_id, "warn", "Model echoed the prompt; retryingâ€¦", None);
                tokio::time::sleep(Duration::from_secs(2)).await;
                continue;
            }
            model_errors = 0;

            record.subscription = Some(sub_name.clone());
            record.model = Some(resp.model_used.clone());
            record.tokens_in += resp.tokens_in;
            record.tokens_out += resp.tokens_out;
            self.notify(
                &run_id,
                on_event,
                AgentEvent::ModelCallEnd {
                    subscription: sub_name,
                    model: resp.model_used.clone(),
                    tokens_in: resp.tokens_in,
                    tokens_out: resp.tokens_out,
                },
            );

            let (prose, calls, parse_errors) = parse_response(&resp.output);
            if !prose.is_empty() {
                last_text = prose.clone();
                if record.thinking.len() < 40 {
                    record.thinking.push(clip(&prose, 600));
                }
                self.notify(&run_id, on_event, AgentEvent::Thought(prose));
            }
            items.push(Item { who: Who::Assistant, text: clip(resp.output.trim(), 6000) });

            if !parse_errors.is_empty() {
                let msg = format!(
                    "Your last reply had malformed tool blocks: {}. Re-emit them as valid JSON between [TOOL] and [/TOOL].",
                    parse_errors.join("; ")
                );
                self.notify(&run_id, on_event, AgentEvent::Nudge(clip(&msg, 200)));
                items.push(Item { who: Who::Harness, text: msg });
            }

            if calls.is_empty() {
                nudges += 1;
                if nudges > cfg.max_nudges {
                    stop_reason = Some(
                        "the agent kept replying without tool calls and never called `done` (nudge limit reached)"
                            .to_string(),
                    );
                    break;
                }
                let msg = format!(
                    "Harness: your last reply contained no executable [TOOL] block and you have NOT called `done`, so the task is not finished. Continue working with tool calls ({nudges}/{}); call `done` only once the goal is fully achieved and verified.",
                    cfg.max_nudges
                );
                self.notify(&run_id, on_event, AgentEvent::Nudge(format!("no tool call ({nudges}/{}): asking the agent to continue", cfg.max_nudges)));
                items.push(Item { who: Who::Harness, text: msg });
                let _ = self.store.update_run(&record);
                continue;
            }
            nudges = 0;

            if calls.len() > MAX_CALLS_PER_TURN {
                items.push(Item {
                    who: Who::Harness,
                    text: format!(
                        "Only the first {MAX_CALLS_PER_TURN} tool calls were executed this turn; re-send the remaining {} in your next reply.",
                        calls.len() - MAX_CALLS_PER_TURN
                    ),
                });
            }

            for call in calls.iter().take(MAX_CALLS_PER_TURN) {
                let name = call.get("tool").and_then(Value::as_str).unwrap_or("").to_string();

                if name == "done" {
                    let summary = call
                        .get("summary")
                        .and_then(Value::as_str)
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| last_text.clone());

                    // Guard against lazy completion: nothing changed and nothing verified.
                    if cfg.verify.is_empty() && !audit_challenged && touched.is_empty() && !ran_ok_command {
                        audit_challenged = true;
                        let msg = "Harness: `done` rejected once â€” you have not modified any file or run any command successfully. If the goal truly needs no changes, call `done` again and explain precisely why; otherwise keep working.".to_string();
                        self.notify(&run_id, on_event, AgentEvent::Nudge("done rejected: no changes or checks yet".to_string()));
                        items.push(Item { who: Who::Harness, text: msg });
                        continue 'outer;
                    }

                    let mut failures = String::new();
                    for g in &cfg.verify {
                        self.notify(
                            &run_id,
                            on_event,
                            AgentEvent::VerifyStart { name: g.name.clone(), command: g.command.clone() },
                        );
                        match gate::run_gate(g, &working_dir).await {
                            Ok(o) if o.passed => {
                                self.notify(
                                    &run_id,
                                    on_event,
                                    AgentEvent::VerifyResult {
                                        name: g.name.clone(),
                                        passed: true,
                                        detail: format!("in {}ms", o.duration_ms),
                                    },
                                );
                            }
                            Ok(o) => {
                                self.notify(
                                    &run_id,
                                    on_event,
                                    AgentEvent::VerifyResult {
                                        name: g.name.clone(),
                                        passed: false,
                                        detail: format!("(exit {})", o.exit_code),
                                    },
                                );
                                failures.push_str(&format!(
                                    "\n--- verification '{}' (`{}`) failed with exit {} ---\n{}\n",
                                    g.name, g.command, o.exit_code, o.output
                                ));
                            }
                            Err(e) => {
                                self.notify(
                                    &run_id,
                                    on_event,
                                    AgentEvent::VerifyResult { name: g.name.clone(), passed: false, detail: e.to_string() },
                                );
                                failures.push_str(&format!("\n--- verification '{}' error: {e} ---\n", g.name));
                            }
                        }
                    }

                    if !failures.is_empty() {
                        verify_failures += 1;
                        record.gate_status = "failed".to_string();
                        if verify_failures >= cfg.max_verify_failures {
                            stop_reason = Some(format!(
                                "verification still failing after {verify_failures} attempts to finish"
                            ));
                            break 'outer;
                        }
                        items.push(Item {
                            who: Who::Harness,
                            text: format!(
                                "`done` REJECTED: the verification commands failed ({verify_failures}/{}). The task is not complete. Fix the problems below, re-run the checks yourself, then call `done` again.{}",
                                cfg.max_verify_failures,
                                clip(&failures, 5000)
                            ),
                        });
                        continue 'outer;
                    }

                    if !cfg.verify.is_empty() {
                        record.gate_status = "passed".to_string();
                    }
                    final_summary = Some(summary);
                    break 'outer;
                }

                let summary = describe_call(call);
                self.notify(&run_id, on_event, AgentEvent::ToolCall { name: name.clone(), summary: summary.clone() });
                if record.tool_calls.len() >= 300 {
                    record.tool_calls.remove(0);
                }
                record.tool_calls.push(ToolCallTrace { name: name.clone(), summary: summary.clone() });

                let sig = call.to_string();
                recent_calls.push_back(sig.clone());
                if recent_calls.len() > 8 {
                    recent_calls.pop_front();
                }
                let repeats = recent_calls.iter().rev().take_while(|s| **s == sig).count();
                if repeats >= 6 {
                    stop_reason = Some(format!("stalled: the identical call `{summary}` was repeated {repeats} times"));
                    break 'outer;
                }

                let outcome = tokio::select! {
                    _ = cancel_rx.changed() => {
                        aborted = true;
                        break 'outer;
                    }
                    o = execute_tool(call, &working_dir, cfg.policy, approver) => o,
                };

                if let Some(t) = &outcome.touched {
                    touched.insert(t.clone());
                }
                if outcome.ran_command && outcome.ok {
                    ran_ok_command = true;
                }
                if let Some(last) = record.tool_calls.last_mut() {
                    last.summary = format!("{summary} Â· {}", clip(&outcome.summary, 80));
                }
                self.notify(
                    &run_id,
                    on_event,
                    AgentEvent::ToolResult { name: name.clone(), ok: outcome.ok, summary: clip(&outcome.summary, 160) },
                );

                let mut body = format!(
                    "{summary} -> {}\n{}",
                    if outcome.ok { "OK" } else { "ERROR" },
                    clip(&outcome.output, 8000)
                );
                if repeats == 3 {
                    body.push_str("\nHarness warning: you have issued this exact call 3 times in a row with no progress. Change your approach.");
                }
                items.push(Item { who: Who::Tool, text: body });
            }

            let _ = self.store.update_run(&record);
        }

        // ----- finalize -----
        record.latency_ms = start.elapsed().as_millis() as u64;
        let files_note = if touched.is_empty() {
            String::new()
        } else {
            format!(
                "\n\n**Files changed:** {}",
                touched.iter().cloned().collect::<Vec<_>>().join(", ")
            )
        };

        if aborted {
            record.status = "aborted".to_string();
            record.output = format!("Aborted by user after {iteration} iteration(s).{files_note}");
            self.notify(&run_id, on_event, AgentEvent::Stopped { reason: "aborted by user".to_string() });
        } else if let Some(summary) = final_summary {
            record.status = "done".to_string();
            record.output = format!("{summary}{files_note}");
            self.notify(&run_id, on_event, AgentEvent::Done(summary));
        } else {
            let reason = stop_reason.unwrap_or_else(|| "agent stopped".to_string());
            record.status = "failed".to_string();
            record.error = Some(reason.clone());
            record.output = format!(
                "**Agent stopped before finishing:** {reason}\n\n{}{files_note}",
                clip(&last_text, 1500)
            );
            self.notify(&run_id, on_event, AgentEvent::Stopped { reason });
        }

        let _ = self.store.update_run(&record);
        self.emit(
            &run_id,
            "done",
            &format!("Run finished with status '{}' in {}ms", record.status, record.latency_ms),
            Some(&record.status),
        );
        self.clear_cancel(&run_id);
        record
    }
}

fn snapshot_dir(dir: &Path) -> String {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return "(cannot read working directory)".to_string();
    };
    let mut entries: Vec<(bool, String)> = rd
        .filter_map(|e| e.ok())
        .map(|e| (e.path().is_dir(), e.file_name().to_string_lossy().to_string()))
        .filter(|(_, n)| n != ".git" && n != "target" && n != "node_modules")
        .collect();
    entries.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.to_lowercase().cmp(&b.1.to_lowercase())));
    let total = entries.len();
    let mut lines: Vec<String> = entries
        .into_iter()
        .take(60)
        .map(|(d, n)| if d { format!("{n}/") } else { n })
        .collect();
    if total > 60 {
        lines.push(format!("â€¦ and {} more", total - 60));
    }
    if lines.is_empty() {
        "(empty directory)".to_string()
    } else {
        lines.join("  ")
    }
}

fn build_prompt(
    cfg: &AgentConfig,
    working_dir: &Path,
    snapshot: &str,
    touched: &BTreeSet<String>,
    items: &[Item],
) -> String {
    let platform = if cfg!(windows) { "Windows (commands run in PowerShell)" } else { "Unix (commands run in sh)" };
    let mut p = String::new();
    p.push_str(&format!(
        "You are ORBITER, an autonomous coding agent running inside Orbiter Harness. [{PROMPT_MARKER}]\n\
You work in a LOOP: every turn you may emit tool calls; the harness executes them in the working directory and sends you the results; you keep going until the goal is fully achieved and verified. The ONLY way to finish is the `done` tool. A reply without tool calls does NOT finish the task â€” the harness will ask you to continue.\n\n\
Working directory: {}\nPlatform: {platform}\nTop-level entries: {snapshot}\n\n\
TOOLS. Emit each call as one JSON object wrapped in the markers [TOOL] and [/TOOL] (several per turn are allowed and run in order, max {MAX_CALLS_PER_TURN}). Fields:\n\
- list_dir: path\n\
- read_file: path, optional start_line, end_line (1-based)\n\
- search: pattern (case-insensitive text), optional path\n\
- write_file: path, content (creates directories; overwrites)\n\
- edit_file: path, old (exact existing text, unique in the file), new, optional replace_all (true/false)\n\
- run_command: command, optional timeout_secs (default 120)\n\
- done: summary (what you changed and how you verified it)\n\
Example of the exact format: the marker [TOOL], then {{\"tool\":\"read_file\",\"path\":\"src/main.rs\"}}, then the marker [/TOOL].\n\n\
RULES:\n\
1. Act ONLY through [TOOL] blocks. Do NOT use any built-in tools of your host environment.\n\
2. Explore before editing (list_dir / search / read_file). Prefer edit_file over rewriting whole files.\n\
3. After changing code, verify it by running the project's build/tests with run_command and fix failures.\n\
4. Paths are relative to the working directory; you cannot leave it. Never touch .git. Never push.\n\
5. Keep prose short. Never end a turn with plain text only: if work remains, emit tool calls.\n\
6. Call `done` only when the goal is fully achieved and verified.\n",
        working_dir.display()
    ));

    if !cfg.verify.is_empty() {
        p.push_str("\nVERIFICATION: when you call `done` the harness runs these commands; `done` is REJECTED until all pass, so run them yourself first:\n");
        for g in &cfg.verify {
            p.push_str(&format!("- {}: {}\n", g.name, g.command));
        }
    }

    p.push_str(&format!("\nGOAL:\n{}\n", cfg.goal.trim()));

    if !touched.is_empty() {
        p.push_str(&format!(
            "\nFiles you have modified so far: {}\n",
            touched.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }

    p.push_str("\n--- HISTORY (oldest first; older entries are shortened) ---\n");
    if items.is_empty() {
        p.push_str("(no actions yet â€” start by exploring the workspace)\n");
    }
    let n = items.len();
    for (i, item) in items.iter().enumerate() {
        let recent = i + KEEP_FULL_ITEMS >= n;
        let label = match item.who {
            Who::Assistant => "YOU",
            Who::Tool => "TOOL RESULT",
            Who::Harness => "HARNESS",
        };
        let text = if recent {
            clip(&item.text, 3500)
        } else {
            clip(&item.text.replace('\n', " "), 220)
        };
        p.push_str(&format!("[{label}] {text}\n"));
    }
    p.push_str("--- END OF HISTORY ---\n\nYour turn: emit your next tool call(s) now.");
    p
}

fn strip_fences(s: &str) -> &str {
    let s = s.trim();
    let s = s
        .strip_prefix("```json")
        .or_else(|| s.strip_prefix("```"))
        .unwrap_or(s);
    s.strip_suffix("```").unwrap_or(s).trim()
}

/// Split a model reply into (prose, tool calls, parse errors).
pub fn parse_response(text: &str) -> (String, Vec<Value>, Vec<String>) {
    const START: &str = "[TOOL]";
    const END: &str = "[/TOOL]";
    let mut prose = String::new();
    let mut calls = Vec::new();
    let mut errors = Vec::new();
    let mut rest = text;
    loop {
        let Some(s) = rest.find(START) else {
            prose.push_str(rest);
            break;
        };
        prose.push_str(&rest[..s]);
        let after = &rest[s + START.len()..];
        let Some(e) = after.find(END) else {
            errors.push("unterminated [TOOL] block (missing [/TOOL])".to_string());
            break;
        };
        let raw = strip_fences(&after[..e]);
        match serde_json::from_str::<Value>(raw) {
            Ok(v) if v.get("tool").and_then(Value::as_str).is_some() => calls.push(v),
            Ok(_) => errors.push("a [TOOL] block must be a JSON object with a \"tool\" field".to_string()),
            Err(err) => errors.push(format!("invalid JSON in a [TOOL] block ({err})")),
        }
        rest = &after[e + END.len()..];
    }
    (prose.trim().to_string(), calls, errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_multiple_blocks_prose_and_fences() {
        let text = "Let me look.\n[TOOL]{\"tool\":\"list_dir\",\"path\":\".\"}[/TOOL]\nthen\n[TOOL]\n```json\n{\"tool\":\"read_file\",\"path\":\"a.rs\"}\n```\n[/TOOL]";
        let (prose, calls, errs) = parse_response(text);
        assert!(errs.is_empty(), "{errs:?}");
        assert_eq!(calls.len(), 2);
        assert_eq!(calls[1]["path"], "a.rs");
        assert!(prose.contains("Let me look.") && prose.contains("then"));
    }

    #[test]
    fn reports_malformed_and_unterminated_blocks() {
        let (_, calls, errs) = parse_response("[TOOL]{not json}[/TOOL] [TOOL]{\"x\":1}[/TOOL] [TOOL]{\"tool\":\"done\"");
        assert!(calls.is_empty());
        assert_eq!(errs.len(), 3);
    }

    #[test]
    fn plain_text_has_no_calls() {
        let (prose, calls, errs) = parse_response("All done, nothing to do.");
        assert!(calls.is_empty() && errs.is_empty());
        assert_eq!(prose, "All done, nothing to do.");
    }

    #[test]
    fn prompt_compacts_old_history_and_lists_verification() {
        let mut cfg = AgentConfig::new("fix the bug", PathBuf::from("."));
        cfg.verify = vec![GateConfig { name: "tests".into(), command: "cargo test".into(), timeout_secs: 60 }];
        let items: Vec<Item> = (0..30)
            .map(|i| Item { who: Who::Tool, text: format!("line1\nline2 result {i} {}", "x".repeat(500)) })
            .collect();
        let p = build_prompt(&cfg, Path::new("."), "src/", &BTreeSet::new(), &items);
        assert!(p.contains(PROMPT_MARKER));
        assert!(p.contains("tests: cargo test"));
        assert!(p.contains("fix the bug"));
        // Oldest entry is shortened onto one line, newest keeps its original line breaks.
        assert!(p.contains("line1 line2 result 0"));
        assert!(!p.contains("line1\nline2 result 0"));
        assert!(p.contains("line1\nline2 result 29"));
    }
}
