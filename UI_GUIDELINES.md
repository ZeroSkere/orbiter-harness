# ORBITER Harness — UI & UX Guidelines

Operational guidelines for designing and implementing interfaces in **ORBITER Harness**.

---

## 1. Layout Ergonomics

1. **Left Sidebar (`248px` expanded / `52px` collapsed, `Ctrl+B`):**
   - Vertical primary navigation (`Chat`, `Subscriptions`, `Runs`, `Worktrees`) with Lucide icons, active left indicator (`#6489F5`), and tabular item counts.
   - Compact session list + collapsible Antigravity Synced list.
   - Flat bottom Session Quota strip — never nested cards.
2. **Context-Aware Top Bar (`44px` height):**
   - Left: Current view or session title + workspace path badge.
   - Right: Only controls relevant to the active context (`ctx %` + `/compact` on Chat, `Stop` when needed, Inspector toggle `Ctrl+I`).
3. **Focused Central Workspace:**
   - **Chat is a developer workspace, not a consumer messenger:**
     - User prompts use a clean full-width tinted block (`#12151A`) with a subtle `#6489F5` left rail — never oversized floating bubbles.
     - Model responses present inline metadata (subscription, model, tokens, latency) with zero visual clutter, collapsible **Reasoning** and **Tool Execution** panels, and crisp Markdown + code blocks with Copy controls.
   - **Composer Dock:**
     - Elevated `#12151A` editor surface with `#292F38` border (`#6489F5` focus border).
     - Clear separation between **Routing/Model controls** (left) and **Execution/Send controls** (right), with visible keyboard hints (`↵`).
4. **Resizable Right Contextual Inspector (`280px–560px`, persisted in `localStorage`):**
   - Drag handle on the left border for comfortable Browser/Diff inspection.
   - Flat section headers and `KeyValueRow` telemetry — avoid wrapping every metric in separate boxes.

---

## 2. Interaction & Accessibility Standards

- **Keyboard-First:** `N` new session, `Ctrl+B` toggle sidebar, `Ctrl+I` toggle inspector, `Enter` send prompt, `Shift+Enter` newline, `Esc` close dialog, `Esc × 2` global abort.
- **Destructive Actions:** Deleting a session, removing a subscription, or pruning a worktree must require explicit confirmation via `ConfirmDialog`.
- **Native Web Primitives:** Use `<dialog closedby="any">` with `showModal()`, semantic `<table>`, `<details>/<summary>`, and `aria-label` / `aria-selected` / `title` tooltips on icon-only controls.
- **Zero Unnecessary Scrolls:** Root container locks to `h-dvh overflow-hidden`; only designated scrollable regions (`sidebar-scroll`, `chat-messages`, `inspector-body`, `view-scroll`) scroll vertically.
- **Persistence:** Persist UI preferences (`sidebarCollapsed`, `auxOpen`, `auxWidth`, `auxTab`) in `localStorage`.

---

## 3. Prohibited Anti-Patterns

- Never use saturated backgrounds across large containers.
- Never nest cards inside cards.
- Never use emojis instead of `lucide-react` icons.
- Never hardcode arbitrary hex colors outside `frontend/src/styles/tokens.css`.
- Never replace real Rust API data with placeholder/mock telemetry.
