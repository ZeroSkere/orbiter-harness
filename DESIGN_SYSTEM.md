# ORBITER Harness — Permanent Design System

This document defines the permanent visual language, design tokens, and component standards for **ORBITER Harness** (Desktop App, Web UI, and Chromium Side Panel Extension).

---

## 1. Design Philosophy

ORBITER Harness is a professional desktop engineering tool for orchestrating Google Antigravity, multi-subscription pools, isolated git worktrees, and live browser automation.

- **Precision over decoration:** Every border, badge, and spacing unit must communicate hierarchy or state.
- **Calm technical density:** Compact, scannable layouts inspired by Linear, Cursor, Raycast, Vercel, and VS Code — with an identity unique to ORBITER.
- **No AI-dashboard tropes:** Zero decorative gradients, zero glassmorphism, zero neon glows, zero cards nested inside cards, zero emojis as icon substitutes.

---

## 2. Color Tokens (`frontend/src/styles/tokens.css`)

Dark mode is the primary experience.

### Surfaces
| Token | Hex | Role |
| :--- | :--- | :--- |
| `--bg-canvas` | `#0D0F12` | Primary workspace canvas |
| `--bg-subtle` | `#12151A` | Secondary surfaces (sidebar, inspector, topbar, composer) |
| `--bg-elevated` | `#181C22` | Elevated panels, inputs, active rows, dialogs |
| `--bg-hover` | `#20252D` | Hover states on interactive surfaces |

### Borders
| Token | Hex | Role |
| :--- | :--- | :--- |
| `--border-subtle` | `#292F38` | Default structural 1px borders |
| `--border-muted` | `#1E232B` | Hairline inner dividers (table rows, list separators) |
| `--border-strong` | `#39414E` | Focus / emphasized interactive borders |

### Typography
| Token | Hex | Role |
| :--- | :--- | :--- |
| `--text-primary` | `#E8ECF2` | Primary headings, labels, message body |
| `--text-secondary` | `#929BA8` | Supporting labels, descriptions, inactive navigation |
| `--text-tertiary` | `#66707E` | Metadata, timestamps, keyboard hints, placeholders |

### Brand Accent & Semantic States
| Token | Hex | Role |
| :--- | :--- | :--- |
| `--accent` | `#6489F5` | Primary interactive accent, active focus, user prompt rail |
| `--accent-hover` | `#7A9BF7` | Hover state for primary accent buttons |
| `--accent-muted` | `rgba(100, 137, 245, 0.14)` | Subtle active tint / selection background |
| `--status-success` | `#3FB979` | Ready, connected, passed gate, completed |
| `--status-warning` | `#D9A648` | Cooldown, queued, standby, context warning |
| `--status-error` | `#E06363` | Failed, aborted, destructive actions |
| `--status-info` | `#6489F5` | Informational, executing, active pulse |

---

## 3. Typography Scale

- **UI Font (`--font-sans`):** `"Inter", "Geist", "Segoe UI Variable", system-ui, -apple-system, sans-serif`
- **Technical Font (`--font-mono`):** `"JetBrains Mono", "Geist Mono", "Cascadia Code", ui-monospace, monospace`
- **Tabular Numerals:** Always apply `tabular-nums` to token counts, latencies, percentages, priorities, and timestamps.

| Role | Size | Weight | Tracking |
| :--- | :--- | :--- | :--- |
| Page Title | `15px` | `600` | `-0.015em` |
| Section Title / Topbar | `13px` | `600` | `-0.01em` |
| Body / Chat Prose | `13.5px` | `400` | `0` (`line-height: 1.6`) |
| Compact Control / Row | `12px` | `500` | `0` |
| Metadata / Mono Data | `11px` | `400–500` | `0` |
| Micro Section Label | `10px` | `600` | `0.08em` uppercase |

---

## 4. Layout, Spacing & Radii

- **Spacing Scale:** `4px` base grid (`4, 6, 8, 10, 12, 16, 20, 24`).
- **Radii:**
  - `--radius-sm`: `5px` (badges, compact buttons, selects, kbd hints)
  - `--radius-md`: `7px` (navigation rows, inputs, cards, code blocks)
  - `--radius-lg`: `10px` (composer dock, modal dialogs)
- **Motion:** Fast, crisp transitions (`120ms–160ms cubic-bezier(0.16, 1, 0.3, 1)`), respecting `prefers-reduced-motion: reduce`.
- **Breakpoints:**
  - Desktop primary: `>= 1024px` (3-pane: collapsible sidebar + central workspace + resizable inspector)
  - Compact desktop / split-screen: `< 1024px` (sidebar collapses cleanly; inspector toggles on demand)
  - Narrow: `< 720px` (single focused workspace with compact navigation)

---

## 5. Core Reusable Primitives (`frontend/src/components/ui/`)

All views must compose from these primitives instead of inventing ad-hoc styles:
- `Button` (`primary`, `secondary`, `ghost`, `danger`; `xs`, `sm`, `md`)
- `Badge` & `StatusDot` (`success`, `warning`, `error`, `info`, `neutral`)
- `SectionHeader` (uppercase micro-label + optional count/action)
- `KeyValueRow` (flat horizontal telemetry row without nested card chrome)
- `EmptyState` & `Skeleton` (clean loading and empty states)
- `ConfirmDialog` (native `<dialog closedby="any">` confirmation for destructive actions)
