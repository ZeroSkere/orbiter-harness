# Plan de Implementación — Orbiter v1.0 (Extensión Chrome + Voz/Texto Skydive + Comprensión OS + macOS/Linux)

Este plan organiza las 4 grandes iniciativas solicitadas en fases independientes y verificables, diseñadas para ejecutarse en secuencia o en **carriles paralelos (`git worktree` en modo turbo)** sin romper la estabilidad actual de `orbiter v0.6.1`.

---

## Arquitectura General Objetivo

```mermaid
flowchart TB
    subgraph UX["Interfaz de Usuario"]
        EXT["Extensión Chrome (MV3)<br/>Side Panel + DOM Bridge + Voz"]
        BAR["Orbiter Command Bar<br/>Voz + Texto tipo Skydive (Alt+Space)"]
        AGENTS["Agentes MCP<br/>Antigravity · Codex · OpenCode"]
    end

    subgraph CORE["Motor Nativo Rust (orbiter)"]
        MCP["MCP Server + Local Native Host / WS"]
        SYS["System Context & OS Intelligence<br/>Monitores · Apps · UIA v2 · Entorno"]
        FAST["Fast Pipeline<br/>DXGI Delta · Caché UIA · Batching"]
    end

    subgraph OS["Backends Multiplataforma (Traits)"]
        WIN["Windows (DXGI · Win32 · UIA · UAC)"]
        MAC["macOS (ScreenCaptureKit · CGEvent · AXUIElement)"]
        LIN["Linux (X11/PipeWire · XTest/Portal · AT-SPI2)"]
    end

    EXT <--> MCP
    BAR <--> MCP
    AGENTS <--> MCP
    MCP --> SYS
    MCP --> FAST
    SYS --> OS
    FAST --> OS
```

---

## Fase 1 — Extensión de Chrome de Orbiter (Manifest V3) y Publicación en Chrome Web Store

### Objetivo
Crear una extensión oficial de **Orbiter** en `chrome-extension/` (Manifest V3) que conecte el navegador con el motor local de Orbiter para lectura/control ultra-preciso del DOM, barra lateral interactiva con voz/texto, y dejarla lista y subida a revisión en tu cuenta de Chrome Web Store.

### Componentes nuevos (`chrome-extension/`)
- **`manifest.json` (MV3 estricto):**
  - `side_panel`: `sidepanel/panel.html` abierto con `chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true })` (sin `default_popup` conflictivo).
  - `permissions` mínimos y justificables: `sidePanel`, `tabs`, `scripting`, `storage`, `nativeMessaging` (sin `<all_urls>` obligatorio si usamos `optional_host_permissions` o permiso explícito por sitio para acelerar la revisión de CWS).
  - `icons`: archivos PNG reales en `16×16`, `48×48` y `128×128` generados a partir del branding oficial de Orbiter (`assets/orbiter-banner.jpg`).
- **`background/service-worker.js`:**
  - Sin estado en variables globales (todo persistido en `chrome.storage.session` / `chrome.storage.local`).
  - Puente con `orbiter.exe` mediante **Chrome Native Messaging** (`orbiter native-host`) — comunicación directa sin abrir puertos de red inseguros.
  - Despacho de comandos DOM (`dom_map`, `dom_click`, `dom_type`, `dom_extract`, `highlight`) hacia el content script de la pestaña activa.
- **`content/orbiter-dom.js`:**
  - Extracción ligera del árbol interactivo DOM + etiquetas visuales Set-of-Marks (`[1]..[N]`) usando `requestAnimationFrame` en lotes para no bloquear el hilo principal.
  - Borde naranja sutil y toast de confirmación cuando Orbiter actúa sobre la pestaña.
  - Redacción automática de campos `input[type="password"]`.
- **`sidepanel/panel.html`, `panel.js`, `panel.css`:**
  - Panel lateral estilo Antigravity/Orbiter: estado de conexión con `orbiter.exe`, campo de **texto + botón de micrófono (voz)**, historial de acciones en vivo y botón de paro de emergencia (`Stop / Esc ×2`).
- **Cumplimiento y subida a Chrome Web Store:**
  - **`chrome-extension/CHROMEWEBSTORE.md`:** ficha completa lista para copiar/pegar en el Developer Dashboard (descripción orientada a beneficios del usuario, justificación individual de cada permiso, declaración de datos/privacidad).
  - **Política de privacidad pública:** `docs/privacy-policy.html` (servida vía GitHub Pages en `ZeroSkere/orbiter`).
  - **Activos de tienda:** capturas `1280×800`, promo tile `440×280`, ícono `128×128`.
  - **Empaquetado `.zip` limpio** (excluyendo `.git/`, `CHROMEWEBSTORE.md`, archivos temporales) + guía/asistencia interactiva en el **Chrome Web Store Developer Dashboard** para subir el `.zip` y enviarlo a revisión con tu cuenta.

