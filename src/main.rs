mod agent;
mod browser_bridge;
mod cli_tui;
mod config;
mod desktop;
mod mcp;
mod native_host;
mod orchestrator;
mod pool;
mod server;
mod store;

use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use config::{
    config_path, db_path, detect_orbiter_exe, ensure_profile_dir, load_config, resolve_repo_root,
    save_config, ProviderKind, SubscriptionProfile,
};
use orchestrator::{worktree, Orchestrator, SwarmFile, TaskSpec};
use pool::keyring;
use std::collections::HashMap;
use std::path::PathBuf;
use store::Store;

#[derive(Parser)]
#[command(
    name = "orbiter-harness",
    version,
    about = "100% Rust multi-subscription agent orchestrator & harness optimized for Google Antigravity"
)]
struct Cli {
    /// Target repository path (defaults to current working directory)
    #[arg(long, global = true)]
    repo: Option<String>,

    /// Output JSON where supported
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Launch the 100% native Rust desktop app (Windows WebView2, zero Electron)
    App {
        #[arg(long)]
        port: Option<u16>,
        /// Start minimized in the Windows System Tray (background mode)
        #[arg(long, alias = "tray")]
        background: bool,
    },
    /// Start the local web dashboard & SSE server without a native window
    Web {
        #[arg(long)]
        port: Option<u16>,
        #[arg(long)]
        open: bool,
    },
    /// Launch the interactive Hermes-style CLI chat with dot-matrix ORBITER banner
    #[command(alias = "cli", alias = "tui")]
    Chat {
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        subscription: Option<String>,
        #[arg(long, default_value = "coder")]
        role: String,
        /// Print the dot-matrix banner & status card and exit
        #[arg(long)]
        banner: bool,
        /// Start with the autonomous coding agent enabled for every message
        #[arg(long)]
        agent: bool,
    },
    /// Autonomous coding agent: loops (read/edit files, run commands) until the goal is done AND verified
    #[command(alias = "agent")]
    Code {
        /// The goal in plain words (no quotes needed)
        #[arg(required = true, num_args = 1..)]
        goal: Vec<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        subscription: Option<String>,
        #[arg(long, default_value = "coder")]
        role: String,
        /// Maximum loop iterations (model turns)
        #[arg(long, default_value_t = 40)]
        max_iters: u32,
        /// Command that must pass before the agent may finish (repeatable)
        #[arg(long)]
        verify: Vec<String>,
        /// Approval policy: auto | ask | ro (default: ask before running commands)
        #[arg(long)]
        approve: Option<String>,
        /// Shortcut for --approve auto
        #[arg(long, short = 'y')]
        yes: bool,
        /// Work inside an isolated git worktree branch
        #[arg(long)]
        worktree: bool,
    },
    /// Persistent loop: keep iterating until a command succeeds, e.g. `orb loop fix the tests --until "cargo test"`
    Loop {
        #[arg(required = true, num_args = 1..)]
        goal: Vec<String>,
        /// Command that must succeed for the loop to end (repeatable)
        #[arg(long, required = true)]
        until: Vec<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        subscription: Option<String>,
        #[arg(long, default_value_t = 100)]
        max_iters: u32,
        /// Ask before running commands (loops run unattended by default)
        #[arg(long)]
        ask: bool,
        #[arg(long)]
        worktree: bool,
    },
    /// Quick single-turn question from the terminal (alias for `run` with clean output)
    Ask {
        /// Prompt words (no quotes required)
        #[arg(required = true, num_args = 1..)]
        prompt: Vec<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        subscription: Option<String>,
    },
    /// Control your active Chrome tab directly from CLI via the Orbiter extension
    Browser {
        /// Action or URL: navigate, dom, shot, read, scroll, click, or a URL directly
        action: String,
        /// Optional argument (URL, element id, selector, or scroll px)
        arg: Option<String>,
    },
    /// Show live status card (Antigravity LS, Tray server, Chrome extension, subscriptions)
    Status,
    /// Run a single task through the multi-subscription router (with automatic 429 failover)
    Run {
        prompt: String,
        #[arg(long)]
        title: Option<String>,
        #[arg(long, default_value = "coder")]
        role: String,
        #[arg(long)]
        subscription: Option<String>,
        #[arg(long)]
        model: Option<String>,
        #[arg(long)]
        worktree: bool,
        #[arg(long)]
        recipe: Option<String>,
    },
    /// Execute a TOML swarm file in parallel across subscriptions & isolated git worktrees
    Swarm {
        file: PathBuf,
        #[arg(long)]
        worktrees: bool,
    },
    /// Manage multiple subscriptions, profiles, API keys, and pool health
    Pool {
        #[command(subcommand)]
        action: PoolCommands,
    },
    /// Inspect, diff, merge, or clean isolated git worktrees
    Worktree {
        #[command(subcommand)]
        action: WorktreeCommands,
    },
    /// Check environment readiness (git, gh, agy, Antigravity LS, Orbiter CUA, subscriptions)
    Doctor,
    /// Start Stdio MCP server (JSON-RPC 2.0) for Antigravity, Codex CLI, and OpenCode
    Mcp,
    /// Run Chrome Native Messaging Host bridge (invoked by Chrome/Edge extension)
    NativeHost {
        #[arg(long)]
        port: Option<u16>,
    },
    /// Register Chrome/Edge Native Messaging Host manifest for a loaded extension ID
    InstallNativeHost {
        extension_id: String,
    },
}

