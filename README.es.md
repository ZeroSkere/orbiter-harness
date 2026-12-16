<p align="center">
  <img src="assets/orbiter-harness-banner-es.jpg" alt="Orbiter Harness — Orquestador de Agentes Multi-Suscripción 100% en Rust para Antigravity" width="760">
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue.svg" alt="Licencia: MIT"></a>
  <img src="https://img.shields.io/badge/Rust-nativo%203.5%20MB-F97316?logo=rust&logoColor=white" alt="Rust 3.5 MB">
  <img src="https://img.shields.io/badge/Desktop-WebView2%20(Cero%20Electron)-111827" alt="WebView2 Nativo">
  <img src="https://img.shields.io/badge/MCP-Stdio%20JSON--RPC%202.0-111827" alt="MCP Stdio">
</p>

<p align="center">
  <b>Orquestador de agentes y harness multi-suscripción 100% en Rust — diseñado y optimizado para Google Antigravity, y también compatible con Codex CLI, Claude Code y OpenCode.</b>
</p>

<p align="center">
  <a href="README.md">English</a> · <b>Español</b>
</p>

Inspirado en [**Orbiter**](https://github.com/ZeroSkere/orbiter) (motor nativo de computer-use en Rust ultraligero para Antigravity), **Orbiter Harness** aplica la misma ingeniería sin bloat a la **orquestación paralela de agentes**: un único binario compilado en Rust de **~3.5 MB** que incluye **CLI**, **app de escritorio nativa (`tao` + `wry` WebView2)** y **servidor MCP Stdio** — añadiendo capacidades que la app estándar de Antigravity no tiene.

## Qué añade Orbiter Harness frente a la app estándar de Antigravity

| Capacidad | App estándar de Antigravity | **Orbiter Harness (Rust)** |
| :--- | :---: | :---: |
| **Pool Multi-Suscripción Simultáneo** | 1 cuenta activa por sesión | Combina múltiples perfiles oficiales de `agy` (Personal Ultra + Workspace Team + GCP PAYG), `ConversationService` local de Antigravity, claves BYOK (Gemini/OpenAI/Anthropic), Ollama, Codex CLI, Claude Code y OpenCode |
| **Failover Automático por Cuota / 429** | Se detiene al alcanzar el límite | Temporizador de cooldown automático + cambio inmediato a la siguiente suscripción sana |
| **Enrutamiento por Rol y Balanceo** | Cambio manual de modelo | Enruta tareas de `planner`, `coder` y `reviewer` a suscripciones dedicadas, o reparte carga con `least-loaded` / `round-robin` |
| **Swarms en `git worktree` Aislados** | Gestión manual del repo | Lanza workers en paralelo en ramas aisladas `.orbiter-worktrees/*` con visor de diff, merge en 1 clic y limpieza |
| **Verification Gates Deterministas** | Solo verificación por prompt | Ejecuta gates reales (`cargo test`, `npm test`, linters) con bucle acotado de auto-reparación si fallan |
| **Huella Nativa Cero Electron** | Electron (~500+ MB RAM) | Binario 100% Rust (~3.5 MB) + WebView2 nativo (~35 MB RAM), HTML/CSS/JS vanilla embebido al compilar |
| **Interfaz Limpia y Anti-Slop** | — | Diseñada con **Modern Web Guidance**: `color-scheme` + `light-dark()`, `<dialog closedby="any">`, Popover API, `@starting-style` y tablas responsivas con `@container` |
| **Detección Nativa de Orbiter CUA** | Herramienta separada | Detecta automáticamente `orbiter.exe` para flujos híbridos de código + automatización de escritorio |

> **Solo autenticación oficial:** Los perfiles multi-suscripción utilizan directorios aislados oficiales de CLI (`~/.orbiter-harness/profiles/<nombre>`), el `ConversationService` local documentado de Antigravity y claves API guardadas de forma segura en el Administrador de Credenciales de Windows mediante Win32 `CredWriteW`/`CredReadW` (nunca en texto plano en `config.toml`).

## Inicio Rápido

### Compilar desde el Código Fuente (Rust)

```powershell
git clone https://github.com/ZeroSkere/orbiter-harness.git
cd orbiter-harness
cargo build --release --locked
```

### Abrir la App Nativa de Escritorio en Rust

```powershell
orbiter-harness app
```

*(O ejecuta `orbiter-harness web --open` para abrir la misma interfaz en tu navegador en `http://127.0.0.1:4747`.)*

### Configurar Múltiples Suscripciones a la Vez

```powershell
# 1. Añadir perfiles aislados de Antigravity CLI (Personal Ultra + Workspace Team)
orbiter-harness pool add agy-personal --provider agy-profile --model pro --roles planner,coder --priority 1
orbiter-harness pool add agy-work     --provider agy-profile --model flash --roles coder,reviewer --priority 2

# 2. Añadir respaldo Gemini API BYOK (clave guardada en Windows Credential Manager)
orbiter-harness pool add gemini-byok  --provider gemini-api --model gemini-2.5-pro --roles any --priority 10
orbiter-harness pool set-key gemini-byok "<TU_GEMINI_API_KEY>"

# 3. Añadir OpenAI / OpenRouter / Ollama local o agentes CLI (codex / claude / opencode)
orbiter-harness pool add codex-cli    --provider cli-agent --command codex --roles coder --priority 5

# 4. Comprobar salud y latencia de todas las suscripciones en paralelo
orbiter-harness pool test
```

### Ejecutar Tareas Individuales o Swarms Paralelos en Worktrees

```powershell
# Ejecutar una tarea en Antigravity (Gemini 4 Neon / nivel pro)
orbiter-harness run "Audita el middleware de auth y añade pruebas de regresión" --role planner --model pro --worktree --recipe rust-verify

# Lanzar un swarm paralelo usando todas las suscripciones activas en git worktrees aislados
orbiter-harness swarm examples/swarm.toml --worktrees

# Inspeccionar, fusionar y limpiar worktrees
orbiter-harness worktree list
orbiter-harness worktree merge orbiter/a1b2c3d4-add-unit-tests
```

## Herramientas MCP (6 Herramientas Compactas para Antigravity)

Copia `antigravity-plugin/` y `orbiter-harness.exe` en `~/.gemini/config/plugins/orbiter-harness/` (o ejecuta `install.ps1` cuando publiques un release) para exponer:

- `pool_status` — Inspecciona todas las suscripciones, carga activa, cooldowns y estrategia de enrutamiento.
- `spawn_task` — Despacha una tarea mediante el router multi-suscripción con failover (con `use_worktree` y `recipe` opcionales).
- `spawn_swarm` — Lanza N tareas en paralelo entre todas las suscripciones sanas en ramas `git worktree` aisladas.
- `task_status` — Consulta estado en vivo, telemetría de tokens, resultado de gates y salida.
- `worktree_diff` — Inspecciona el `git diff` de una rama aislada antes de fusionar.
- `abort_run` — Detiene un worker específico o dispara el freno de emergencia global.
- `browser_read` — Lee el estado de la pestaña activa de Chromium (URL, título, selección y texto visible) desde la extensión de Orbiter Harness.
- `browser_act` — Envía acciones en vivo (`navigate`, `read_page`, `click`, `type`, `scroll`, `screenshot`) a la extensión conectada.

## Navegador Integrado Chromium y Extensión de Chrome (Manifest V3)

Orbiter Harness incluye una pestaña **Browser** integrada dentro de la app nativa WebView2 y una **Extensión de Chrome/Edge Manifest V3 (`extension/`)** con **Side Panel** nativo (al estilo de la extensión de Claude):

1. Inicia `orbiter-harness app` (o `orbiter-harness web`).
2. Abre `chrome://extensions` (o `edge://extensions`), activa el **Modo de desarrollador**, haz clic en **Cargar descomprimida** y selecciona la carpeta `extension/`.
3. Haz clic en el icono de **Orbiter Harness** para abrir el Side Panel junto a cualquier web, adjuntar contenido/capturas al chat multi-suscripción o permitir que los agentes controlen la pestaña mediante `browser_read` / `browser_act`.

## Referencia CLI

```powershell
orbiter-harness app                # Abre la app nativa de escritorio en Rust (WebView2)
orbiter-harness web --port 4747    # Sirve la interfaz web y stream SSE en local
orbiter-harness doctor             # Verifica Antigravity LS, Orbiter CUA, git y suscripciones
orbiter-harness pool list / test   # Lista o verifica todas las suscripciones en paralelo
orbiter-harness run "<prompt>"     # Ejecuta una tarea con failover y worktree/gate opcional
orbiter-harness swarm <file.toml>  # Ejecuta tareas en paralelo en git worktrees aislados
orbiter-harness worktree list      # Lista, inspecciona diff, fusiona o elimina worktrees
orbiter-harness mcp                # Inicia el servidor MCP Stdio (JSON-RPC 2.0)
```

## Licencia

MIT — ver [LICENSE](LICENSE).