> [!IMPORTANT]
> **Registro de cuenta Chrome Web Store:** Para subir a revisión se requiere tener una cuenta de desarrollador en Chrome Web Store (pago único de \$5 USD de Google). En el paso de envío final en el dashboard, tú confirmarás el botón de **Submit for review** con tu sesión.

---

## Fase 2 — Instrucciones por Voz y Texto tipo Skydive + Aceleración Extrema

### Objetivo
Que puedas invocar a Orbiter en cualquier momento con una barra flotante rápida (texto o voz, estilo OpenAI Skydive / Spotlight) y reducir aún más la latencia end-to-end.

### Cambios propuestos
- **Orbiter Command Bar (`src/bar/mod.rs` + `orbiter bar`):**
  - Hotkey global configurable (`Alt+Space` o `Ctrl+Shift+Space`) que muestra una barra flotante nativa centrada (sin Electron, <5 ms de apertura).
  - **Modo Texto:** escribes la instrucción (ej. *"abre SSMS y busca ganadores de enero"*) y `Enter` la envía al backend configurado.
  - **Modo Voz (Push-to-Talk o Toggle):**
    - Captura de audio del micrófono en baja latencia (WASAPI en Windows / Web Speech API desde la extensión Chrome).
    - Transcripción rápida configurable: **Gemini API (audio directo)**, **Web Speech API (gratis en Chrome)** o **Whisper local opcional** (100% offline).
  - **Despacho inteligente:** puede enviar la instrucción directamente a **Antigravity** (vía nueva conversación / chat activo), a un modelo Gemini configurado (`GEMINI_API_KEY`) usando las herramientas de Orbiter en bucle autónomo, o a la extensión de Chrome.
- **Optimizaciones de velocidad (`src/capture/mod.rs`, `src/uia/mod.rs`, `src/mcp/mod.rs`):**
  - **DXGI Frame Cache + Dirty-Rect:** evitar recodificar JPEG si el framebuffer no cambió (`<2 ms` cuando no hay cambios; objetivo `<18 ms` total en captura activa).
  - **Caché de `ui_map` invalidado por cambio de ventana/hash:** búsquedas repetidas de controles en `<2 ms` sin volver a recorrer el árbol COM.
  - **Acciones directas por UIA (`InvokePattern` / `ValuePattern`):** en `act`, permitir ejecutar botones/inputs por `element_id` directamente vía UIA cuando sea seguro y más rápido que mover el cursor (con fallback automático a `SendInput`).

---

## Fase 3 — Mayor Comprensión del Sistema Operativo Windows y Entorno del Usuario

### Objetivo
Dar a Orbiter contexto real del SO y del entorno para que no navegue "a ciegas" por píxeles cuando el SO ya sabe exactamente qué hay abierto, instalado o enfocado.

### Cambios propuestos
- **Nueva herramienta MCP `system_context` (`src/sysctx/mod.rs`):**
  - **Topología multimonitor real:** lista de todos los monitores, resoluciones físicas/lógicas, DPI por monitor, áreas de trabajo y en qué monitor está cada ventana.
  - **Catálogo de apps y accesos directos del usuario:** escaneo rápido en caché de `%USERPROFILE%\Desktop`, Menú Inicio (`Start Menu\Programs`) y ejecutables comunes en `PATH` → permite resolver nombres naturales (*"abre iVMS"*, *"abre SSMS"*, *"abre Excel"*) sin adivinar rutas.
  - **Estado del entorno (solo lectura, respetando privacidad):** idioma/distribución de teclado activa, uso básico de CPU/RAM de la app controlada, estado de elevación UAC, rutas estándar (`Desktop`, `Documents`, `Downloads`), y ventanas abiertas agrupadas por monitor.
- **UIA v2 enriquecido (`src/uia/mod.rs`):**
  - Incluir estado semántico en `ui_map`: `enabled`, `focused`, `selected`, `checked`, `value` (con **redacción estricta** de `IsPassword` y campos sensibles).
  - Soporte de `scroll_into_view` y lectura de tablas/grids (clave para SSMS, Excel y sistemas administrativos).
- **Fusión DOM + OS:** cuando la ventana activa es Chrome con la extensión de Orbiter conectada, `ui_map` / `observe` puede combinar controles del navegador con el árbol DOM real para 100% precisión en apps web complejas.