#[derive(Subcommand)]
enum PoolCommands {
    /// List configured subscriptions and live status
    List,
    /// Add or update a subscription profile
    Add {
        name: String,
        #[arg(long)]
        provider: String,
        #[arg(long, default_value = "flash")]
        model: String,
        #[arg(long)]
        label: Option<String>,
        #[arg(long, default_value = "any")]
        roles: String,
        #[arg(long, default_value_t = 10)]
        priority: u32,
        #[arg(long)]
        base_url: Option<String>,
        #[arg(long)]
        command: Option<String>,
        #[arg(long)]
        api_key: Option<String>,
    },
    /// Store an API key securely in the OS Credential Manager (never written to config.toml)
    SetKey { name: String, key: String },
    /// Remove a subscription profile and its keyring secret
    Remove { name: String },
    /// Run parallel health & latency checks on all subscriptions
    Test,
}

#[derive(Subcommand)]
enum WorktreeCommands {
    List,
    Diff { path: PathBuf },
    Merge { branch: String },
    Remove { path: PathBuf, #[arg(long)] branch: Option<String> },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let repo_root = resolve_repo_root(cli.repo.as_deref());
    let cfg = load_config()?;
    let store = Store::open(&db_path())?;
    let orch = Orchestrator::new(cfg.clone(), store);

    match cli.command.unwrap_or(Commands::App {
        port: None,
        background: false,
    }) {
        Commands::App { port, background } => {
            let bind_port = port.unwrap_or(cfg.port);
            let rt = tokio::runtime::Runtime::new()?;
            desktop::launch_native_window_with_bridge(background, |bridge| {
                let (addr, _server_handle) =
                    rt.block_on(server::start_server(orch, repo_root, bind_port, bridge))?;
                let url = format!("http://{addr}");
                println!("Orbiter Harness native app running at {url} (tray enabled)");
                Ok(url)
            })?;
            Ok(())
        }
        cmd => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(run_async_command(cmd, orch, repo_root, cli.json))
        }
    }
}

