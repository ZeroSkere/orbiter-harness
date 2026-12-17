use crate::orchestrator::{worktree, Orchestrator, TaskSpec};
use anyhow::Result;
use serde_json::{json, Value};
use std::io::{self, BufRead, Write};
use std::path::Path;

pub async fn run_stdio_server(orch: Orchestrator) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) if !l.trim().is_empty() => l,
            Ok(_) => continue,
            Err(_) => break,
        };

        let req: Value = match serde_json::from_str(&line) {
            Ok(v) => v,
            Err(e) => {
                write_json(&mut stdout, &json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": { "code": -32700, "message": format!("Parse error: {e}") }
                }))?;
                continue;
            }
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        // Notifications have no id
        if id.is_none() {
            continue;
        }
        let id = id.unwrap();

        let response = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "orbiter-harness",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tool_definitions() }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match dispatch_tool(&orch, name, args).await {
                    Ok(val) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": serde_json::to_string_pretty(&val).unwrap_or_default()
                            }]
                        }
                    }),
                    Err(e) => json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "isError": true,
                            "content": [{ "type": "text", "text": e.to_string() }]
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };

        write_json(&mut stdout, &response)?;
    }

    Ok(())
}

fn write_json(stdout: &mut io::Stdout, value: &Value) -> Result<()> {
    let s = serde_json::to_string(value)?;
    writeln!(stdout, "{s}")?;
    stdout.flush()?;
    Ok(())
}

fn tool_definitions() -> Value {
    json!([
        {
            "name": "pool_status",
            "description": "Inspect all configured subscriptions, active load, cooldowns, token totals, and routing strategy.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "spawn_task",
            "description": "Dispatch a single agent task through the multi-subscription failover router (optionally in an isolated git worktree with a verification recipe).",
            "inputSchema": {
                "type": "object",
                "required": ["title", "prompt"],
                "properties": {
                    "title": { "type": "string" },
                    "prompt": { "type": "string" },
                    "role": { "type": "string", "default": "coder" },
                    "subscription": { "type": "string" },
                    "model": { "type": "string" },
                    "repo_path": { "type": "string" },
                    "use_worktree": { "type": "boolean", "default": false },
                    "recipe": { "type": "string" }
                }
            }
        },
        {
            "name": "spawn_swarm",
            "description": "Spawn multiple parallel tasks across all healthy subscriptions in isolated git worktrees.",
            "inputSchema": {
                "type": "object",
                "required": ["tasks"],
                "properties": {
                    "repo_path": { "type": "string" },
                    "use_worktrees": { "type": "boolean", "default": true },
                    "recipe": { "type": "string" },
                    "tasks": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "required": ["title", "prompt"],
                            "properties": {
                                "title": { "type": "string" },
                                "prompt": { "type": "string" },
                                "role": { "type": "string" },
                                "subscription": { "type": "string" }
                            }
                        }
                    }
                }
            }
        },
        {
            "name": "task_status",
            "description": "Check status, output, tokens, and gate result for a run ID (or list recent runs when run_id is omitted).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "run_id": { "type": "string" },
                    "limit": { "type": "integer", "default": 15 }
                }
            }
        },
        {
            "name": "worktree_diff",
            "description": "Inspect git diff for an isolated worktree path created by Orbiter Harness.",
            "inputSchema": {
                "type": "object",
                "required": ["path"],
                "properties": {
                    "path": { "type": "string" }
                }
            }
        },
        {
            "name": "abort_run",
            "description": "Abort a running worker by run_id, or abort all active workers when run_id is omitted.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "run_id": { "type": "string" }
                }
            }
        },
        {
            "name": "browser_read",
            "description": "Read the active Chromium tab state (URL, title, selection, visible text) synced from the Orbiter Harness Chrome Extension.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "browser_dom_map",
            "description": "Request an interactive Set-of-Marks DOM map ([1]..[N], with password fields strictly redacted) from the connected Chrome Extension.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "browser_act",
            "description": "Send a live browser command (navigate, read_page, dom_map, dom_click, dom_type, clear_marks, click, type, scroll, screenshot) to the connected Orbiter Harness Chrome Extension.",
            "inputSchema": {
                "type": "object",
                "required": ["action"],
                "properties": {
                    "action": { "type": "string", "enum": ["navigate", "read_page", "dom_map", "dom_click", "dom_type", "clear_marks", "click", "type", "scroll", "screenshot"] },
                    "url": { "type": "string" },
                    "selector": { "type": "string" },
                    "element_id": { "type": "integer" },
                    "text": { "type": "string" },
                    "delta_y": { "type": "integer" }
                }
            }
        }
    ])
}

