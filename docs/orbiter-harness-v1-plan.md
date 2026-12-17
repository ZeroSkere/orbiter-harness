# Plan de Implementación Adaptado — Orbiter Harness v1.0

Adaptación de [orbiter-v1-plan.md](orbiter-v1-plan.md) a la estructura real de **`orbiter-harness` (v0.4.0)**:
- **Backend Rust (`src/`)**: Axum + SSE, `tao` + `wry` WebView2 (con navegador Chromium hijo nativo), `SubscriptionPool` multi-cuenta, `git worktree` swarm + gates, `browser_bridge.rs`, y servidor MCP Stdio (`8` herramientas).
- **Frontend (`frontend/`)**: React 19 + TypeScript + Tailwind CSS v4 + Lucide (`#0A0A0C` / `#121215` / `border-white/10`), compilado en bundle único embebido en Rust.
- **Extensión Chrome (`extension/`)**: Manifest V3 con Side Panel, Service Worker y puente HTTP con `127.0.0.1:4747`.

---

## Arquitectura Objetivo — Orbiter Harness v1.0

```mermaid
flowchart TB
    subgraph UX["Superficies de Usuario"]
        APP["App Nativa Rust (tao + wry WebView2)<br/>React 19 + Tailwind v4 + Chromium Hijo + Ctrl+K"]
        EXT["Extensión Chrome MV3 (extension/)<br/>Side Panel + Voz + DOM Set-of-Marks [1..N]"]
        BAR["Orbiter Command Bar (orbiter-harness bar)<br/>Voz + Texto rápido"]
        MCPCLI["Agentes MCP / CLI<br/>Antigravity · Codex · OpenCode"]
    end

    subgraph CORE["Motor Nativo Rust (orbiter-harness)"]
        API["Axum REST + SSE + Native Messaging Host"]
        POOL["Multi-Subscription Pool & Failover Router"]
        ORCH["Worktree Swarm + Verification Gates"]
        BR["Browser Bridge + DOM Map [1..N]"]
        SYS["System Context (src/sysctx.rs)<br/>Entorno · Apps · Monitores · Orbiter CUA"]
    end

    subgraph PLAT["Capa Multiplataforma (src/platform/)"]
        WIN["Windows (CredMan · Win32 · PowerShell)"]
        UNIX["macOS / Linux (Keychain/Env · Shell · CI Matrix)"]
    end

    APP <--> API
    EXT <--> API
    BAR <--> API
    MCPCLI <--> API
    API --> POOL
    API --> ORCH
    API --> BR
    API --> SYS
    SYS --> PLAT
    POOL --> PLAT
```

---

## Fase 1 — Extensión Chrome MV3 (`extension/`) Avanzada + Empaquetado Chrome Web Store

Evoluciona la carpeta existente **`extension/`** (sin duplicar a `chrome-extension/`):

1. **Content Script DOM + Set-of-Marks (`extension/content/orbiter-dom.js`)**:
   - Extracción ligera de elementos interactivos (`button`, `a`, `input`, `select`, `textarea`, `[role="button"]`) con etiquetas visuales `[1]..[N]` renderizadas en lotes con `requestAnimationFrame` (sin bloquear el hilo principal).
   - Comandos `dom_map`, `dom_click` (por índice `[N]` o selector), `dom_type` y `highlight` con borde naranja sutil `#F97316` y toast discreto de confirmación.
   - **Redacción estricta de privacidad**: nunca lee ni expone valores de `input[type="password"]` o campos sensibles.
2. **Side Panel v1 (`extension/sidepanel/`) con Voz + Estética `#0A0A0C`**:
   - Alinear el Side Panel al diseño Claude/Cursor/Linear de `frontend/` (`#0A0A0C`, `#121215`, `border-white/10`, Inter + JetBrains Mono).
   - **Botón de micrófono (Web Speech API)** para dictar instrucciones por voz directo al harness multi-suscripción + botón de paro de emergencia (**Stop**).
