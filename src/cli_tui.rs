//! Interactive Hermes-style CLI / REPL for Orbiter Harness (`orbiter-harness cli` / `chat`).
//! Uses pure Rust + ANSI TrueColor (ORBITER Design System palette: #6489F5, #E8ECF2, #929BA8, #66707E).

use crate::agent::tools::{ApprovalPolicy, Approver};
use crate::agent::{AgentConfig, AgentEvent};
use crate::config::GateConfig;
use crate::orchestrator::{Orchestrator, TaskSpec};
use crate::pool::adapters::antigravity;
use crate::store::{ChatMessage, ChatThread, RunRecord};
use anyhow::Result;
use chrono::Utc;
use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use uuid::Uuid;

// ORBITER Permanent Design System ANSI TrueColor escapes
const RESET: &str = "\x1b[0m";
const BOLD: &str = "\x1b[1m";
const DIM: &str = "\x1b[2m";
const ACCENT: &str = "\x1b[38;2;100;137;245m"; // #6489F5
const TEXT_PRI: &str = "\x1b[38;2;232;236;242m"; // #E8ECF2
const TEXT_SEC: &str = "\x1b[38;2;146;155;168m"; // #929BA8
const TEXT_TER: &str = "\x1b[38;2;102;112;126m"; // #66707E
const BORDER: &str = "\x1b[38;2;41;47;56m"; // #292F38
const GREEN: &str = "\x1b[38;2;74;222;128m";
const AMBER: &str = "\x1b[38;2;251;191;36m";
const RED: &str = "\x1b[38;2;248;113;113m";

