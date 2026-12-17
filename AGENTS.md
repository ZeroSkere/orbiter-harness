# ORBITER Harness — Persistent Agent Instructions

## Permanent Design System Enforcement (MANDATORY)

All new UI features, components, pages and modifications must strictly follow the established ORBITER Design System. Do not introduce alternative visual styles, inconsistent spacing, arbitrary colors, decorative gradients or generic AI-generated dashboard patterns. Reuse existing design tokens and components. Any proposed visual deviation must be intentional and justified.

### Authoritative Design References
- Design tokens & palette: [`DESIGN_SYSTEM.md`](DESIGN_SYSTEM.md) and [`frontend/src/styles/tokens.css`](frontend/src/styles/tokens.css)
- Layout & interaction rules: [`UI_GUIDELINES.md`](UI_GUIDELINES.md)
- Reusable UI primitives: [`frontend/src/components/ui/`](frontend/src/components/ui/)

### Engineering Guardrails
1. **Preserve the Rust backend & API contracts** (`src/`): never break existing REST/SSE/MCP/Native-Host endpoints or replace real telemetry with mock data.
2. **Use centralized tokens only:** Reference CSS variables from `frontend/src/styles/tokens.css` (`--bg-canvas`, `--bg-subtle`, `--bg-elevated`, `--bg-hover`, `--border-subtle`, `--text-primary`, `--text-secondary`, `--text-tertiary`, `--accent`, `--status-*`) rather than ad-hoc colors.
3. **Reuse primitives:** Use `Button`, `Badge`, `StatusDot`, `SectionHeader`, `KeyValueRow`, `EmptyState`, `Skeleton`, and `ConfirmDialog` from `frontend/src/components/ui/`.
4. **Verify after UI changes:** Run `npm run build` in `frontend/`, `cargo test --offline`, and `cargo build --release --offline`, plus visual inspection in a browser.
