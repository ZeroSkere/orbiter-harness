# Chrome Web Store Submission Sheet — Orbiter Harness

## Store Listing
- **Name:** Orbiter Harness — Antigravity Side Panel
- **Short Summary (≤132 chars):** Connect Chrome directly to your local Rust Orbiter Harness for multi-subscription Antigravity chat, voice input, and Set-of-Marks DOM mapping.
- **Category:** Developer Tools
- **Language:** English (with Spanish support)
- **Homepage URL:** https://github.com/ZeroSkere/orbiter-harness
- **Privacy Policy URL:** https://zeroskere.github.io/orbiter-harness/privacy-policy.html

## Description
Orbiter Harness bridges your Chromium browser with your local 100% Rust **Orbiter Harness** desktop & CLI orchestrator (`127.0.0.1:4747` or Chrome Native Messaging).

- **Native Side Panel Chat:** Talk to Gemini 4 Neon, Gemini 4 Hydrogen, or any linked subscription directly beside any webpage.
- **1-Click Page Context & Screenshots:** Attach the active tab's title, URL, selection, visible text, or screenshot straight into your agent prompt.
- **Set-of-Marks DOM Mapping (`[1]..[N]`):** Map interactive page controls with visual orange badges for precise agent clicking and typing — with strict automatic redaction of `input[type="password"]` and credit-card fields.
- **Voice Dictation:** Built-in Web Speech API microphone trigger inside the Side Panel.
- **100% Local-First:** All communication stays on your machine (`127.0.0.1` / Native Messaging). Zero third-party analytics or remote tracking.

## Permission Justifications (for CWS Review)
- `sidePanel`: Renders the Orbiter Harness chat and tab-context interface in Chrome's native Side Panel.
- `tabs`: Reads the active tab's `title` and `url`, navigates on explicit user/agent commands, and captures visible tab screenshots when requested.
- `scripting`: Injects `content/orbiter-dom.js` on demand to extract visible page text, render Set-of-Marks `[1..N]` badges, and execute user-requested DOM click/type actions (while strictly redacting password fields).
- `storage`: Persists the local harness endpoint URL (`http://127.0.0.1:4747`) across Service Worker restarts.
- `alarms`: Periodically polls the local harness bridge for queued user/agent browser commands without keeping a persistent background page alive.
- `nativeMessaging` (optional): Allows direct stdio communication with the local `orbiter-harness native-host` binary without using localhost HTTP.
- `host_permissions` (`http://127.0.0.1/*`, `http://localhost/*`, `<all_urls>`): Required to communicate with the local Rust harness and inspect/act on the active webpage from the Side Panel (since `activeTab` is not granted from Side Panel clicks).

## Packaging
Run from the repository root:
```powershell
.\scripts\pack-extension.ps1
```
Upload the generated `dist\orbiter-harness-extension-v0.5.0.zip` in the Chrome Web Store Developer Dashboard.
