<p align="center">
  <img src="assets/orbiter-harness-banner-en.jpg" alt="Orbiter Harness — 100% Rust Multi-Subscription Agent Orchestrator for Antigravity" width="760">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-native%203.5%20MB-F97316?logo=rust&logoColor=white" alt="Rust 3.5 MB">
  <img src="https://img.shields.io/badge/Desktop-WebView2%20(Zero%20Electron)-111827" alt="WebView2 Native">
  <img src="https://img.shields.io/badge/MCP-Stdio%20JSON--RPC%202.0-111827" alt="MCP Stdio">
</p>

<p align="center">
  <b>100% Rust multi-subscription agent orchestrator &amp; harness — built and optimized for Google Antigravity, also compatible with Codex CLI, Claude Code &amp; OpenCode.</b>
</p>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a>
</p>

Inspired by [**Orbiter**](https://github.com/ZeroSkere/orbiter) (ultra-lightweight native Rust computer-use MCP engine for Antigravity), **Orbiter Harness** brings the same zero-bloat engineering ethos to **multi-agent orchestration**: a single **~3.5 MB** compiled Rust binary that delivers a **CLI**, a **native desktop app (`tao` + `wry` WebView2)**, and a **Stdio MCP server** — adding capabilities the standard Antigravity desktop app does not have.

## What Orbiter Harness Adds Beyond the Standard Antigravity App

| Capability | Standard Antigravity App | **Orbiter Harness (Rust)** |
| :--- | :---: | :---: |
| **Simultaneous Multi-Subscription Pool** | Single signed-in account | Combine multiple official `agy` profiles (Personal Ultra + Workspace Team + GCP PAYG), Antigravity `ConversationService`, Gemini/OpenAI/Anthropic BYOK keys, Ollama, Codex CLI, Claude Code & OpenCode |
| **Automatic 429 / Quota Failover** | Stops on rate limit | Automatic cooldown timer + instant failover to the next healthy subscription |
| **Role-Based & Load-Balanced Routing** | Manual model switch | Route `planner`, `coder`, and `reviewer` tasks to dedicated subscriptions, or fan out via `least-loaded` / `round-robin` |
| **Isolated `git worktree` Swarms** | Manual workspace handling | Spawns parallel workers in isolated `.orbiter-worktrees/*` branches with diff inspection, 1-click merge, and prune |
| **Deterministic Verification Gates** | Prompt-only checks | Runs real shell gates (`cargo test`, `npm test`, lint) with bounded auto-repair loops on failure |
| **Zero-Electron Native Footprint** | Electron (~500+ MB RAM) | 100% Rust binary (~3.5 MB) + native WebView2 (~35 MB RAM), vanilla HTML/CSS/JS embedded at compile time |
| **Clean, Anti-Slop Telemetry UI** | — | Built with **Modern Web Guidance**: `color-scheme` + `light-dark()`, `<dialog closedby="any">`, Popover API, `@starting-style`, and `@container` responsive tables |
| **Native Orbiter Computer-Use Detection** | Separate tool | Auto-detects `orbiter.exe` for hybrid code + desktop automation workflows |

> **Official authentication only:** Multi-subscription profiles use official isolated CLI profile directories (`~/.orbiter-harness/profiles/<name>`), the documented local Antigravity `ConversationService`, and API keys stored securely in Windows Credential Manager via Win32 `CredWriteW`/`CredReadW` (never plaintext in `config.toml`).

## Quick Start

### Build from Source (Rust)

```powershell
git clone https://github.com/ZeroSkere/orbiter-harness.git
cd orbiter-harness
cargo build --release --locked
```

### Launch the Native Rust Desktop App

```powershell
orbiter-harness app
```

*(Or run `orbiter-harness web --open` to open the exact same UI in your browser at `http://127.0.0.1:4747`.)*

### Configure Multiple Subscriptions

```powershell
# 1. Add isolated Antigravity CLI profiles (Personal Ultra + Workspace Team)
orbiter-harness pool add agy-personal --provider agy-profile --model pro --roles planner,coder --priority 1
orbiter-harness pool add agy-work     --provider agy-profile --model flash --roles coder,reviewer --priority 2

# 2. Add a Gemini API BYOK fallback (stored securely in Windows Credential Manager)
orbiter-harness pool add gemini-byok  --provider gemini-api --model gemini-2.5-pro --roles any --priority 10
orbiter-harness pool set-key gemini-byok "<YOUR_GEMINI_API_KEY>"

# 3. Add OpenAI / OpenRouter / local Ollama or CLI agents (codex / claude / opencode)
orbiter-harness pool add codex-cli    --provider cli-agent --command codex --roles coder --priority 5

# 4. Verify all subscriptions in parallel
orbiter-harness pool test
```

### Run Single Tasks or Parallel Worktree Swarms

```powershell
# Run a task on Antigravity (Gemini 4 Neon / pro tier)
orbiter-harness run "Audit auth middleware and add regression tests" --role planner --model pro --worktree --recipe rust-verify

# Launch a parallel swarm across all healthy subscriptions in isolated git worktrees
orbiter-harness swarm examples/swarm.toml --worktrees

# Inspect, merge, and clean worktrees
orbiter-harness worktree list
orbiter-harness worktree merge orbiter/a1b2c3d4-add-unit-tests
```

## MCP Tools (6 Compact Tools for Antigravity)

Copy `antigravity-plugin/` and `orbiter-harness.exe` into `~/.gemini/config/plugins/orbiter-harness/` (or run `install.ps1` once a release is published) to expose:

- `pool_status` — Inspect all subscriptions, active concurrency, cooldown timers, and routing strategy.
- `spawn_task` — Dispatch one task through the multi-subscription failover router (with optional `use_worktree` & `recipe`).
- `spawn_swarm` — Launch N parallel tasks across all healthy subscriptions in isolated `git worktree` branches.
- `task_status` — Read live status, token telemetry, gate results, and output.
- `worktree_diff` — Inspect `git diff` of an isolated worker branch before merging.
- `abort_run` — Stop a single worker or trigger the global kill-switch.
- `browser_read` — Read the active Chromium tab state (URL, title, selection, visible text) synced from the Orbiter Harness Chrome Extension.
- `browser_act` — Send live browser actions (`navigate`, `read_page`, `click`, `type`, `scroll`, `screenshot`) to the connected Chrome Extension.

## Integrated Chromium Browser & Chrome Extension (Manifest V3)

Orbiter Harness includes both an **integrated Browser tab** inside the native WebView2 desktop app and a **Chrome/Edge Manifest V3 Extension (`extension/`)** with a native **Side Panel** (like Claude in Chrome):

1. Start `orbiter-harness app` (or `orbiter-harness web`).
2. Open `chrome://extensions` (or `edge://extensions`), enable **Developer mode**, click **Load unpacked**, and select the `extension/` folder.
3. Click the **Orbiter Harness** icon to open the Side Panel on any webpage, attach page content/screenshots directly to your multi-subscription chat, or let agents drive the active tab via `browser_read` / `browser_act`.

## CLI Reference

```powershell
orbiter-harness app                # Launch native Rust WebView2 desktop app
orbiter-harness web --port 4747    # Serve web UI & SSE stream locally
orbiter-harness doctor             # Check Antigravity LS, Orbiter CUA, git, and subscriptions
orbiter-harness pool list / test   # Inspect or health-check all subscriptions in parallel
orbiter-harness run "<prompt>"     # Execute a single task with failover & optional worktree/gate
orbiter-harness swarm <file.toml>  # Execute parallel tasks in isolated git worktrees
orbiter-harness worktree list      # List, diff, merge, or remove worktrees
orbiter-harness mcp                # Start Stdio MCP server (JSON-RPC 2.0)
```

## License

MIT — see [LICENSE](LICENSE).
