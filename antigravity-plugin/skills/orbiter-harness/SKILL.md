---
name: orbiter-harness
description: Native Rust multi-subscription agent orchestrator and git worktree swarm harness built for Antigravity. Use when dispatching parallel tasks across multiple accounts/subscriptions with automatic 429 failover and deterministic verification gates.
---

# Orbiter Harness — Multi-Subscription Swarm Playbook

Orbiter Harness extends Antigravity with simultaneous multi-subscription pools, automatic rate-limit failover, isolated `git worktree` execution, and deterministic verification gates.

## MCP Tools (6 Compact Tools)

1. `pool_status` — Inspect all configured subscriptions (`agy-profile`, `antigravity-ls`, `gemini-api`, `openai-compat`, `anthropic-api`, `cli-agent`), active concurrency, cooldown timers, and routing strategy.
2. `spawn_task` — Dispatch one task through the multi-subscription router with optional `use_worktree: true` and `recipe` (e.g. `rust-verify`, `web-verify`).
3. `spawn_swarm` — Launch N independent tasks in parallel across all healthy subscriptions, each in its own `git worktree` branch.
4. `task_status` — Poll run status, token telemetry, gate results, and output.
5. `worktree_diff` — Inspect `git diff` of an isolated worker branch before merging.
6. `abort_run` — Stop a single run or trigger the global kill-switch.

## Best Practices
- Check `pool_status` before large swarms to confirm healthy subscriptions.
- Always enable `use_worktrees: true` when multiple workers modify the same repository.
- Prefer recipes with test gates (`rust-verify`, `web-verify`) so workers auto-repair failing builds before reporting done.