/// Enable UTF-8 output and ANSI TrueColor escapes in classic Windows cmd.exe & PowerShell.
#[cfg(windows)]
pub fn enable_console_ansi() {
    use windows::Win32::System::Console::{
        GetConsoleMode, GetStdHandle, SetConsoleMode, SetConsoleOutputCP, CONSOLE_MODE,
        ENABLE_VIRTUAL_TERMINAL_PROCESSING, STD_OUTPUT_HANDLE,
    };
    unsafe {
        let _ = SetConsoleOutputCP(65001);
        if let Ok(handle) = GetStdHandle(STD_OUTPUT_HANDLE) {
            let mut mode = CONSOLE_MODE(0);
            if GetConsoleMode(handle, &mut mode).is_ok() {
                let _ = SetConsoleMode(handle, mode | ENABLE_VIRTUAL_TERMINAL_PROCESSING);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn enable_console_ansi() {}

pub fn render_banner_lines(
    ls_ok: bool,
    sub_count: usize,
    model: &str,
    role: &str,
    sub_name: Option<&str>,
    repo_root: &PathBuf,
) -> String {
    // Uses universal CP437/Unicode block & dot glyphs that render cleanly in cmd.exe, PowerShell, and Windows Terminal
    let logo_lines = [
        "   ░▒▓▓▓▒░   ",
        "  ▒▓▀   ▀▓▒  ",
        " ▒▓  ░●░  ▓▒ ",
        "  ▒▓▄   ▄▓▒  ",
        "   ░▒▓▓▓▒░   ",
    ];

    let wordmark = [
        " ░▓▓▓░  ▓▓▓▓░  ▓▓▓▓░  ▓▓ ▓▓▓▓▓▓ ▓▓▓▓▓ ▓▓▓▓░ ",
        " ▓▀ ▀▓  ▓▀ ▀▓  ▓▀ ▀▓  ▓▓   ▓▓   ▓▓    ▓▀ ▀▓ ",
        " ▓   ▓  ▓▓▓▓░  ▓▓▓▓░  ▓▓   ▓▓   ▓▓▓▓  ▓▓▓▓░ ",
        " ▓▄ ▄▓  ▓▀ ▀▓  ▓▀ ▀▓  ▓▓   ▓▓   ▓▓    ▓▀ ▀▓ ",
        " ░▓▓▓░  ▓▓ ▓▓  ▓▓▓▓░  ▓▓   ▓▓   ▓▓▓▓▓ ▓▓ ▓▓ ",
    ];

    let ls_badge = if ls_ok {
        format!("{GREEN}● connected{RESET}")
    } else {
        format!("{AMBER}○ standby{RESET}")
    };
    let route_label = sub_name.unwrap_or("auto-failover");
    let repo_short = repo_root
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(".");

    let mut out = String::new();
    out.push('\n');
    for i in 0..logo_lines.len() {
        out.push_str(&format!(
            "  {ACCENT}{}{RESET}  {TEXT_PRI}{BOLD}{}{RESET}\n",
            logo_lines[i], wordmark[i]
        ));
    }
    out.push_str(&format!(
        "                 {TEXT_SEC}HARNESS v0.5.0 · Autonomous Coding Agent & Orchestrator{RESET}\n"
    ));

    out.push_str(&format!(
        "\n  {BORDER}┌─────────────────────────────────────────────────────────────────────┐{RESET}\n"
    ));
    out.push_str(&format!(
        "  {BORDER}│{RESET} {TEXT_SEC}Antigravity LS{RESET} {ls_badge}  {BORDER}│{RESET} {TEXT_SEC}Pool{RESET} {TEXT_PRI}{sub_count} sub(s){RESET}  {BORDER}│{RESET} {TEXT_SEC}Route{RESET} {ACCENT}{route_label}{RESET}\n"
    ));
    out.push_str(&format!(
        "  {BORDER}│{RESET} {TEXT_SEC}Model{RESET} {TEXT_PRI}{model}{RESET}  {BORDER}│{RESET} {TEXT_SEC}Role{RESET} {TEXT_PRI}{role}{RESET}  {BORDER}│{RESET} {TEXT_SEC}Workspace{RESET} {TEXT_TER}{repo_short}{RESET}\n"
    ));
    out.push_str(&format!(
        "  {BORDER}└─────────────────────────────────────────────────────────────────────┘{RESET}\n"
    ));
    out.push_str(&format!(
        "  {TEXT_TER}Type a message or goal, or use {TEXT_SEC}/help{TEXT_TER}, {TEXT_SEC}/agent{TEXT_TER}, {TEXT_SEC}/code{TEXT_TER}, {TEXT_SEC}/verify{TEXT_TER}, {TEXT_SEC}/model{TEXT_TER}, {TEXT_SEC}/exit{RESET}\n\n"
    ));
    out
}

fn print_help() {
    println!("  {ACCENT}{BOLD}Orbiter CLI Commands{RESET}");
    println!("  {TEXT_PRI}/model <name>{RESET}      {TEXT_SEC}Switch model (pro, flash, gemini-4-neon){RESET}");
    println!("  {TEXT_PRI}/sub <name|auto>{RESET}   {TEXT_SEC}Pin a subscription or restore auto-failover{RESET}");
    println!("  {TEXT_PRI}/role <role>{RESET}       {TEXT_SEC}Switch agent role (coder, planner, reviewer){RESET}");
    println!("  {TEXT_PRI}/pool{RESET}              {TEXT_SEC}Show subscriptions & live health/quota{RESET}");
    println!("  {TEXT_PRI}/status{RESET}            {TEXT_SEC}Show Antigravity LS, tray server & browser status{RESET}");
    println!("  {TEXT_PRI}/browser <url>{RESET}     {TEXT_SEC}Navigate your Chrome tab via Orbiter extension{RESET}");
    println!("  {TEXT_PRI}/dom{RESET}               {TEXT_SEC}Map interactive [1..N] controls on active Chrome tab{RESET}");
    println!("  {TEXT_PRI}/shot{RESET}              {TEXT_SEC}Capture screenshot of active Chrome tab{RESET}");
    println!("  {ACCENT}{BOLD}Coding agent (autonomous loop){RESET}");
    println!("  {TEXT_PRI}/agent [on|off]{RESET}     {TEXT_SEC}Every message becomes an agent loop that reads/edits files & runs commands until done{RESET}");
    println!("  {TEXT_PRI}/code <goal>{RESET}         {TEXT_SEC}Run the agent loop once on a goal (alias: /loop){RESET}");
    println!("  {TEXT_PRI}/verify <cmd>{RESET}         {TEXT_SEC}Agent cannot finish until <cmd> passes (e.g. cargo test); empty = clear{RESET}");
    println!("  {TEXT_PRI}/approve auto|ask|ro{RESET}  {TEXT_SEC}Ask before commands (default), run everything, or read-only{RESET}");
    println!("  {TEXT_PRI}/iters <n>{RESET}            {TEXT_SEC}Max loop iterations (default 40){RESET}\n");
    println!("  {ACCENT}{BOLD}Chat & routing{RESET}");
    println!("  {TEXT_PRI}/worktree{RESET}          {TEXT_SEC}Toggle isolated git worktree execution{RESET}");
    println!("  {TEXT_PRI}/compact{RESET}           {TEXT_SEC}Compact conversation context{RESET}");
    println!("  {TEXT_PRI}/new{RESET}               {TEXT_SEC}Start a fresh conversation thread{RESET}");
    println!("  {TEXT_PRI}/clear{RESET}             {TEXT_SEC}Clear terminal screen and redraw banner{RESET}");
    println!("  {TEXT_PRI}/exit{RESET}              {TEXT_SEC}Exit Orbiter CLI{RESET}\n");
}

pub async fn run_browser_cli_action(port: u16, action: &str, arg: Option<&str>) -> Result<()> {
    let base = format!("http://127.0.0.1:{port}");
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(12))
        .build()?;

    let payload = match action {
        "navigate" | "go" | "open" => serde_json::json!({
            "action": "navigate",
            "url": arg.unwrap_or("https://www.google.com"),
        }),
        "dom" | "dom_map" => serde_json::json!({ "action": "dom_map" }),
        "shot" | "screenshot" => serde_json::json!({ "action": "screenshot" }),
        "read" | "read_page" => serde_json::json!({ "action": "read_page" }),
        "scroll" => serde_json::json!({
            "action": "scroll",
            "delta_y": arg.and_then(|s| s.parse::<i32>().ok()).unwrap_or(500),
        }),
        "click" | "dom_click" => {
            if let Some(id) = arg.and_then(|s| s.parse::<u32>().ok()) {
                serde_json::json!({ "action": "dom_click", "element_id": id })
            } else {
                serde_json::json!({ "action": "click", "selector": arg.unwrap_or("") })
            }
        }
        other => {
            if other.starts_with("http://") || other.starts_with("https://") {
                serde_json::json!({ "action": "navigate", "url": other })
            } else {
                serde_json::json!({ "action": "navigate", "url": format!("https://{other}") })
            }
        }
    };

    let resp = client
        .post(format!("{base}/api/browser/command"))
        .json(&payload)
        .send()
        .await;

    let Ok(r) = resp else {
        println!(
            "  {AMBER}Harness background server not reachable on {base}.{RESET} Run {TEXT_PRI}orb app --background{RESET} first.\n"
        );
        return Ok(());
    };
    let val: serde_json::Value = r.json().await.unwrap_or_default();
    let cmd_id = val.get("id").and_then(|v| v.as_str()).unwrap_or("");
    if cmd_id.is_empty() {
        println!("  {RED}Failed to enqueue browser command.{RESET}\n");
        return Ok(());
    }

    print!("  {ACCENT}⚡{RESET} {TEXT_SEC}Executing in Chrome…{RESET}");
    let _ = io::stdout().flush();

    for _ in 0..24 {
        tokio::time::sleep(Duration::from_millis(250)).await;
        if let Ok(res_resp) = client
            .get(format!("{base}/api/browser/results/{cmd_id}"))
            .send()
            .await
        {
            if res_resp.status().is_success() {
                if let Ok(res_json) = res_resp.json::<serde_json::Value>().await {
                    let ok = res_json.get("ok").and_then(|v| v.as_bool()).unwrap_or(false);
                    let msg = res_json
                        .get("message")
                        .and_then(|v| v.as_str())
                        .unwrap_or("done");
                    if ok {
                        println!("\r  {GREEN}✓{RESET} {TEXT_PRI}{msg}{RESET}                    ");
                        if let Some(els) = res_json.get("dom_elements").and_then(|v| v.as_array()) {
                            for el in els.iter().take(15) {
                                let id = el.get("id").and_then(|v| v.as_u64()).unwrap_or(0);
                                let tag = el.get("tag").and_then(|v| v.as_str()).unwrap_or("");
                                let label = el.get("label").and_then(|v| v.as_str()).unwrap_or("");
                                println!("    {ACCENT}[{id}]{RESET} {TEXT_SEC}{tag}{RESET} {TEXT_PRI}{label}{RESET}");
                            }
                        }
                    } else {
                        println!("\r  {RED}✗{RESET} {msg}                    ");
                    }
                    println!();
                    return Ok(());
                }
            }
        }
    }
    println!("\r  {AMBER}Queued{RESET} {TEXT_TER}(keep the Orbiter Chrome Side Panel open for instant execution){RESET}\n");
    Ok(())
}

pub async fn print_status_card(orch: &Orchestrator, repo_root: &PathBuf) {
    enable_console_ansi();
    let port = orch.config.lock().unwrap().port;
    let (ls_ok, ls_msg) = antigravity::check_ls().await;
    let subs = orch.pool.snapshots();
    let runs = orch.store.list_runs(50).unwrap_or_default();

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()
        .ok();
    let mut daemon_up = false;
    let mut browser_label = "disconnected".to_string();
    if let Some(c) = client {
        if let Ok(r) = c.get(format!("http://127.0.0.1:{port}/api/state")).send().await {
            if r.status().is_success() {
                daemon_up = true;
                if let Ok(v) = r.json::<serde_json::Value>().await {
                    if v.pointer("/browser/connected").and_then(|x| x.as_bool()) == Some(true) {
                        let url = v.pointer("/browser/url").and_then(|x| x.as_str()).unwrap_or("");
                        browser_label = format!("connected ({url})");
                    }
                }
            }
        }
    }

    println!();
    println!("  {BORDER}╭─────────────────────── {ACCENT}{BOLD}ORBITER STATUS{RESET}{BORDER} ───────────────────────╮{RESET}");
    println!(
        "  {BORDER}│{RESET} {TEXT_SEC}Antigravity LS{RESET}   {}",
        if ls_ok { format!("{GREEN}● {ls_msg}{RESET}") } else { format!("{AMBER}○ {ls_msg}{RESET}") }
    );
    println!(
        "  {BORDER}│{RESET} {TEXT_SEC}Tray Server{RESET}      {}",
        if daemon_up {
            format!("{GREEN}● running (127.0.0.1:{port}){RESET}")
        } else {
            format!("{AMBER}○ stopped (run: orb app --background){RESET}")
        }
    );
    println!("  {BORDER}│{RESET} {TEXT_SEC}Chrome Bridge{RESET}    {TEXT_PRI}{browser_label}{RESET}");
    println!(
        "  {BORDER}│{RESET} {TEXT_SEC}Subscriptions{RESET}    {TEXT_PRI}{} configured{RESET}  {TEXT_TER}· {} runs recorded{RESET}",
        subs.len(),
        runs.len()
    );
    println!(
        "  {BORDER}│{RESET} {TEXT_SEC}Workspace{RESET}        {TEXT_TER}{}{RESET}",
        repo_root.display()
    );
    println!("  {BORDER}╰──────────────────────────────────────────────────────────────╯{RESET}\n");
}

pub async fn run_interactive_cli(
    orch: Orchestrator,
    repo_root: PathBuf,
    initial_model: Option<String>,
    initial_sub: Option<String>,
    initial_role: String,
    banner_only: bool,
    initial_agent: bool,
) -> Result<()> {
    enable_console_ansi();
    let mut model = initial_model.unwrap_or_else(|| "pro".to_string());
    let mut sub_override = initial_sub;
    let mut role = initial_role;
    let mut use_worktree = false;
    let mut agent_mode = initial_agent;
    let mut verify_cmds: Vec<String> = Vec::new();
    let mut policy = ApprovalPolicy::AskCommands;
    let mut max_iters: u32 = 40;
    let agent_running = start_ctrl_c_guard(&orch);

    let (ls_ok, _) = antigravity::check_ls().await;
    let subs_count = orch.pool.snapshots().len();

    print!(
        "{}",
        render_banner_lines(
            ls_ok,
            subs_count,
            &model,
            &role,
            sub_override.as_deref(),
            &repo_root,
        )
    );
    let _ = io::stdout().flush();

    if banner_only {
        return Ok(());
    }

    let mut thread = new_thread(&repo_root, &model, &role, sub_override.clone());
    let _ = orch.store.upsert_chat(&thread);

    let stdin = io::stdin();
    let mut line = String::new();

    loop {
        let wt_tag = if use_worktree {
            format!(" {AMBER}[wt]{RESET}")
        } else {
            String::new()
        };
        let agent_tag = if agent_mode {
            format!(" {GREEN}[agent]{RESET}")
        } else {
            String::new()
        };
        print!(
            "  {ACCENT}orbiter{RESET}{TEXT_TER}({model}){RESET}{agent_tag}{wt_tag} {ACCENT}>{RESET} "
        );
        let _ = io::stdout().flush();

        line.clear();
        let bytes = stdin.read_line(&mut line)?;
        if bytes == 0 {
            println!("\n  {TEXT_TER}Session ended.{RESET}");
            break;
        }
        let input = line.trim();
        if input.is_empty() {
            continue;
        }

        if input.starts_with('/') {
            let mut parts = input.splitn(2, char::is_whitespace);
            let cmd = parts.next().unwrap_or("").to_lowercase();
            let arg = parts.next().unwrap_or("").trim();

            match cmd.as_str() {
                "/exit" | "/quit" | "/q" => {
                    println!("  {TEXT_TER}Goodbye.{RESET}");
                    break;
                }
                "/help" | "/?" => {
                    print_help();
                }
                "/clear" => {
                    print!("\x1b[2J\x1b[H");
                    let (ls_now, _) = antigravity::check_ls().await;
                    let cnt = orch.pool.snapshots().len();
                    print!(
                        "{}",
                        render_banner_lines(
                            ls_now,
                            cnt,
                            &model,
                            &role,
                            sub_override.as_deref(),
                            &repo_root,
                        )
                    );
                }
                "/model" => {
                    if arg.is_empty() {
                        println!("  {TEXT_SEC}Current model:{RESET} {TEXT_PRI}{model}{RESET}\n");
                    } else {
                        model = arg.to_string();
                        thread.model = model.clone();
                        println!("  {GREEN}✓{RESET} Model set to {TEXT_PRI}{model}{RESET}\n");
                    }
                }
                "/sub" => {
                    if arg.is_empty() || arg.eq_ignore_ascii_case("auto") {
                        sub_override = None;
                        thread.subscription = None;
                        println!("  {GREEN}✓{RESET} Routing set to {ACCENT}auto-failover{RESET}\n");
                    } else {
                        sub_override = Some(arg.to_string());
                        thread.subscription = sub_override.clone();
                        println!("  {GREEN}✓{RESET} Pinned subscription: {TEXT_PRI}{arg}{RESET}\n");
                    }
                }
                "/role" => {
                    if arg.is_empty() {
                        println!("  {TEXT_SEC}Current role:{RESET} {TEXT_PRI}{role}{RESET}\n");
                    } else {
                        role = arg.to_string();
                        thread.agent_role = role.clone();
                        println!("  {GREEN}✓{RESET} Role set to {TEXT_PRI}{role}{RESET}\n");
                    }
                }
                "/worktree" => {
                    use_worktree = !use_worktree;
                    println!(
                        "  {GREEN}✓{RESET} Isolated git worktree: {TEXT_PRI}{}{RESET}\n",
                        if use_worktree { "ON" } else { "OFF" }
                    );
                }
                "/agent" => {
                    agent_mode = match arg.to_lowercase().as_str() {
                        "on" | "true" | "1" => true,
                        "off" | "false" | "0" => false,
                        _ => !agent_mode,
                    };
                    println!(
                        "  {GREEN}✓{RESET} Coding-agent mode: {TEXT_PRI}{}{RESET} {TEXT_TER}(every message becomes an autonomous loop until done){RESET}\n",
                        if agent_mode { "ON" } else { "OFF" }
                    );
                }
                "/code" | "/loop" => {
                    if arg.is_empty() {
                        println!("  {TEXT_SEC}Usage:{RESET} {TEXT_PRI}/code <goal>{RESET}  {TEXT_TER}(optionally set /verify <cmd> first){RESET}\n");
                    } else {
                        let opts = AgentCliOpts {
                            goal: arg.to_string(),
                            model: Some(model.clone()),
                            subscription: sub_override.clone(),
                            role: role.clone(),
                            max_iterations: max_iters,
                            verify: verify_cmds.clone(),
                            policy,
                            worktree: use_worktree,
                        };
                        agent_running.store(true, Ordering::Relaxed);
                        let _ = run_agent_cli(&orch, &repo_root, opts).await;
                        agent_running.store(false, Ordering::Relaxed);
                    }
                }
                "/verify" | "/until" => {
                    if arg.is_empty() {
                        verify_cmds.clear();
                        println!("  {GREEN}✓{RESET} Verification cleared (the agent may finish after `done`)\n");
                    } else {
                        verify_cmds = vec![arg.to_string()];
                        println!("  {GREEN}✓{RESET} The agent cannot finish until {TEXT_PRI}{arg}{RESET} passes\n");
                    }
                }
                "/approve" => match ApprovalPolicy::parse(arg) {
                    Some(p) => {
                        policy = p;
                        println!("  {GREEN}✓{RESET} Approval policy: {TEXT_PRI}{}{RESET}\n", p.label());
                    }
                    None => println!(
                        "  {TEXT_SEC}Usage:{RESET} {TEXT_PRI}/approve auto|ask|ro{RESET}  {TEXT_TER}(current: {}){RESET}\n",
                        policy.label()
                    ),
                },
                "/iters" => match arg.parse::<u32>() {
                    Ok(n) if n > 0 => {
                        max_iters = n;
                        println!("  {GREEN}✓{RESET} Max agent iterations: {TEXT_PRI}{n}{RESET}\n");
                    }
                    _ => println!("  {TEXT_SEC}Usage:{RESET} {TEXT_PRI}/iters <n>{RESET}  {TEXT_TER}(current: {max_iters}){RESET}\n"),
                },
                "/status" => {
                    print_status_card(&orch, &repo_root).await;
                }
                "/browser" | "/go" => {
                    let port = orch.config.lock().unwrap().port;
                    if arg.is_empty() {
                        println!("  {TEXT_SEC}Usage:{RESET} {TEXT_PRI}/browser https://example.com{RESET}\n");
                    } else {
                        let _ = run_browser_cli_action(port, arg, None).await;
                    }
                }
                "/dom" => {
                    let port = orch.config.lock().unwrap().port;
                    let _ = run_browser_cli_action(port, "dom", None).await;
                }
                "/shot" => {
                    let port = orch.config.lock().unwrap().port;
                    let _ = run_browser_cli_action(port, "shot", None).await;
                }
                "/pool" => {
                    let list = orch.pool.snapshots();
                    println!("  {ACCENT}{BOLD}Subscription Pool ({}){RESET}", list.len());
                    for s in list {
                        let dot = if s.enabled && s.cooldown_remaining_secs == 0 {
                            format!("{GREEN}●{RESET}")
                        } else {
                            format!("{AMBER}○{RESET}")
                        };
                        let tok = s.total_tokens_in + s.total_tokens_out;
                        println!(
                            "  {dot} {TEXT_PRI}{:<20}{RESET} {TEXT_SEC}{:<16}{RESET} {TEXT_TER}{} · {} req · {} tok{RESET}",
                            s.name, s.provider, s.model, s.total_requests, tok
                        );
                    }
                    println!();
                }
                "/new" => {
                    thread = new_thread(&repo_root, &model, &role, sub_override.clone());
                    let _ = orch.store.upsert_chat(&thread);
                    println!("  {GREEN}✓{RESET} Started new conversation thread.\n");
                }
                "/compact" => {
                    if thread.messages.len() <= 2 {
                        println!("  {TEXT_SEC}Conversation is already compact.{RESET}\n");
                    } else {
                        let summary = format!(
                            "[Compacted {} prior messages to save context]",
                            thread.messages.len()
                        );
                        thread.messages = vec![ChatMessage {
                            id: Uuid::new_v4().to_string(),
                            role: "system".to_string(),
                            content: summary,
                            subscription: None,
                            model: None,
                            tokens_in: 0,
                            tokens_out: 0,
                            latency_ms: 0,
                            status: "done".to_string(),
                            run_id: None,
                            branch: None,
                            gate_status: None,
                            thinking: vec![],
                            tool_calls: vec![],
                            created_at: Utc::now().to_rfc3339(),
                        }];
                        thread.context_pct = 5;
                        let _ = orch.store.upsert_chat(&thread);
                        println!("  {GREEN}✓{RESET} Context compacted.\n");
                    }
                }
                _ => {
                    println!("  {AMBER}Unknown command:{RESET} {input} (type {TEXT_PRI}/help{RESET})\n");
                }
            }
            continue;
        }

        if agent_mode {
            let opts = AgentCliOpts {
                goal: input.to_string(),
                model: Some(model.clone()),
                subscription: sub_override.clone(),
                role: role.clone(),
                max_iterations: max_iters,
                verify: verify_cmds.clone(),
                policy,
                worktree: use_worktree,
            };
            agent_running.store(true, Ordering::Relaxed);
            let _ = run_agent_cli(&orch, &repo_root, opts).await;
            agent_running.store(false, Ordering::Relaxed);
            continue;
        }

        // Build conversational context from recent turns
        let mut prompt = String::new();
        let history = if thread.messages.len() > 6 {
            &thread.messages[thread.messages.len() - 6..]
        } else {
            &thread.messages[..]
        };
        if !history.is_empty() {
            prompt.push_str("Previous conversation context:\n");
            for m in history {
                let preview: String = m.content.chars().take(600).collect();
                prompt.push_str(&format!("[{}]: {}\n", m.role, preview));
            }
            prompt.push_str("\nCurrent user request:\n");
        }
        prompt.push_str(input);

        if thread.messages.is_empty() {
            thread.title = input.chars().take(48).collect();
        }
        thread.messages.push(ChatMessage {
            id: Uuid::new_v4().to_string(),
            role: "user".to_string(),
            content: input.to_string(),
            subscription: sub_override.clone(),
            model: Some(model.clone()),
            tokens_in: 0,
            tokens_out: 0,
            latency_ms: 0,
            status: "done".to_string(),
            run_id: None,
            branch: None,
            gate_status: None,
            thinking: vec![],
            tool_calls: vec![],
            created_at: Utc::now().to_rfc3339(),
        });

        let spec = TaskSpec {
            title: thread.title.clone(),
            prompt,
            role: role.clone(),
            subscription: sub_override.clone(),
            model: Some(model.clone()),
            repo_path: Some(repo_root.to_string_lossy().to_string()),
            use_worktree,
            recipe: None,
            gates: vec![],
            max_gate_retries: None,
        };

        // Animated Braille spinner while waiting for the agent
        let spinning = Arc::new(AtomicBool::new(true));
        let spin_flag = spinning.clone();
        let spin_label = format!(
            "{} · {}",
            sub_override.as_deref().unwrap_or("auto"),
            model
        );
        let spinner_task = tokio::spawn(async move {
        let frames = ["|", "/", "-", "\\"];
            let mut idx = 0usize;
            while spin_flag.load(Ordering::Relaxed) {
                print!(
                    "\r  {ACCENT}{}{RESET} {TEXT_SEC}Thinking ({spin_label})…{RESET}   ",
                    frames[idx % frames.len()]
                );
                let _ = io::stdout().flush();
                idx += 1;
                tokio::time::sleep(Duration::from_millis(85)).await;
            }
            print!("\r                                                                \r");
            let _ = io::stdout().flush();
        });

        let res = orch.run_task_sync(spec).await;
        spinning.store(false, Ordering::Relaxed);
        let _ = spinner_task.await;

        match res {
            Ok(rec) => {
                if !rec.thinking.is_empty() {
                    println!(
                        "  {TEXT_TER}◇ thought ({} step(s)){RESET}",
                        rec.thinking.len()
                    );
                }
                for tc in &rec.tool_calls {
                    println!(
                        "  {ACCENT}⚡ {}{RESET} {TEXT_TER}{}{RESET}",
                        tc.name, tc.summary
                    );
                }
                let reply = if !rec.output.is_empty() {
                    rec.output.clone()
                } else if let Some(err) = &rec.error {
                    format!("{RED}Error:{RESET} {err}")
                } else {
                    "(empty response)".to_string()
                };

                println!();
                for out_line in reply.lines() {
                    println!("  {TEXT_PRI}{out_line}{RESET}");
                }
                let total_tok = rec.tokens_in + rec.tokens_out;
                let secs = rec.latency_ms as f64 / 1000.0;
                println!(
                    "\n  {DIM}{TEXT_TER}{} · {} · {} tok · {:.1}s{RESET}\n",
                    rec.subscription.as_deref().unwrap_or("auto"),
                    rec.model.as_deref().unwrap_or(&model),
                    total_tok,
                    secs
                );

                thread.messages.push(ChatMessage {
                    id: Uuid::new_v4().to_string(),
                    role: "assistant".to_string(),
                    content: rec.output,
                    subscription: rec.subscription,
                    model: rec.model,
                    tokens_in: rec.tokens_in,
                    tokens_out: rec.tokens_out,
                    latency_ms: rec.latency_ms,
                    status: rec.status,
                    run_id: Some(rec.id),
                    branch: rec.branch,
                    gate_status: Some(rec.gate_status),
                    thinking: rec.thinking,
                    tool_calls: rec.tool_calls,
                    created_at: Utc::now().to_rfc3339(),
                });
                thread.total_tokens_in += rec.tokens_in;
                thread.total_tokens_out += rec.tokens_out;
                thread.updated_at = Utc::now().to_rfc3339();
                let _ = orch.store.upsert_chat(&thread);
            }
            Err(e) => {
                println!("  {RED}Error:{RESET} {e}\n");
            }
        }
    }

    Ok(())
}

fn new_thread(
    repo_root: &PathBuf,
    model: &str,
    role: &str,
    subscription: Option<String>,
) -> ChatThread {
    let now = Utc::now().to_rfc3339();
    ChatThread {
        id: Uuid::new_v4().to_string(),
        title: "CLI Session".to_string(),
        repo_path: repo_root.to_string_lossy().to_string(),
        subscription,
        model: model.to_string(),
        agent_role: role.to_string(),
        messages: vec![],
        total_tokens_in: 0,
        total_tokens_out: 0,
        context_pct: 0,
        created_at: now.clone(),
        updated_at: now,
    }
}

// ───────────────────────── Coding agent (autonomous loop) ─────────────────────────

static PRINT_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

struct Spinner {
    handle: tokio::task::JoinHandle<()>,
}

impl Spinner {
    fn start(label: String) -> Self {
        let handle = tokio::spawn(async move {
        let frames = ["|", "/", "-", "\\"];
            let mut i = 0usize;
            loop {
                {
                    let _g = PRINT_LOCK.lock().unwrap();
                    print!(
                        "\r  {ACCENT}{}{RESET} {TEXT_SEC}{label}{RESET}   ",
                        frames[i % frames.len()]
                    );
                    let _ = io::stdout().flush();
                }
                i += 1;
                tokio::time::sleep(Duration::from_millis(85)).await;
            }
        });
        Self { handle }
    }

    fn stop(self) {
        self.handle.abort();
        let _g = PRINT_LOCK.lock().unwrap();
        print!("\r{}\r", " ".repeat(86));
        let _ = io::stdout().flush();
    }
}

impl Drop for Spinner {
    fn drop(&mut self) {
        self.handle.abort();
    }
}

fn stop_spinner(sp: &mut Option<Spinner>) {
    if let Some(s) = sp.take() {
        s.stop();
    }
}

#[derive(Clone)]
pub struct AgentCliOpts {
    pub goal: String,
    pub model: Option<String>,
    pub subscription: Option<String>,
    pub role: String,
    pub max_iterations: u32,
    pub verify: Vec<String>,
    pub policy: ApprovalPolicy,
    pub worktree: bool,
}

/// Install a Ctrl+C handler: while an agent runs, the first press aborts it gracefully,
/// a second press (or any press while idle) exits the process.
pub fn start_ctrl_c_guard(orch: &Orchestrator) -> Arc<AtomicBool> {
    let running = Arc::new(AtomicBool::new(false));
    let flag = running.clone();
    let orch = orch.clone();
    tokio::spawn(async move {
        let mut last_abort: Option<std::time::Instant> = None;
        loop {
            if tokio::signal::ctrl_c().await.is_err() {
                break;
            }
            let recently = last_abort
                .map(|t| t.elapsed() < Duration::from_secs(6))
                .unwrap_or(false);
            if flag.load(Ordering::Relaxed) && !recently {
                last_abort = Some(std::time::Instant::now());
                let n = orch.abort_all();
                println!(
                    "\n  {AMBER}⏹ Aborting agent…{RESET} {TEXT_TER}({n} run(s) signalled — press Ctrl+C again to force quit){RESET}"
                );
            } else {
                println!();
                std::process::exit(130);
            }
        }
    });
    running
}

fn print_agent_event(ev: &AgentEvent, spinner: &mut Option<Spinner>) {
    match ev {
        AgentEvent::Started { run_id, working_dir } => {
            println!(
                "  {TEXT_TER}run {} · {working_dir}{RESET}",
                run_id.chars().take(8).collect::<String>()
            );
        }
        AgentEvent::Iteration { n, max } => {
            stop_spinner(spinner);
            println!("  {TEXT_TER}── iteration {n}/{max} ──────────────────────────────{RESET}");
        }
        AgentEvent::ModelCallStart { subscription, model } => {
            stop_spinner(spinner);
            *spinner = Some(Spinner::start(format!("Thinking ({subscription} · {model})…")));
        }
        AgentEvent::ModelCallEnd { subscription, model, tokens_in, tokens_out } => {
            stop_spinner(spinner);
            println!(
                "  {DIM}{TEXT_TER}↳ {subscription} · {model} · {} tok{RESET}",
                tokens_in + tokens_out
            );
        }
        AgentEvent::Thought(t) => {
            for line in t.lines().filter(|l| !l.trim().is_empty()).take(8) {
                println!("  {TEXT_TER}│{RESET} {TEXT_SEC}{line}{RESET}");
            }
        }
        AgentEvent::ToolCall { summary, .. } => {
            stop_spinner(spinner);
            println!("  {ACCENT}⚡{RESET} {TEXT_PRI}{summary}{RESET}");
        }
        AgentEvent::ToolResult { ok, summary, .. } => {
            if *ok {
                println!("    {GREEN}✓{RESET} {TEXT_SEC}{summary}{RESET}");
            } else {
                println!("    {RED}✗{RESET} {TEXT_SEC}{summary}{RESET}");
            }
        }
        AgentEvent::Nudge(m) => {
            stop_spinner(spinner);
            println!("  {AMBER}↻{RESET} {TEXT_SEC}{m}{RESET}");
        }
        AgentEvent::VerifyStart { name, command } => {
            stop_spinner(spinner);
            println!("  {ACCENT}◎{RESET} {TEXT_SEC}verifying {TEXT_PRI}{name}{RESET} {TEXT_TER}`{command}`{RESET}");
        }
        AgentEvent::VerifyResult { name, passed, detail } => {
            if *passed {
                println!("    {GREEN}✓ {name} passed{RESET} {TEXT_TER}{detail}{RESET}");
            } else {
                println!("    {RED}✗ {name} failed{RESET} {TEXT_TER}{detail} — the agent must fix it{RESET}");
            }
        }
        AgentEvent::Done(_) | AgentEvent::Stopped { .. } => {
            stop_spinner(spinner);
        }
    }
}

/// Run the autonomous coding-agent loop with a live, Hermes-style terminal UI.
pub async fn run_agent_cli(
    orch: &Orchestrator,
    repo_root: &PathBuf,
    opts: AgentCliOpts,
) -> Result<RunRecord> {
    enable_console_ansi();
    let mut cfg = AgentConfig::new(opts.goal.clone(), repo_root.clone());
    cfg.model = opts.model.clone();
    cfg.subscription = opts.subscription.clone();
    cfg.role = opts.role.clone();
    cfg.max_iterations = opts.max_iterations.max(1);
    cfg.use_worktree = opts.worktree;
    cfg.policy = opts.policy;
    cfg.verify = opts
        .verify
        .iter()
        .enumerate()
        .map(|(i, c)| GateConfig {
            name: if opts.verify.len() == 1 {
                "verify".to_string()
            } else {
                format!("verify-{}", i + 1)
            },
            command: c.clone(),
            timeout_secs: 900,
        })
        .collect();

    println!();
    println!(
        "  {ACCENT}{BOLD}◆ ORBITER AGENT{RESET}  {TEXT_PRI}{}{RESET}",
        tools_clip(&opts.goal, 100)
    );
    println!(
        "  {TEXT_TER}workspace {} · approval {} · max {} iterations{}{RESET}",
        repo_root.display(),
        opts.policy.label(),
        cfg.max_iterations,
        if opts.verify.is_empty() {
            String::new()
        } else {
            format!(" · must pass: {}", opts.verify.join(" && "))
        }
    );
    println!("  {TEXT_TER}Ctrl+C aborts the loop · the agent finishes only when it calls done{RESET}\n");

    let mut spinner: Option<Spinner> = None;
    let mut on_event = move |ev: AgentEvent| print_agent_event(&ev, &mut spinner);

    let always = Arc::new(AtomicBool::new(false));
    let ask_fn = {
        let always = always.clone();
        move |desc: &str| -> bool {
            if always.load(Ordering::Relaxed) {
                return true;
            }
            print!("  {AMBER}?{RESET} Allow {TEXT_PRI}{desc}{RESET} {TEXT_TER}[y/N/a=always]{RESET} ");
            let _ = io::stdout().flush();
            let mut s = String::new();
            let _ = io::stdin().read_line(&mut s);
            match s.trim().to_lowercase().as_str() {
                "y" | "yes" => true,
                "a" | "always" => {
                    always.store(true, Ordering::Relaxed);
                    true
                }
                _ => false,
            }
        }
    };
    let approver: Option<&Approver> = if opts.policy == ApprovalPolicy::AskCommands {
        Some(&ask_fn)
    } else {
        None
    };

    let rec = orch.run_agent(cfg, &mut on_event, approver).await?;

    let secs = rec.latency_ms as f64 / 1000.0;
    let tok = rec.tokens_in + rec.tokens_out;
    println!();
    match rec.status.as_str() {
        "done" => println!(
            "  {GREEN}{BOLD}✔ DONE{RESET}  {TEXT_TER}{} tool call(s) · {tok} tok · {secs:.1}s{RESET}",
            rec.tool_calls.len()
        ),
        "aborted" => println!("  {AMBER}{BOLD}⏹ ABORTED{RESET}  {TEXT_TER}{secs:.1}s{RESET}"),
        _ => println!(
            "  {RED}{BOLD}✘ STOPPED{RESET}  {TEXT_TER}{} tool call(s) · {tok} tok · {secs:.1}s{RESET}",
            rec.tool_calls.len()
        ),
    }
    for line in rec.output.lines() {
        println!("  {TEXT_PRI}{line}{RESET}");
    }
    if let Some(branch) = &rec.branch {
        println!("  {TEXT_TER}branch {branch} · inspect with: orb worktree list{RESET}");
    }
    println!();
    Ok(rec)
}

fn tools_clip(s: &str, max: usize) -> String {
    crate::agent::tools::clip(&s.replace('\n', " "), max)
}