---

## Fase 4 — Portabilidad Multiplataforma (macOS y Linux)

### Objetivo
Que `orbiter` compile y funcione de forma nativa en **Windows**, **macOS** (Apple Silicon + Intel) y **Linux** (X11 y Wayland) manteniendo el binario ligero en Rust.

### Refactorización arquitectónica (`src/platform/`)
Extraer los módulos actuales de Windows detrás de traits multiplataforma:
- `src/platform/mod.rs` — traits: `CaptureBackend`, `InputBackend`, `WindowBackend`, `AccessibilityBackend`, `OverlayBackend`.
- `src/platform/windows/` — implementación actual (DXGI/GDI, Win32 `SendInput`, UIA, Layered Overlay, UAC helper).
- `src/platform/macos/`:
  - **Captura:** `ScreenCaptureKit` / `CGDisplayCreateImage`.
  - **Input y ventanas:** `CGEvent` + Accessibility API (`AXUIElement`) para mover/dividir ventanas y leer árbol de controles.
  - **Overlay:** `NSPanel` transparente click-through con borde naranja y HUD.
  - **`orbiter doctor`:** verifica permisos de *Screen Recording* y *Accessibility* y abre Ajustes del Sistema si faltan.
- `src/platform/linux/`:
  - **Captura:** XShm/X11 (`x11rb`) y `xdg-desktop-portal` ScreenCast / PipeWire en Wayland.
  - **Input:** `XTest` (X11) y `xdg-desktop-portal` RemoteDesktop / `uinput` (Wayland).
  - **Accesibilidad (`ui_map`):** **AT-SPI2** vía D-Bus (`zbus`).
  - **Ventanas:** EWMH en X11 + soporte de compositores Wayland (GNOME/KDE/Sway/Hyprland).
- **Instaladores y CI/CD Multiplataforma:**
  - `install.sh` para macOS y Linux (descarga binario precompilado y configura Antigravity, Codex CLI y OpenCode).
  - `bin/install.mjs` actualizado para detectar `win32` / `darwin` / `linux` + `x64` / `arm64`.
  - `.github/workflows/release.yml` (o guía para habilitar `workflow` scope) con matrix build en GitHub Actions (`windows-latest`, `macos-14`, `macos-13`, `ubuntu-latest`).

---

## Plan de Verificación

1. **Fase 1 (Extensión Chrome + CWS):**
   - Carga sin errores en `chrome://extensions` (Modo Desarrollador, MV3, 0 errores en Service Worker).
   - Prueba end-to-end del Side Panel, DOM map, voz/texto y Native Messaging con `orbiter.exe`.
   - Validación contra el checklist completo de Chrome Web Store (permisos, política de privacidad, capturas `1280×800`, `.zip` limpio) y subida al Developer Dashboard.
2. **Fase 2 (Voz/Texto + Velocidad):**
   - Benchmark antes/después con `orbiter bench --runs 20` verificando reducción de latencia en captura y `ui_map`.
   - Prueba en vivo de la Command Bar con texto y voz ejecutando tareas reales en Windows.
3. **Fase 3 (Comprensión OS):**
   - Tests unitarios + prueba real de `system_context` (multimonitor, resolución de accesos directos como SSMS/iVMS, lectura enriquecida de UIA v2 sin filtrar contraseñas).
4. **Fase 4 (macOS y Linux):**
   - `cargo check` / `cargo test` en Windows y compilación cruzada / CI en GitHub Actions para `macos-arm64`, `macos-x64` y `linux-x64`.

---

## Decisiones a Confirmar Antes de Empezar

1. **Orden / Modo de ejecución:** ¿Quieres que ejecutemos **Fase 1 (Extensión Chrome + CWS)** primero y luego Fases 2–4, o que lancemos **agentes en paralelo (`git worktree` en modo turbo)** trabajando simultáneamente en Extensión Chrome, Voz/Velocidad + Comprensión OS, y Refactor macOS/Linux?
2. **Motor de voz preferido:** Para las instrucciones por voz en escritorio, ¿prefieres **(A) Gemini API / Web Speech API** (liviano, binario ~2 MB, requiere internet), **(B) Whisper local** (100% offline, descarga modelo ~75–150 MB), o **(C) Híbrido** (Web Speech/Gemini por defecto + Whisper opcional)?
3. **Cuenta de Chrome Web Store:** ¿Ya tienes activa tu cuenta de desarrollador en el Chrome Web Store Developer Dashboard para subir el `.zip` al terminar la Fase 1?
