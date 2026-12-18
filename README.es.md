<p align="center">
  <img src="assets/orbiter-harness-banner-es.jpg" alt="Orbiter Harness — Agente de Código CLI y Orquestador Multi-Suscripción para Antigravity" width="760">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/licencia-MIT-blue.svg" alt="Licencia: MIT"></a>
  <img src="https://img.shields.io/badge/versi%C3%B3n-v0.6.0-6489F5" alt="v0.6.0">
  <img src="https://img.shields.io/badge/Rust-100%25%20Nativo-F97316?logo=rust&logoColor=white" alt="Rust Nativo">
  <img src="https://img.shields.io/badge/Escritorio-WebView2%20%2B%20System%20Tray-181C22" alt="WebView2 + System Tray">
  <img src="https://img.shields.io/badge/Agente-Bucle%20Persistente-25D366" alt="Bucle Persistente">
</p>

<p align="center">
  <b>Agente de Código Autónomo en CLI, Bucles Persistentes con Verificación, Harness de Escritorio Multi-Suscripción (en Bandeja del Sistema) y Extensión de Chrome 100% en Rust — optimizado para Google Antigravity y compatible con Gemini API, OpenAI, Anthropic, Codex CLI, Claude Code y OpenCode.</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

Parte del [**Ecosistema Orbiter**](https://github.com/ZeroSkere/orbiter) (junto a [**Orbiter**](https://github.com/ZeroSkere/orbiter), el motor nativo de computer-use en Rust), **Orbiter Harness** unifica en un solo binario compilado en Rust:
1. **Agente de Código Autónomo en CLI (`orbiter`)** — Interfaz interactiva estilo Hermes desde cualquier terminal con herramientas reales sobre archivos (`list_dir`, `read_file`, `search`, `write_file`, `edit_file`, `run_command`) y **bucles persistentes** que siguen iterando y corrigiendo hasta que tus pruebas/verificaciones (`--verify` / `--until`) pasen realmente.
2. **App de Escritorio Nativa + Bandeja del Sistema (`orbiter app --background`)** — Cero Electron (`tao` + `wry` WebView2), con el sistema de diseño permanente **ORBITER**, navegador Chromium nativo integrado, pool multi-suscripción con failover automático y enjambres en `git worktree` aislados.
3. **Extensión de Chrome / Edge (Manifest V3)** — Side Panel con dictado por voz, mapeo DOM Set-of-Marks `[1..N]` y animación en vivo de aura + cursor orbital sobre la página.
4. **Servidor MCP Stdio (`orbiter mcp`)** — 9 herramientas listas para Antigravity, Codex CLI, Claude Code y OpenCode.

---

## Instalación (1 Comando o Instalador `.exe` Portable)

### Windows — Instalación en 1 Comando (CLI + App de Escritorio + Bandeja)
```powershell
irm https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.ps1 | iex
```
O descarga y haz doble clic en **`orbiter-harness-setup-windows-x64.exe`** (o el `.zip` portable) desde [**GitHub Releases**](https://github.com/ZeroSkere/orbiter-harness/releases/latest).

### macOS y Linux — Instalación Portable en 1 Comando
```sh
curl -fsSL https://raw.githubusercontent.com/ZeroSkere/orbiter-harness/main/install.sh | sh
```

### Compilar desde el Código Fuente (Cualquier Plataforma con Rust)
```sh
git clone https://github.com/ZeroSkere/orbiter-harness.git
cd orbiter-harness
cargo build --release --locked
```

---

## Agente de Código Autónomo y Bucles Persistentes

Abre **cualquier CMD, PowerShell o terminal** y ejecuta:

```sh
# Abre el agente de código interactivo estilo Hermes
orbiter

# Ejecuta una tarea de código con verificación obligatoria
orbiter code "Añade pruebas unitarias al middleware de auth" --verify "cargo test"

# Bucle persistente: no termina hasta que el comando pase
orbiter loop "Corrige todos los tests y errores de lint" --until "cargo test" --worktree

# Pregunta rápida directa desde la terminal
orbiter ask explicame la arquitectura de este repositorio

# Controla tu pestaña activa de Chrome desde la CLI
orbiter browser https://github.com
orbiter browser dom
orbiter browser shot

# Tarjeta de estado en vivo (Antigravity LS, servidor Tray, Chrome, suscripciones)
orbiter status
```

Dentro del chat interactivo (`orbiter`), usa comandos slash:
- `/agent [on|off]` — Activa/desactiva el modo agente autónomo con bucle para cada mensaje.
- `/code <meta>` / `/loop <meta>` — Ejecuta un bucle de código sobre una meta puntual.
- `/verify <cmd>` — Exige que `<cmd>` pase antes de aceptar que la tarea terminó (`done`).
- `/approve auto|ask|ro` — Política de aprobación (preguntar antes de comandos, automático o solo lectura).
- `/model <pro|flash|...>`, `/sub <nombre|auto>`, `/role <coder|planner|reviewer>`, `/pool`, `/worktree`, `/browser <url>`, `/dom`, `/shot`, `/status`, `/compact`, `/help`, `/exit`.

---

## Qué Añade Orbiter Harness Frente a la App Estándar de Antigravity

| Capacidad | App Estándar de Antigravity | **Orbiter Harness (Rust)** |
| :--- | :---: | :---: |
| **Agente de Código CLI (`orbiter`)** | Solo en el IDE | Ejecuta `orbiter` en cualquier CMD/PowerShell/macOS/Linux con bucles persistentes `--until` |
| **Pool Multi-Suscripción Simultáneo** | Una sola cuenta | Combina múltiples perfiles `agy`, Antigravity LS local, claves BYOK (Gemini/OpenAI/Anthropic en Windows Credential Manager), Ollama, Codex CLI, Claude Code y OpenCode |
| **Failover Automático por Cuota / 429** | Se detiene al límite | Cooldown automático + salto instantáneo a la siguiente suscripción sana |
| **Enjambres en `git worktree` Aislados** | Manual | Lanza agentes en paralelo en ramas `.orbiter-worktrees/*` con diff, merge en 1 clic y limpieza |
| **Modo Segundo Plano (System Tray)** | Integrado | Icono nativo Win32 en la bandeja (`orbiter app --background`): cerrar la ventana la oculta manteniendo vivo el servidor y la extensión de Chrome |
| **Extensión de Chrome con Animación** | Integrado | Side Panel MV3 con Set-of-Marks `[1..N]`, voz y aura/cursor orbital en vivo sobre la pestaña |
| **Huella Nativa Sin Electron** | Electron (~500+ MB RAM) | Binario único en Rust (~4 MB) + WebView2 nativo (~35 MB RAM) |

---

## Pool Multi-Suscripción y Enjambres

```powershell
# Añade perfiles aislados de Antigravity y respaldos por API
orbiter pool add agy-personal --provider agy-profile --model pro --roles planner,coder --priority 1
orbiter pool add gemini-byok  --provider gemini-api  --model gemini-2.5-pro --roles any --priority 10
orbiter pool set-key gemini-byok "<TU_GEMINI_API_KEY>"
orbiter pool test

# Lanza un enjambre paralelo en worktrees aislados
orbiter swarm examples/swarm.toml --worktrees
```

## Extensión de Chrome / Edge (Manifest V3)
1. Descarga `orbiter-harness-extension-v0.6.0.zip` desde Releases (o usa la carpeta `extension/`).
2. Abre `chrome://extensions`, activa el **Modo de desarrollador** y cárgala descomprimida.
3. Haz clic en el icono de **Orbiter Harness** para abrir el Side Panel — se conecta automáticamente al servidor en segundo plano (`http://127.0.0.1:4747`).

## Ecosistema Orbiter
- [**Orbiter**](https://github.com/ZeroSkere/orbiter) — Motor nativo en Rust de ultra baja latencia para computer-use (control del SO, ventanas, árbol UI y pantalla).
- [**Orbiter Harness**](https://github.com/ZeroSkere/orbiter-harness) — Agente de código autónomo en CLI, bucles persistentes con verificación, harness multi-suscripción y extensión de Chrome.

## Licencia
MIT — consulta [LICENSE](LICENSE).