3. **Chrome Native Messaging Host (`src/native_host.rs` + `orbiter-harness native-host`)**:
   - Soporte de protocolo Native Messaging (mensajes JSON con prefijo de longitud `u32` LE por stdin/stdout) + comando `orbiter-harness install-native-host` para registrar el manifiesto en Windows/macOS/Linux, coexistiendo con el puente HTTP `127.0.0.1:4747`.
4. **Pack Chrome Web Store**:
   - `extension/CHROMEWEBSTORE.md` (ficha de tienda, justificación de cada permiso MV3, declaración de privacidad).
   - `docs/privacy-policy.html` (política pública lista para GitHub Pages).
   - `scripts/pack-extension.ps1` para generar `dist/orbiter-harness-extension-v1.0.0.zip` limpio.

---

## Fase 2 — Voz + Texto (Command Palette `Ctrl+K` y `orbiter-harness bar`)

1. **Command Palette flotante (`Ctrl+K`) + Micrófono en `frontend/`**:
   - Paleta de comandos estilo Linear/Raycast sobre la app nativa (`src/components/CommandPalette.tsx`): crear chat, cambiar suscripción/modelo, abrir pestaña Browser, ejecutar `/compact`, lanzar worker en worktree o dictar por voz (Web Speech API).
2. **Modo Barra Rápida (`orbiter-harness bar`)**:
   - Subcomando CLI que abre una ventana flotante compacta (`tao` + `wry`, ~640×120 px, sin bordes pesados) conectada al mismo motor para enviar instrucciones rápidas por texto o voz desde cualquier pantalla.
3. **Aceleración del Harness**:
   - Lectura incremental/rápida de `transcript.jsonl` y health-checks paralelos cacheados en el pool.

---

## Fase 3 — Comprensión del Sistema Operativo (`src/sysctx.rs`) + Fusión DOM/OS

1. **Nuevo módulo `src/sysctx.rs` + herramienta MCP `system_context` + `GET /api/system/context`**:
   - Topología de monitores/DPI en Windows (Win32 `EnumDisplayMonitors`), estado de `git`, `gh`, `agy`, `codex`, `claude`, `orbiter.exe` (CUA).
   - Catálogo rápido en caché de accesos directos/apps instaladas del usuario (`Desktop` + `Start Menu\Programs`) para resolver nombres naturales (*"abre SSMS"*, *"abre iVMS"*) sin adivinar rutas.
   - Rutas estándar del entorno y arquitectura del SO (solo lectura, sin leer contraseñas ni archivos privados).
2. **Fusión DOM + OS en MCP**:
   - Nueva herramienta MCP `browser_dom_map` (además de `browser_read` y `browser_act`) que solicita a `extension/` el mapa interactivo `[1]..[N]` y permite hacer clic/escribir por índice o selector con 100% precisión.

---

## Fase 4 — Portabilidad Multiplataforma (macOS y Linux)

1. **Capa `src/platform/` (`mod.rs`, `windows.rs`, `unix.rs`)**:
   - Unificar bajo traits/funciones limpias: lanzamiento de terminal aislado para `Sign In` multi-cuenta (`powershell` en Windows, `osascript`/Terminal en macOS, `x-terminal-emulator`/`gnome-terminal` en Linux), almacenamiento de credenciales (`CredWriteW` en Windows, `security` Keychain / env en macOS/Linux) y registro de Native Messaging Host.
2. **Instaladores y CI Matrix**:
   - Crear `install.sh` para macOS y Linux junto a `install.ps1`.
   - Actualizar `docs/ci.yml.example` con matrix build (`windows-latest`, `macos-14`, `ubuntu-latest`) y tests automatizados.

---

## Plan de Verificación

1. **Fase 1**: `extension/` carga en `chrome://extensions` con 0 errores; `dom_map` + `dom_click` + voz en Side Panel + `pack-extension.ps1` generan `.zip` válido.
2. **Fase 2**: `Ctrl+K` Command Palette + dictado de voz en app + `orbiter-harness bar` probado en vivo.
3. **Fase 3**: Tests unitarios + `orbiter-harness mcp` probando `system_context` y `browser_dom_map`.
4. **Fase 4**: `cargo test --offline`, `cargo build --release --offline`, `npm run build` en `frontend/`, y commit + push a `ZeroSkere/orbiter-harness`.