async fn run_async_command(
    cmd: Commands,
    orch: Orchestrator,
    repo_root: PathBuf,
    json_out: bool,
) -> Result<()> {
    match cmd {
        Commands::Web { port, open } => {
            let bind_port = port.unwrap_or_else(|| orch.config.lock().unwrap().port);
            let (addr, handle) = server::start_server(orch, repo_root, bind_port, None).await?;
            let url = format!("http://{addr}");
            println!("Orbiter Harness web UI listening on {url}");
            println!("Press Ctrl+C to stop.");
            if open {
                let _ = open::that(&url);
            }
            tokio::signal::ctrl_c().await?;
            handle.abort();
            Ok(())
        }
        Commands::Chat {
            model,
            subscription,
            role,
            banner,
            agent,
        } => {
            cli_tui::run_interactive_cli(orch, repo_root, model, subscription, role, banner, agent)
                .await
        }
        Commands::Code {
            goal,
            model,
            subscription,
            role,
            max_iters,
            verify,
            approve,
            yes,
            worktree,
        } => {
            let policy = if yes {
                agent::tools::ApprovalPolicy::Auto
            } else if let Some(a) = approve {
                agent::tools::ApprovalPolicy::parse(&a)
                    .with_context(|| format!("unknown approval policy '{a}' (use auto | ask | ro)"))?
            } else {
                agent::tools::ApprovalPolicy::AskCommands
            };
            let running = cli_tui::start_ctrl_c_guard(&orch);
            running.store(true, std::sync::atomic::Ordering::Relaxed);
            let rec = cli_tui::run_agent_cli(
                &orch,
                &repo_root,
                cli_tui::AgentCliOpts {
                    goal: goal.join(" "),
                    model,
                    subscription,
                    role,
                    max_iterations: max_iters,
                    verify,
                    policy,
                    worktree,
                },
            )
            .await?;
            if rec.status != "done" {
                std::process::exit(1);
            }
            Ok(())
        }
        Commands::Loop {
            goal,
            until,
            model,
            subscription,
            max_iters,
            ask,
            worktree,
        } => {
            let running = cli_tui::start_ctrl_c_guard(&orch);
            running.store(true, std::sync::atomic::Ordering::Relaxed);
            let rec = cli_tui::run_agent_cli(
                &orch,
                &repo_root,
                cli_tui::AgentCliOpts {
                    goal: goal.join(" "),
                    model,
                    subscription,
                    role: "coder".to_string(),
                    max_iterations: max_iters,
                    verify: until,
                    policy: if ask {
                        agent::tools::ApprovalPolicy::AskCommands
                    } else {
                        agent::tools::ApprovalPolicy::Auto
                    },
                    worktree,
                },
            )
            .await?;
            if rec.status != "done" {
                std::process::exit(1);
            }
            Ok(())
        }
        Commands::Ask {
            prompt,
            model,
            subscription,
        } => {
            let joined = prompt.join(" ");
            let spec = TaskSpec {
                title: joined.chars().take(48).collect(),
                prompt: joined,
                role: "coder".to_string(),
                subscription,
                model,
                repo_path: Some(repo_root.to_string_lossy().to_string()),
                use_worktree: false,
                recipe: None,
                gates: vec![],
                max_gate_retries: None,
            };
            let rec = orch.run_task_sync(spec).await?;
            if json_out {
                println!("{}", serde_json::to_string_pretty(&rec)?);
            } else if !rec.output.is_empty() {
                println!("\n{}\n", rec.output);
                println!(
                    "\x1b[2m{} · {} · {} tok · {:.1}s\x1b[0m",
                    rec.subscription.as_deref().unwrap_or("auto"),
                    rec.model.as_deref().unwrap_or("default"),
                    rec.tokens_in + rec.tokens_out,
                    rec.latency_ms as f64 / 1000.0
                );
            } else if let Some(err) = rec.error {
                eprintln!("Error: {err}");
            }
            Ok(())
        }
        Commands::Browser { action, arg } => {
            let port = orch.config.lock().unwrap().port;
            cli_tui::run_browser_cli_action(port, &action, arg.as_deref()).await
        }
        Commands::Status => {
            cli_tui::print_status_card(&orch, &repo_root).await;
            Ok(())
        }
        Commands::Run {
            prompt,
            title,
            role,
            subscription,
            model,
            worktree,
            recipe,
        } => {
            let spec = TaskSpec {
                title: title.unwrap_or_else(|| prompt.chars().take(48).collect()),
                prompt,
                role,
                subscription,
                model,
                repo_path: Some(repo_root.to_string_lossy().to_string()),
                use_worktree: worktree,
                recipe,
                gates: vec![],
                max_gate_retries: None,
            };
            let rec = orch.run_task_sync(spec).await?;
            if json_out {
                println!("{}", serde_json::to_string_pretty(&rec)?);
            } else {
                println!(
                    "[{}] {} | sub={} | model={} | gate={} | {}ms | {} tok",
                    rec.status.to_uppercase(),
                    rec.title,
                    rec.subscription.as_deref().unwrap_or("-"),
                    rec.model.as_deref().unwrap_or("-"),
                    rec.gate_status,
                    rec.latency_ms,
                    rec.tokens_in + rec.tokens_out
                );
                if let Some(b) = &rec.branch {
                    println!("Branch: {b}");
                }
                if !rec.output.is_empty() {
                    println!("\n{}", rec.output);
                }
                if let Some(err) = &rec.error {
                    eprintln!("\nERROR: {err}");
                }
            }
            Ok(())
        }
        Commands::Swarm { file, worktrees } => {
            let raw = std::fs::read_to_string(&file)
                .with_context(|| format!("failed to read swarm file {}", file.display()))?;
            let swarm: SwarmFile = toml::from_str(&raw)?;
            let mut handles = Vec::new();
            for mut task in swarm.tasks {
                if task.repo_path.is_none() {
                    task.repo_path = swarm
                        .repo_path
                        .clone()
                        .or_else(|| Some(repo_root.to_string_lossy().to_string()));
                }
                if !task.use_worktree {
                    task.use_worktree = worktrees || swarm.use_worktrees;
                }
                if task.recipe.is_none() {
                    task.recipe = swarm.recipe.clone();
                }
                let o = orch.clone();
                handles.push(tokio::spawn(async move { o.run_task_sync(task).await }));
            }

            let mut results = Vec::new();
            for h in handles {
                if let Ok(Ok(rec)) = h.await {
                    results.push(rec);
                }
            }

            if json_out {
                println!("{}", serde_json::to_string_pretty(&results)?);
            } else {
                println!("Swarm completed ({} tasks):", results.len());
                for r in &results {
                    println!(
                        "  [{:<7}] {:<28} sub={:<16} gate={:<6} {}ms",
                        r.status,
                        r.title,
                        r.subscription.as_deref().unwrap_or("-"),
                        r.gate_status,
                        r.latency_ms
                    );
                }
            }
            Ok(())
        }
        Commands::Pool { action } => match action {
            PoolCommands::List => {
                let snaps = orch.pool.snapshots();
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&snaps)?);
                } else {
                    println!(
                        "{:<18} {:<15} {:<18} {:<10} {:<10} {}",
                        "NAME", "PROVIDER", "MODEL", "STATUS", "PRIORITY", "ROLES"
                    );
                    for s in snaps {
                        println!(
                            "{:<18} {:<15} {:<18} {:<10} {:<10} {}",
                            s.name,
                            s.provider,
                            s.model,
                            s.status,
                            s.priority,
                            s.roles.join(",")
                        );
                    }
                }
                Ok(())
            }
            PoolCommands::Add {
                name,
                provider,
                model,
                label,
                roles,
                priority,
                base_url,
                command,
                api_key,
            } => {
                let kind = ProviderKind::parse(&provider)?;
                if let Some(k) = api_key {
                    keyring::set_secret(&name, &k)?;
                }
                let profile_dir = if kind == ProviderKind::AgyProfile {
                    Some(ensure_profile_dir(&name)?.to_string_lossy().to_string())
                } else {
                    None
                };
                let profile = SubscriptionProfile {
                    name: name.clone(),
                    provider: kind,
                    enabled: true,
                    label: label.unwrap_or_else(|| name.clone()),
                    model,
                    roles: roles
                        .split(',')
                        .map(|s| s.trim().to_string())
                        .filter(|s| !s.is_empty())
                        .collect(),
                    priority,
                    max_concurrency: 3,
                    cooldown_secs: 90,
                    base_url,
                    api_key_env: None,
                    profile_dir,
                    command,
                    args: vec![],
                    extra_env: HashMap::new(),
                    cost_per_m_in: 0.0,
                    cost_per_m_out: 0.0,
                };
                let mut cfg = load_config()?;
                cfg.subscriptions.retain(|s| s.name != name);
                cfg.subscriptions.push(profile);
                save_config(&cfg)?;
                println!("Saved subscription profile '{name}' in {}", config_path().display());
                Ok(())
            }
            PoolCommands::SetKey { name, key } => {
                keyring::set_secret(&name, &key)?;
                println!("Stored API key for '{name}' in OS Credential Manager.");
                Ok(())
            }
            PoolCommands::Remove { name } => {
                let _ = keyring::delete_secret(&name);
                let mut cfg = load_config()?;
                cfg.subscriptions.retain(|s| s.name != name);
                save_config(&cfg)?;
                println!("Removed subscription profile '{name}'.");
                Ok(())
            }
            PoolCommands::Test => {
                let results = orch.pool.health_check_all(&repo_root).await;
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&results)?);
                } else {
                    for r in results {
                        let mark = if r.healthy { "OK  " } else { "FAIL" };
                        println!(
                            "[{mark}] {:<18} ({:<14}) {:>4}ms  {}",
                            r.profile, r.provider, r.latency_ms, r.detail
                        );
                    }
                }
                Ok(())
            }
        },
        Commands::Worktree { action } => match action {
            WorktreeCommands::List => {
                let list = worktree::list_worktrees(&repo_root).await?;
                if json_out {
                    println!("{}", serde_json::to_string_pretty(&list)?);
                } else if list.is_empty() {
                    println!("No git worktrees found in {}", repo_root.display());
                } else {
                    for w in list {
                        println!(
                            "{:<32} {}  {}  {}",
                            w.branch,
                            w.head,
                            w.path,
                            if w.diff_stat.is_empty() { "clean" } else { "dirty" }
                        );
                    }
                }
                Ok(())
            }
            WorktreeCommands::Diff { path } => {
                let diff = worktree::worktree_diff(&path).await?;
                println!("{diff}");
                Ok(())
            }
            WorktreeCommands::Merge { branch } => {
                let out = worktree::merge_branch(&repo_root, &branch).await?;
                println!("{out}");
                Ok(())
            }
            WorktreeCommands::Remove { path, branch } => {
                worktree::remove_worktree(&repo_root, &path, branch.as_deref()).await?;
                println!("Removed worktree {}", path.display());
                Ok(())
            }
        },
        Commands::Doctor => {
            let git_ok = worktree::is_git_repo(&repo_root).await;
            let ls_ok = std::env::var("ANTIGRAVITY_LS_ADDRESS").is_ok();
            let orbiter_exe = detect_orbiter_exe();
            let health = orch.pool.health_check_all(&repo_root).await;
            if json_out {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "version": env!("CARGO_PKG_VERSION"),
                        "config": config_path(),
                        "db": db_path(),
                        "repo": repo_root,
                        "git_repo": git_ok,
                        "antigravity_ls_env": ls_ok,
                        "orbiter_cua": orbiter_exe,
                        "subscriptions": health,
                    }))?
                );
            } else {
                println!("ORBITER HARNESS v{} — Doctor", env!("CARGO_PKG_VERSION"));
                println!("  Config:          {}", config_path().display());
                println!("  State DB:        {}", db_path().display());
                println!("  Workspace:       {} (git: {})", repo_root.display(), if git_ok { "yes" } else { "no" });
                println!("  Antigravity LS:  {}", if ls_ok { "env present" } else { "not in shell env" });
                println!(
                    "  Orbiter CUA:     {}",
                    orbiter_exe
                        .map(|p| p.display().to_string())
                        .unwrap_or_else(|| "not detected (optional)".into())
                );
                println!("  Subscriptions ({}):", health.len());
                for r in health {
                    let mark = if r.healthy { "OK  " } else { "WARN" };
                    println!("    [{mark}] {:<18} ({}) — {}", r.profile, r.provider, r.detail);
                }
            }
            Ok(())
        }
        Commands::Mcp => mcp::run_stdio_server(orch).await,
        Commands::NativeHost { port } => {
            let p = port.unwrap_or_else(|| orch.config.lock().unwrap().port);
            native_host::run_native_host(p).await
        }
        Commands::InstallNativeHost { extension_id } => {
            let manifest = native_host::install_native_host(&extension_id)?;
            println!(
                "Registered Chrome/Edge Native Messaging host '{}' at {}",
                native_host::NATIVE_HOST_NAME,
                manifest.display()
            );
            Ok(())
        }
        Commands::App { .. } => unreachable!(),
    }
}
