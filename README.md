<p align="center">
  <b>ORBITER HARNESS</b><br>
  <b>100% Rust multi-subscription agent orchestrator &amp; harness — built and optimized for Google Antigravity.</b>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-100%25%20Native-F97316?logo=rust&logoColor=white" alt="100% Rust">
  <img src="https://img.shields.io/badge/Desktop-WebView2%20(Zero%20Electron)-111827" alt="WebView2 Native">
  <img src="https://img.shields.io/badge/MCP-Stdio%20JSON--RPC%202.0-111827" alt="MCP Stdio">
</p>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a>
</p>

Inspired by [**Orbiter**](https://github.com/ZeroSkere/orbiter) (native Rust computer-use engine for Antigravity), **Orbiter Harness** brings the same zero-bloat engineering ethos to **multi-agent orchestration**: a single compiled Rust binary that delivers a **CLI**, a **native desktop app (`tao` + `wry` WebView2)**, and a **Stdio MCP server** — adding capabilities the standard Antigravity desktop app does not have.

## What Orbiter Harness Adds Beyond the Standard Antigravity App

| Capability | Standard Antigravity App | **Orbiter Harness (Rust)** |
| :--- | :---: | :---: |
| **Simultaneous Multi-Subscription Pool** | Single signed-in account | Combine multiple official `agy` profiles (Personal Ultra + Workspace Team + GCP PAYG), Antigravity `ConversationService`, Gemini/OpenAI/Anthropic BYOK keys, Ollama, Codex CLI, Claude Code & OpenCode |
| **Automatic 429 / Quota Failover** | Stops on rate limit | Automatic cooldown timer + instant failover to the next healthy subscription |
| **Role-Based & Load-Balanced Routing** | Manual model switch | Route `planner`, `coder`, and `reviewer` tasks to dedicated subscriptions, or fan out via `least-loaded` / `round-robin` |
| **Isolated `git worktree` Swarms** | Manual workspace handling | Spawns parallel workers in isolated `.orbiter-worktrees/*` branches with diff inspection, 1-click merge, and prune |
| **Deterministic Verification Gates** | Prompt-only checks | Runs real shell gates (`cargo test`, `npm test`, lint) with bounded auto-repair loops on failure |
| **Zero-Electron Native Footprint** | Electron (~500+ MB RAM) | 100% Rust binary + native WebView2 (~35 MB RAM), vanilla HTML/CSS/JS embedded at compile time |
| **Clean, Anti-Slop Telemetry UI** | — | Built with **Modern Web Guidance**: `color-scheme` + `light-dark()`, `<dialog closedby="any">`, Popover API, `@starting-style`, and `@container` responsive tables |

> **Official auth only:** Multi-subscription profiles use official isolated CLI profile directories (`~/.orbiter-harness/profiles/<name>`), the documented local Antigravity `ConversationService`, and API keys stored securely in Windows Credential Manager (never plaintext in `config.toml`).

## Quick Start

### Build from Source (Rust)

```powershell
git clone https://github.com/ZeroSkere/orbiter-harness.git
cd orbiter-harness
cargo build --release
```

### Launch the Native Rust Desktop App

```powershell
orbiter-harness app
```

*(Or run `orbiter-harness web --open` to open the exact same UI in your browser.)*

### Configure Multiple Subscriptions

```powershell
# 1. Add isolated Antigravity CLI profiles (Personal Ultra + Workspace Team)
orbiter-harness pool add agy-personal --provider agy-profile --model pro --roles planner,coder --priority 1
orbiter-harness pool add agy-work     --provider agy-profile --model flash --roles coder,reviewer --priority 2

# 2. Add a Gemini API BYOK fallback (stored in Windows Credential Manager)
orbiter-harness pool add gemini-byok  --provider gemini-api --model gemini-2.5-pro --roles any --priority 10
orbiter-harness pool set-key gemini-byok "<YOUR_GEMINI_API_KEY>"

# 3. Add OpenAI / OpenRouter / local Ollama or CLI agents (codex / claude / opencode)
orbiter-harness pool add codex-cli    --provider cli-agent --command codex --roles coder --priority 5

# 4. Verify all subscriptions in parallel
orbiter-harness pool test
```

### Run Single Tasks or Parallel Worktree Swarms

```powershell
# Single task routed automatically with failover
orbiter-harness run "Add rate-limit unit tests" --role coder --worktree --recipe rust-verify

# Parallel swarm across all healthy subscriptions in isolated git worktrees
orbiter-harness swarm examples/swarm.toml --worktrees

# Inspect, merge, and prune worktrees
orbiter-harness worktree list
orbiter-harness worktree merge orbiter/a1b2c3d4-add-unit-tests
```

### Antigravity MCP Integration

Copy `antigravity-plugin/` and `orbiter-harness.exe` into `~/.gemini/config/plugins/orbiter-harness/` (or run `install.ps1` once a release is published) to expose 6 compact MCP tools (`pool_status`, `spawn_task`, `spawn_swarm`, `task_status`, `worktree_diff`, `abort_run`) directly inside Antigravity.

## License

MIT — see [LICENSE](LICENSE).