async fn dispatch_tool(orch: &Orchestrator, name: &str, args: Value) -> Result<Value> {
    match name {
        "pool_status" => {
            let routing = orch.config.lock().unwrap().routing.clone();
            Ok(json!({
                "routing": routing,
                "subscriptions": orch.pool.snapshots(),
            }))
        }
        "spawn_task" => {
            let spec: TaskSpec = serde_json::from_value(args)?;
            let rec = orch.spawn_task(spec)?;
            Ok(json!(rec))
        }
        "spawn_swarm" => {
            let repo_path = args.get("repo_path").and_then(|v| v.as_str()).map(String::from);
            let use_wt = args
                .get("use_worktrees")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let recipe = args.get("recipe").and_then(|v| v.as_str()).map(String::from);
            let tasks_val = args
                .get("tasks")
                .and_then(|v| v.as_array())
                .ok_or_else(|| anyhow::anyhow!("tasks array required"))?;
            let mut spawned = Vec::new();
            for item in tasks_val {
                let mut spec: TaskSpec = serde_json::from_value(item.clone())?;
                if spec.repo_path.is_none() {
                    spec.repo_path = repo_path.clone();
                }
                if !spec.use_worktree {
                    spec.use_worktree = use_wt;
                }
                if spec.recipe.is_none() {
                    spec.recipe = recipe.clone();
                }
                spawned.push(orch.spawn_task(spec)?);
            }
            Ok(json!({ "spawned": spawned.len(), "runs": spawned }))
        }
        "task_status" => {
            if let Some(id) = args.get("run_id").and_then(|v| v.as_str()) {
                let run = orch.store.get_run(id)?;
                let events = orch.store.list_events(id, 30)?;
                Ok(json!({ "run": run, "events": events }))
            } else {
                let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(15) as usize;
                let runs = orch.store.list_runs(limit)?;
                Ok(json!({ "runs": runs }))
            }
        }
        "worktree_diff" => {
            let path = args
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("path required"))?;
            let diff = worktree::worktree_diff(Path::new(path)).await?;
            Ok(json!({ "path": path, "diff": diff }))
        }
        "abort_run" => {
            if let Some(id) = args.get("run_id").and_then(|v| v.as_str()) {
                Ok(json!({ "aborted": orch.abort_run(id) }))
            } else {
                Ok(json!({ "aborted_count": orch.abort_all() }))
            }
        }
        "browser_read" => Ok(json!(orch.browser.get_state())),
        "browser_dom_map" => {
            let cmd = orch
                .browser
                .enqueue_command("dom_map".to_string(), None, None, None, None, None);
            Ok(json!({
                "queued_command": cmd,
                "cached_elements": orch.browser.get_state().dom_elements,
            }))
        }
        "browser_act" => {
            let action = args
                .get("action")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("action required"))?
                .to_string();
            let cmd = orch.browser.enqueue_command(
                action,
                args.get("url").and_then(|v| v.as_str()).map(String::from),
                args.get("selector").and_then(|v| v.as_str()).map(String::from),
                args.get("element_id").and_then(|v| v.as_u64()).map(|n| n as u32),
                args.get("text").and_then(|v| v.as_str()).map(String::from),
                args.get("delta_y").and_then(|v| v.as_i64()).map(|n| n as i32),
            );
            Ok(json!(cmd))
        }
        other => anyhow::bail!("unknown tool '{other}'"),
    }
}
