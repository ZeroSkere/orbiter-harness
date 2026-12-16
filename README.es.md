<p align="center">
  <b>ORBITER HARNESS</b><br>
  <b>Orquestador de agentes y harness multi-suscripción 100% en Rust — diseñado y optimizado para Google Antigravity.</b>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-100%25%20Nativo-F97316?logo=rust&logoColor=white" alt="100% Rust">
  <img src="https://img.shields.io/badge/Desktop-WebView2%20(Cero%20Electron)-111827" alt="WebView2 Nativo">
  <img src="https://img.shields.io/badge/MCP-Stdio%20JSON--RPC%202.0-111827" alt="MCP Stdio">
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

Inspirado en [**Orbiter**](https://github.com/ZeroSkere/orbiter) (motor nativo de computer-use en Rust para Antigravity), **Orbiter Harness** aplica la misma filosofía ultra-ligera a la **orquestación paralela de agentes**: un solo binario compilado en Rust que incluye **CLI**, **app de escritorio nativa (`tao` + `wry` WebView2)** y **servidor MCP Stdio**, añadiendo mejoras que la app estándar de Antigravity no tiene.

## Qué añade frente a la app estándar de Antigravity

- **Múltiples suscripciones a la vez**: combina perfiles oficiales aislados de `agy` (Personal Ultra + Workspace Team + GCP PAYG), el puente local `ConversationService` de Antigravity, claves BYOK (Gemini, OpenAI, Anthropic, OpenRouter, Ollama) y agentes CLI (`codex`, `claude`, `opencode`).
- **Failover automático por cuota / 429**: al detectar límite de cuota, aplica cooldown al perfil y redirige al instante al siguiente perfil disponible.
- **Enrutamiento por rol y balanceo**: asigna *planner*, *coder* y *reviewer* a suscripciones distintas, o distribuye carga con `least-loaded` / `round-robin`.
- **Swarms en `git worktree` aislados**: ejecuta N agentes en paralelo sin conflictos, inspecciona diffs y fusiona en 1 clic.
- **Verification Gates deterministas**: ejecuta `cargo test`, `npm test` o linters automáticamente y reintenta con el error real si falla.
- **Interfaz limpia y simple sin estética genérica de IA**: diseñada siguiendo **Modern Web Guidance** (`color-scheme` + `light-dark()`, `<dialog closedby="any">`, Popover API, `@starting-style` y tablas responsivas con `@container`).

## Uso rápido

```powershell
cargo build --release
.\target\release\orbiter-harness.exe doctor
.\target\release\orbiter-harness.exe app
```

Consulta [README.md](README.md) para la referencia completa de comandos CLI, configuración multi-suscripción y plugin MCP para Antigravity.

## Licencia

MIT — ver [LICENSE](LICENSE).
