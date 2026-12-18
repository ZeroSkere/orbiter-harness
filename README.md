<p align="center">
  <img src="assets/orbiter-harness-banner-en.jpg" alt="Orbiter Harness — Autonomous Coding-Agent CLI & Multi-Subscription Orchestrator for Antigravity" width="760">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/version-v0.6.0-6489F5" alt="v0.6.0">
  <img src="https://img.shields.io/badge/Rust-100%25%20Native-F97316?logo=rust&logoColor=white" alt="Rust Native">
  <img src="https://img.shields.io/badge/Desktop-WebView2%20%2B%20System%20Tray-181C22" alt="WebView2 + System Tray">
  <img src="https://img.shields.io/badge/Agent-Persistent%20Coding%20Loop-25D366" alt="Autonomous Coding Loop">
</p>

<p align="center">
  <b>100% Rust Autonomous Coding-Agent CLI, Persistent Verification Loops, Multi-Subscription Desktop Harness (System Tray) &amp; Live Chrome Extension — built for Google Antigravity, also compatible with Gemini API, OpenAI, Anthropic, Codex CLI, Claude Code &amp; OpenCode.</b>
</p>

<p align="center">
  <b>English</b> · <a href="README.es.md">Español</a>
</p>

Part of the [**Orbiter Ecosystem**](https://github.com/ZeroSkere/orbiter) (alongside [**Orbiter**](https://github.com/ZeroSkere/orbiter), the ultra-low-latency native Rust computer-use engine), **Orbiter Harness** is a single compiled Rust binary that unifies:
1. **Autonomous Coding-Agent CLI (`orbiter`)** — Interactive Hermes-style terminal agent with sandboxed file tools (`list_dir`, `read_file`, `search`, `write_file`, `edit_file`, `run_command`) and **persistent loops** that keep working and self-repairing until your verification command (`--verify` / `--until`) actually passes.
2. **Native Desktop Harness + Windows System Tray (`orbiter app --background`)** — Zero-Electron `tao` + `wry` WebView2 app with the permanent **ORBITER Design System**, docked native Chromium browser, multi-subscription failover pool, and isolated `git worktree` swarms.
3. **Live Chrome/Edge Extension (Manifest V3)** — Side Panel with voice input, Set-of-Marks `[1..N]` DOM mapping, and animated on-page Orbiter execution aura & cursor.
4. **Stdio MCP Server (`orbiter mcp`)** — 9 tools for Antigravity, Codex CLI, Claude Code, and OpenCode.

---

## Install (1 Command or Standalone `.exe`)

### Windows — One-Line CLI + Desktop + Tray Installer (PowerShell)
```powershell
irm https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.ps1 | iex
```
Or download and double-click **`orbiter-harness-setup-windows-x64.exe`** (or the portable `.zip`) from [**GitHub Releases**](https://github.com/ZeroSkere/orbiter-harness/releases/latest).

### macOS & Linux — One-Line Portable CLI Installer
```sh
curl -fsSL https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.sh | sh
```

### Build from Source (Any Platform with Rust)
```sh
git clone https://github.com/ZeroSkere/orbiter-harness.git
cd orbiter-harness
cargo build --release --locked
```

---

## Autonomous Coding Agent & Persistent Loops

Open **any CMD, PowerShell, or terminal** and run:

```sh
# Launch the interactive Hermes-style coding agent CLI
orbiter

# Run an autonomous coding task with mandatory verification
orbiter code "Add unit tests for auth middleware" --verify "cargo test"

# Persistent loop: keeps iterating & fixing until the command succeeds
orbiter loop "Fix all failing tests and lint errors" --until "cargo test" --worktree

# Quick one-shot question from terminal
orbiter ask explain the architecture of this repo

# Control your active Chrome tab directly from CLI
orbiter browser https://github.com
orbiter browser dom
orbiter browser shot

# Live status card (Antigravity LS, Tray server, Chrome bridge, subscriptions)
orbiter status
```

Inside the interactive CLI (`orbiter`), use slash commands:
- `/agent [on|off]` — Toggle autonomous coding-agent loop for every message.
- `/code <goal>` / `/loop <goal>` — Run a single autonomous coding loop.
- `/verify <cmd>` — Require `<cmd>` to pass before the agent is allowed to finish (`done`).
- `/approve auto|ask|ro` — Command approval policy (ask before shell commands, run unattended, or read-only).
- `/model <pro|flash|...>`, `/sub <name|auto>`, `/role <coder|planner|reviewer>`, `/pool`, `/worktree`, `/browser <url>`, `/dom`, `/shot`, `/status`, `/compact`, `/help`, `/exit`.

---

## What Orbiter Harness Adds Beyond the Standard Antigravity App

| Capability | Standard Antigravity App | **Orbiter Harness (Rust)** |
| :--- | :---: | :---: |
| **Autonomous Coding-Agent CLI (`orbiter`)** | IDE-only | Run `orbiter` from any CMD/PowerShell/macOS/Linux terminal with persistent `--until` loops |
| **Simultaneous Multi-Subscription Pool** | Single signed-in account | Combine multiple `agy` profiles, local Antigravity `ConversationService`, Gemini/OpenAI/Anthropic BYOK keys (Win32 Credential Manager), Ollama, Codex CLI, Claude Code & OpenCode |
| **Automatic 429 / Quota Failover** | Stops on rate limit | Automatic cooldown timer + instant failover to the next healthy subscription |
| **Isolated `git worktree` Swarms** | Manual workspace handling | Spawns parallel workers in `.orbiter-worktrees/*` branches with diff inspection, 1-click merge & prune |
| **Background System Tray Mode** | Built-in | Native Win32 System Tray icon (`orbiter app --background`): closing the window hides to tray and keeps the local server + Chrome bridge alive |
| **Live Chrome Extension + Visual Aura** | Built-in | MV3 Side Panel with Set-of-Marks `[1..N]`, voice input, and animated Orbiter edge aura & cursor on-page |
| **Zero-Electron Native Footprint** | Electron (~500+ MB RAM) | Single Rust binary (~4 MB) + native WebView2 (~35 MB RAM) |

---

## Multi-Subscription Pool & Swarms

```powershell
# Add isolated Antigravity profiles + API fallbacks
orbiter pool add agy-personal --provider agy-profile --model pro --roles planner,coder --priority 1
orbiter pool add gemini-byok  --provider gemini-api  --model gemini-2.5-pro --roles any --priority 10
orbiter pool set-key gemini-byok "<YOUR_GEMINI_API_KEY>"
orbiter pool test

# Run a parallel multi-agent swarm in isolated git worktrees
orbiter swarm examples/swarm.toml --worktrees
```

## Chrome / Edge Extension (Manifest V3)
1. Download `orbiter-harness-extension-v0.6.0.zip` from Releases (or use the `extension/` folder).
2. Open `chrome://extensions`, enable **Developer mode**, and load unpacked.
3. Click the **Orbiter Harness** icon to open the Side Panel — it connects automatically to the background tray server (`http://127.0.0.1:4747`).

## Ecosystem
- [**Orbiter**](https://github.com/ZeroSkere/orbiter) — Ultra-low-latency native Rust computer-use engine (OS-level mouse, keyboard, UI tree & screen observation).
- [**Orbiter Harness**](https://github.com/ZeroSkere/orbiter-harness) — Autonomous coding-agent CLI, persistent verification loops, multi-subscription desktop harness & Chrome bridge.

## License
MIT — see [LICENSE](LICENSE).
