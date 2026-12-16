// Orbiter Harness v0.2 — Antigravity-style Multi-Subscription Chat & Orchestrator UI

const state = {
  view: "chat",
  auxTab: "quota",
  chats: [],
  activeChatId: null,
  agyConvs: [],
  runs: [],
  subs: [],
  worktrees: [],
  recipes: [],
  events: [],
  sessionQuota: {},
  browser: null,
  filter: "",
  lastEscAt: 0,
};

const $ = (sel) => document.querySelector(sel);
const $$ = (sel) => Array.from(document.querySelectorAll(sel));

async function api(path, opts = {}) {
  const res = await fetch(path, {
    headers: { "Content-Type": "application/json" },
    ...opts,
  });
  if (!res.ok) {
    const txt = await res.text();
    throw new Error(txt || `HTTP ${res.status}`);
  }
  return res.json();
}

function escapeHtml(str) {
  return String(str ?? "")
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");
}

function renderMarkdown(md) {
  let html = escapeHtml(md || "");
  // Fenced code blocks
  html = html.replace(/```(\w*)\n([\s\S]*?)```/g, (_, _lang, code) => `<pre><code>${code}</code></pre>`);
  // Inline code
  html = html.replace(/`([^`\n]+)`/g, "<code>$1</code>");
  // Bold
  html = html.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
  // Line breaks into paragraphs
  return html
    .split(/\n{2,}/)
    .map((block) => (block.startsWith("<pre>") ? block : `<p>${block.replaceAll("\n", "<br>")}</p>`))
    .join("");
}

function statusPill(status) {
  const s = escapeHtml(status || "none");
  return `<span class="status-pill" data-status="${s}"><span class="status-dot"></span>${s}</span>`;
}

// Theme controls following Modern Web Guidance (dark-mode-toggle)
function initThemeControls() {
  const meta = document.querySelector('meta[name="color-scheme"]');
  const apply = (mode) => {
    try {
      if (mode === "system") {
        localStorage.removeItem("color-scheme");
        meta.content = "light dark";
      } else {
        localStorage.setItem("color-scheme", mode);
        meta.content = mode;
      }
    } catch {
      meta.content = mode === "system" ? "light dark" : mode;
    }
    syncButtons();
  };
  const syncButtons = () => {
    const stored = (() => {
      try { return localStorage.getItem("color-scheme") || "system"; } catch { return "system"; }
    })();
    $$("[data-theme]").forEach((btn) =>
      btn.setAttribute("aria-pressed", String(btn.dataset.theme === stored))
    );
  };
  $$("[data-theme]").forEach((btn) =>
    btn.addEventListener("click", () => apply(btn.dataset.theme))
  );
  window.addEventListener("storage", (e) => {
    if (e.key === "color-scheme") {
      meta.content = e.newValue ?? "light dark";
      syncButtons();
    }
  });
  syncButtons();
}

function initDialogFallbacks() {
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    $$("dialog[closedby='any']").forEach((dialog) => {
      dialog.addEventListener("click", (event) => {
        if (event.target !== dialog) return;
        const r = dialog.getBoundingClientRect();
        const inside = r.top <= event.clientY && event.clientY <= r.top + r.height &&
                       r.left <= event.clientX && event.clientX <= r.left + r.width;
        if (!inside) dialog.close();
      });
    });
  }
  $$("[data-close-dialog]").forEach((btn) =>
    btn.addEventListener("click", () => btn.closest("dialog")?.close())
  );
}

function switchView(view) {
  state.view = view;
  $$(".mode-tab").forEach((b) =>
    b.setAttribute("aria-selected", String(b.dataset.view === view))
  );
  $$("[data-view-panel]").forEach((sec) => {
    sec.hidden = sec.dataset.viewPanel !== view;
  });
  updateTopbarTitle();
  if (view === "worktrees") refreshWorktrees();
}

function switchAuxTab(tab) {
  state.auxTab = tab;
  $$(".aux-tab").forEach((b) =>
    b.setAttribute("aria-selected", String(b.dataset.aux === tab))
  );
  $$("[data-aux-panel]").forEach((p) => {
    p.hidden = p.dataset.auxPanel !== tab;
  });
  if (tab === "diff") refreshWorktrees();
}

function activeChat() {
  return state.chats.find((c) => c.id === state.activeChatId) || null;
}

function updateTopbarTitle() {
  const titles = {
    subscriptions: "Linked Subscriptions",
    swarms: "Swarm & Background Runs",
    worktrees: "Isolated Git Worktrees",
  };
  if (state.view === "chat") {
    const c = activeChat();
    $("#topbar-title").textContent = c ? c.title : "New Conversation";
    $("#pill-context").textContent = `ctx ${c ? c.context_pct : 0}%`;
  } else {
    $("#topbar-title").textContent = titles[state.view] || "Orbiter Harness";
  }
}

function renderSidebarChats() {
  const list = $("#chat-list");
  if (!state.chats.length) {
    list.innerHTML = `<div class="muted" style="font-size:11.5px;padding:6px">No conversations yet.</div>`;
  } else {
    list.innerHTML = state.chats
      .map(
        (c) => `
      <div class="chat-item ${c.id === state.activeChatId ? "active" : ""}" data-select-chat="${escapeHtml(c.id)}" role="listitem">
        <span class="chat-item-title">${escapeHtml(c.title)}</span>
        <button class="chat-del" data-del-chat="${escapeHtml(c.id)}" title="Delete chat" aria-label="Delete chat">✕</button>
      </div>`
      )
      .join("");
  }
}

function renderAgyConvs() {
  $("#agy-conv-count").textContent = String(state.agyConvs.length);
  const el = $("#agy-conv-list");
  if (!state.agyConvs.length) {
    el.innerHTML = `<div class="muted" style="font-size:11px;padding:4px 8px">No synced Antigravity sessions.</div>`;
    return;
  }
  el.innerHTML = state.agyConvs
    .slice(0, 8)
    .map((c) => {
      const title = c.annotations?.title || c.state?.summary || c.id?.slice(0, 12) || "Session";
      const running = c.state?.runState === "RUN_STATE_RUNNING";
      return `<div class="agy-conv-item" title="${escapeHtml(c.id || "")}">
        <span>${escapeHtml(title)}</span>
        <span class="mono" style="color:${running ? "var(--accent)" : "var(--muted)"}">${running ? "●" : "·"}</span>
      </div>`;
    })
    .join("");
}

function renderChatMessages() {
  const box = $("#chat-messages");
  const c = activeChat();
  updateTopbarTitle();

  if (!c || !c.messages.length) {
    box.innerHTML = `
      <div class="welcome-canvas">
        <div class="welcome-emblem" aria-hidden="true"></div>
        <h2>Orbiter Harness for Antigravity</h2>
        <p>Chat directly with Gemini 4 Neon, route across multiple linked subscriptions with automatic 429 failover, and run parallel git worktrees with deterministic test gates.</p>
        <div class="starter-grid">
          <button type="button" class="starter-chip" data-starter="Analiza la arquitectura de este repositorio y propón 3 mejoras de alto impacto.">
            <strong>Analyze Repository</strong>
            <span>Inspect codebase with Gemini 4 Neon</span>
          </button>
          <button type="button" class="starter-chip" data-starter="Revisa las pruebas unitarias actuales y sugiere casos límite críticos.">
            <strong>Audit Unit Tests</strong>
            <span>Planner / Reviewer workflow</span>
          </button>
          <button type="button" class="starter-chip" data-open-subs="1">
            <strong>Link Multiple Subscriptions</strong>
            <span>Combine Personal Ultra + Workspace Team + BYOK</span>
          </button>
          <button type="button" class="starter-chip" data-starter="Responde en una línea confirmando el modelo y suscripción activos.">
            <strong>Quick Neon Ping</strong>
            <span>Verify active Antigravity route &amp; latency</span>
          </button>
        </div>
      </div>`;
    return;
  }

  box.innerHTML = c.messages
    .map((m) => {
      if (m.role === "user") {
        return `<article class="msg-row user">
          <div class="msg-bubble">${escapeHtml(m.content)}</div>
        </article>`;
      }
      if (m.role === "system") {
        return `<article class="msg-row system">
          <div class="msg-bubble">${renderMarkdown(m.content)}</div>
        </article>`;
      }
      const isRunning = m.status === "running";
      const tok = (m.tokens_in || 0) + (m.tokens_out || 0);
      const time = m.latency_ms ? `${(m.latency_ms / 1000).toFixed(1)}s` : "";
      return `<article class="msg-row assistant">
        <div class="msg-header">
          <span class="msg-author">Orbiter Agent</span>
          <span class="mono">${escapeHtml(m.subscription || "auto")} · ${escapeHtml(m.model || "")}</span>
          ${statusPill(m.status)}
        </div>
        <div class="msg-bubble md-body">
          ${isRunning ? `<div class="thinking-pulse">Running on ${escapeHtml(m.subscription || "subscription pool")}…</div>` : renderMarkdown(m.content)}
        </div>
        ${
          !isRunning
            ? `<div class="msg-telemetry mono">
                <span>${tok.toLocaleString()} tok</span>
                ${time ? `<span>${time}</span>` : ""}
                ${m.branch ? `<span>branch: ${escapeHtml(m.branch)}</span>` : ""}
                ${m.gate_status && m.gate_status !== "none" ? `<span>gate: ${escapeHtml(m.gate_status)}</span>` : ""}
              </div>`
            : ""
        }
      </article>`;
    })
    .join("");
  box.scrollTop = box.scrollHeight;
}

function renderSubscriptions() {
  $("#nav-subs-count").textContent = String(state.subs.length);

  // Sync composer & modal selects
  for (const selId of ["#composer-sub", "#run-sub-select"]) {
    const sel = $(selId);
    if (!sel) continue;
    const prev = sel.value;
    sel.innerHTML =
      `<option value="">Auto (Multi-Sub Failover)</option>` +
      state.subs
        .filter((s) => s.enabled)
        .map((s) => `<option value="${escapeHtml(s.name)}">${escapeHtml(s.label)} (${escapeHtml(s.provider)})</option>`)
        .join("");
    sel.value = prev;
  }

  // Full subscription cards
  const grid = $("#subs-cards");
  if (!state.subs.length) {
    grid.innerHTML = `<p class="muted">No subscriptions linked yet.</p>`;
  } else {
    grid.innerHTML = state.subs
      .map((s) => {
        const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
        const loadPct = Math.min(100, Math.round((s.active_tasks / Math.max(1, s.max_concurrency)) * 100));
        const canLogin = s.provider === "agy-profile" || s.provider === "cli-agent";
        return `<article class="sub-card">
          <div class="sub-card-top">
            <div>
              <div class="sub-card-title">${escapeHtml(s.label)}</div>
              <div class="sub-card-meta mono">${escapeHtml(s.name)} · ${escapeHtml(s.provider)} · p${s.priority}</div>
            </div>
            ${statusPill(s.status)}
          </div>
          <div class="meter-track"><div class="meter-fill" style="width:${loadPct}%"></div></div>
          <div class="sub-card-stats mono">
            <div><span>MODEL</span>${escapeHtml(s.model)}</div>
            <div><span>LOAD</span>${s.active_tasks}/${s.max_concurrency} · ${s.total_requests} req</div>
            <div><span>TOKENS</span>${tok.toLocaleString()}</div>
          </div>
          <div class="sub-card-meta mono">Roles: ${escapeHtml((s.roles || []).join(", "))}${s.cooldown_remaining_secs ? ` · cooldown ${s.cooldown_remaining_secs}s` : ""}</div>
          <div class="action-group">
            ${canLogin ? `<button class="btn small primary" data-login-sub="${escapeHtml(s.name)}">Sign In</button>` : ""}
            <button class="btn small" data-toggle-sub="${escapeHtml(s.name)}">${s.enabled ? "Disable" : "Enable"}</button>
            <button class="btn small danger" data-delete-sub="${escapeHtml(s.name)}">Remove</button>
          </div>
        </article>`;
      })
      .join("");
  }

  // Right Auxiliary Pane Quota List
  const auxList = $("#aux-subs-list");
  auxList.innerHTML = state.subs
    .map((s) => {
      const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
      const pct = Math.min(100, Math.round((tok / 128000) * 100));
      return `<div class="aux-sub-item">
        <div style="display:flex;justify-content:space-between;align-items:center">
          <strong>${escapeHtml(s.label)}</strong>
          ${statusPill(s.status)}
        </div>
        <div class="meter-track"><div class="meter-fill" style="width:${pct}%"></div></div>
        <div class="mono muted" style="display:flex;justify-content:space-between;font-size:10.5px">
          <span>${escapeHtml(s.model)}</span>
          <span>${tok.toLocaleString()} tok · ${s.total_requests} req</span>
        </div>
      </div>`;
    })
    .join("");
}

function renderRuns() {
  $("#nav-runs-count").textContent = String(state.runs.length);
  const tbody = $("#runs-tbody");
  const q = state.filter.trim().toLowerCase();
  const filtered = state.runs.filter((r) => {
    if (!q) return true;
    return [r.title, r.role, r.subscription, r.model, r.status, r.branch]
      .filter(Boolean)
      .some((v) => String(v).toLowerCase().includes(q));
  });
  if (!filtered.length) {
    tbody.innerHTML = `<tr><td colspan="7" class="empty-row">No background runs yet.</td></tr>`;
    return;
  }
  tbody.innerHTML = filtered
    .map((r) => {
      const tok = (r.tokens_in || 0) + (r.tokens_out || 0);
      const time = r.latency_ms ? `${(r.latency_ms / 1000).toFixed(1)}s` : "—";
      const canAbort = r.status === "running" || r.status === "queued";
      return `<tr>
        <th scope="row">${escapeHtml(r.title)}</th>
        <td data-label="Status">${statusPill(r.status)}</td>
        <td data-label="Subscription" class="mono">${escapeHtml(r.subscription || "auto")}</td>
        <td data-label="Model / Role" class="mono">${escapeHtml(r.model || "-")} · ${escapeHtml(r.role)}</td>
        <td data-label="Branch" class="mono">${escapeHtml(r.branch || "—")}</td>
        <td data-label="Tokens / Time" class="mono">${tok.toLocaleString()} · ${time}</td>
        <td data-label="Actions">
          <div class="action-group">
            <button class="btn small" data-inspect-run="${escapeHtml(r.id)}">Inspect</button>
            ${canAbort ? `<button class="btn small danger" data-abort-run="${escapeHtml(r.id)}">Abort</button>` : ""}
          </div>
        </td>
      </tr>`;
    })
    .join("");
}

function renderWorktrees() {
  $("#nav-wt-count").textContent = String(state.worktrees.length);
  const tbody = $("#wt-tbody");
  const auxWt = $("#aux-wt-list");
  if (!state.worktrees.length) {
    tbody.innerHTML = `<tr><td colspan="4" class="empty-row">No git worktrees detected.</td></tr>`;
    auxWt.innerHTML = `<div class="muted" style="font-size:12px">No active git worktrees.</div>`;
    return;
  }
  tbody.innerHTML = state.worktrees
    .map(
      (w) => `<tr>
      <th scope="row" class="mono">${escapeHtml(w.branch || "(detached)")}</th>
      <td data-label="Head" class="mono">${escapeHtml(w.head)}</td>
      <td data-label="Status" class="mono">${escapeHtml(w.diff_stat || "clean")}</td>
      <td data-label="Actions">
        <div class="action-group">
          <button class="btn small" data-wt-diff="${escapeHtml(w.path)}">Diff</button>
          ${w.is_orbiter ? `<button class="btn small primary" data-wt-merge="${escapeHtml(w.branch)}">Merge</button><button class="btn small danger" data-wt-remove="${escapeHtml(w.path)}" data-wt-branch="${escapeHtml(w.branch)}">Prune</button>` : ""}
        </div>
      </td>
    </tr>`
    )
    .join("");

  auxWt.innerHTML = state.worktrees
    .map(
      (w) => `<div class="aux-sub-item">
      <div class="mono" style="font-weight:600">${escapeHtml(w.branch || "(detached)")}</div>
      <div class="mono muted" style="font-size:10.5px">${escapeHtml(w.diff_stat || "working tree clean")}</div>
      <div><button class="btn small" data-wt-diff="${escapeHtml(w.path)}">View Diff</button></div>
    </div>`
    )
    .join("");
}

function renderRecipes() {
  for (const selId of ["#composer-recipe", "#run-recipe-select"]) {
    const sel = $(selId);
    if (!sel) continue;
    const prev = sel.value;
    sel.innerHTML =
      `<option value="">Gate: none</option>` +
      state.recipes.map((r) => `<option value="${escapeHtml(r.name)}">Gate: ${escapeHtml(r.name)}</option>`).join("");
    sel.value = prev;
  }
}

function renderEvents() {
  const feed = $("#event-feed");
  if (!state.events.length) {
    feed.innerHTML = `<div class="muted">No live events yet.</div>`;
    return;
  }
  feed.innerHTML = state.events
    .slice(0, 40)
    .map((e) => {
      const ts = (e.timestamp || e.created_at || "").slice(11, 19);
      return `<div class="feed-line">
        <div style="display:flex;justify-content:space-between">
          <span class="feed-kind">[${escapeHtml(e.kind)}]</span>
          <span class="muted">${escapeHtml(ts)}</span>
        </div>
        <div>${escapeHtml(e.message)}</div>
      </div>`;
    })
    .join("");
}

function renderBrowserBridge() {
  const b = state.browser;
  const pill = $("#ext-status-pill");
  const info = $("#ext-tab-info");
  const shot = $("#ext-screenshot-preview");
  if (!pill || !info) return;
  if (b && b.connected) {
    pill.dataset.status = "ready";
    pill.innerHTML = `<span class="status-dot"></span>connected`;
    info.textContent = `${b.title || "Active Tab"} — ${b.url || ""}`;
    if (b.screenshot_data_url) {
      shot.src = b.screenshot_data_url;
      shot.hidden = false;
    }
  } else {
    pill.dataset.status = "queued";
    pill.innerHTML = `<span class="status-dot"></span>standby`;
    info.innerHTML = `Load <code>extension/</code> in chrome://extensions`;
  }
}

function renderQuotaDock() {
  const q = state.sessionQuota || {};
  const totalTok = (q.total_tokens_in || 0) + (q.total_tokens_out || 0);
  const c = activeChat();
  const ctxPct = c ? c.context_pct : Math.min(100, Math.round((totalTok / 128000) * 100));
  $("#dock-pool-health").textContent = `${q.healthy_subscriptions ?? 0}/${q.active_subscriptions ?? 0} ready`;
  $("#dock-context-bar").style.width = `${ctxPct}%`;
  $("#dock-tokens").textContent = `${totalTok.toLocaleString()} tok`;
  $("#aux-tokens").textContent = totalTok.toLocaleString();
}

async function refreshAll() {
  const data = await api("/api/state");
  state.chats = data.chats || [];
  state.runs = data.runs || [];
  state.subs = data.subscriptions || [];
  state.recipes = data.recipes || [];
  state.sessionQuota = data.session_quota || {};
  state.browser = data.browser || null;
  if (!state.events.length && data.events?.length) {
    state.events = data.events;
  }
  if (!state.activeChatId && state.chats.length) {
    state.activeChatId = state.chats[0].id;
  }
  $("#active-repo").textContent = data.repo_path || ".";
  $("#dock-routing").textContent = data.routing || "role-based";
  $("#routing-select").value = data.routing || "role-based";
  $("#aux-ls").textContent = data.antigravity_ls ? "connected" : "standby";
  $("#aux-orbiter").textContent = data.orbiter_cua ? "detected" : "not found";

  renderSidebarChats();
  renderChatMessages();
  renderSubscriptions();
  renderRuns();
  renderRecipes();
  renderEvents();
  renderQuotaDock();
  renderBrowserBridge();
}

async function refreshAgyConvs() {
  try {
    const res = await api("/api/antigravity/conversations");
    state.agyConvs = res.conversations || [];
    renderAgyConvs();
  } catch {}
}

async function refreshWorktrees() {
  try {
    state.worktrees = await api("/api/worktrees");
    renderWorktrees();
  } catch {}
}

function connectSSE() {
  const es = new EventSource("/api/events");
  es.onopen = () => { $("#aux-sse").textContent = "live"; };
  es.onmessage = (msg) => {
    try {
      const ev = JSON.parse(msg.data);
      state.events.unshift(ev);
      if (state.events.length > 100) state.events.pop();
      renderEvents();
      refreshAll();
    } catch {}
  };
  es.onerror = () => { $("#aux-sse").textContent = "reconnecting"; };
}

async function createNewChat() {
  const chat = await api("/api/chats", {
    method: "POST",
    body: JSON.stringify({
      subscription: $("#composer-sub").value || null,
      model: $("#composer-model").value || "pro",
      agent_role: $("#composer-role").value || "coder",
    }),
  });
  state.chats.unshift(chat);
  state.activeChatId = chat.id;
  switchView("chat");
  renderSidebarChats();
  renderChatMessages();
  $("#composer-input").focus();
  return chat;
}

async function sendPrompt(text) {
  const trimmed = text.trim();
  if (!trimmed) return;
  if (trimmed === "/compact") {
    if (state.activeChatId) {
      await api(`/api/chats/${encodeURIComponent(state.activeChatId)}/compact`, { method: "POST" });
      await refreshAll();
    }
    return;
  }
  let chat = activeChat();
  if (!chat) {
    chat = await createNewChat();
  }
  await api(`/api/chats/${encodeURIComponent(chat.id)}/messages`, {
    method: "POST",
    body: JSON.stringify({
      content: trimmed,
      subscription: $("#composer-sub").value || null,
      model: $("#composer-model").value || "pro",
      role: $("#composer-role").value || "coder",
      recipe: $("#composer-recipe").value || null,
      use_worktree: $("#composer-worktree").checked,
    }),
  });
  await refreshAll();
}

function openInspector(title, meta, content) {
  $("#detail-title").textContent = title;
  $("#detail-meta").textContent = meta;
  $("#detail-content").textContent = content || "(empty)";
  $("#detail-dialog").showModal();
}

function bindEvents() {
  $$(".mode-tab").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.view)));
  $$(".aux-tab").forEach((b) => b.addEventListener("click", () => switchAuxTab(b.dataset.aux)));

  $("#btn-new-chat").addEventListener("click", createNewChat);
  $("#btn-link-sub-dock").addEventListener("click", () => $("#add-sub-dialog").showModal());
  $("#btn-add-sub-view").addEventListener("click", () => $("#add-sub-dialog").showModal());
  $("#btn-new-run").addEventListener("click", () => $("#new-run-dialog").showModal());
  $("#btn-refresh").addEventListener("click", () => { refreshAll(); refreshAgyConvs(); refreshWorktrees(); });
  $("#btn-refresh-wt").addEventListener("click", refreshWorktrees);

  // Integrated Chromium Browser + Chrome Extension Bridge controls
  $("#browser-nav-form")?.addEventListener("submit", async (e) => {
    e.preventDefault();
    const raw = $("#browser-url-input").value.trim();
    if (!raw) return;
    const url = /^https?:\/\//i.test(raw) ? raw : `https://${raw}`;
    $("#browser-url-input").value = url;
    $("#embedded-browser").src = url;
    if (state.browser?.connected) {
      await api("/api/browser/commands", { method: "POST", body: JSON.stringify({ action: "navigate", url }) });
    }
  });

  $("#btn-ext-read")?.addEventListener("click", async () => {
    await api("/api/browser/commands", { method: "POST", body: JSON.stringify({ action: "read_page" }) });
    setTimeout(refreshAll, 900);
  });

  $("#btn-ext-shot")?.addEventListener("click", async () => {
    await api("/api/browser/commands", { method: "POST", body: JSON.stringify({ action: "screenshot" }) });
    setTimeout(refreshAll, 900);
  });

  $("#btn-ext-attach")?.addEventListener("click", () => {
    const b = state.browser;
    const url = b?.url || $("#browser-url-input").value;
    const title = b?.title || "Browser Page";
    const snippet = (b?.selection || b?.text_preview || "").slice(0, 1200);
    const ctx = `[Browser Context]\nTitle: ${title}\nURL: ${url}\n${snippet ? `Content:\n${snippet}\n` : ""}\n`;
    const input = $("#composer-input");
    input.value = ctx + input.value;
    switchView("chat");
    input.focus();
  });

  $("#btn-open-quota-pane").addEventListener("click", () => {
    $("#app-shell").classList.remove("aux-collapsed");
    $("#btn-toggle-aux").setAttribute("aria-pressed", "true");
    switchAuxTab("quota");
  });

  $("#btn-toggle-aux").addEventListener("click", (e) => {
    const collapsed = $("#app-shell").classList.toggle("aux-collapsed");
    e.currentTarget.setAttribute("aria-pressed", String(!collapsed));
  });

  $("#btn-compact-chat").addEventListener("click", async () => {
    if (!state.activeChatId) return;
    await api(`/api/chats/${encodeURIComponent(state.activeChatId)}/compact`, { method: "POST" });
    refreshAll();
  });

  $("#btn-abort-all").addEventListener("click", async () => {
    await api("/api/abort-all", { method: "POST" });
    refreshAll();
  });

  const runHealth = async () => {
    const results = await api("/api/pool/test", { method: "POST" });
    for (const r of results) {
      state.events.unshift({
        kind: r.healthy ? "ok" : "warn",
        message: `${r.profile} (${r.provider}): ${r.detail} [${r.latency_ms}ms]`,
        timestamp: new Date().toISOString(),
      });
    }
    renderEvents();
    switchAuxTab("steps");
    refreshAll();
  };
  $("#btn-health-check").addEventListener("click", runHealth);
  $("#btn-test-all-subs").addEventListener("click", runHealth);

  $("#routing-select").addEventListener("change", async (e) => {
    await api("/api/routing", { method: "POST", body: JSON.stringify({ routing: e.target.value }) });
    refreshAll();
  });

  $("#run-filter").addEventListener("input", (e) => {
    state.filter = e.target.value;
    renderRuns();
  });

  // Composer submit + Enter shortcut
  const input = $("#composer-input");
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      $("#composer-form").requestSubmit();
    }
  });
  $("#composer-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const val = input.value;
    if (!val.trim()) return;
    input.value = "";
    await sendPrompt(val);
  });

  $("#add-sub-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const fd = new FormData(e.target);
    const ep = String(fd.get("endpoint_or_cmd") || "").trim();
    await api("/api/subscriptions", {
      method: "POST",
      body: JSON.stringify({
        name: fd.get("name"),
        label: fd.get("label") || fd.get("name"),
        provider: fd.get("provider"),
        model: fd.get("model") || "pro",
        roles: String(fd.get("roles") || "any").split(",").map((s) => s.trim()).filter(Boolean),
        priority: Number(fd.get("priority") || 10),
        api_key: String(fd.get("api_key") || "").trim() || null,
        base_url: ep.startsWith("http") ? ep : null,
        command: ep && !ep.startsWith("http") ? ep : null,
      }),
    });
    e.target.reset();
    $("#add-sub-dialog").close();
    refreshAll();
  });

  $("#new-run-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const fd = new FormData(e.target);
    await api("/api/runs", {
      method: "POST",
      body: JSON.stringify({
        title: fd.get("title"),
        prompt: fd.get("prompt"),
        role: fd.get("role") || "coder",
        subscription: fd.get("subscription") || null,
        recipe: fd.get("recipe") || null,
        model: fd.get("model") || null,
        use_worktree: fd.get("use_worktree") === "on",
      }),
    });
    e.target.reset();
    $("#new-run-dialog").close();
    switchView("swarms");
    refreshAll();
  });

  document.addEventListener("click", async (e) => {
    const starter = e.target.closest("[data-starter]");
    if (starter) {
      await sendPrompt(starter.dataset.starter);
      return;
    }
    if (e.target.closest("[data-open-subs]")) {
      switchView("subscriptions");
      return;
    }
    const delChat = e.target.closest("[data-del-chat]");
    if (delChat) {
      e.stopPropagation();
      const id = delChat.dataset.delChat;
      await api(`/api/chats/${encodeURIComponent(id)}`, { method: "DELETE" });
      if (state.activeChatId === id) state.activeChatId = null;
      refreshAll();
      return;
    }
    const selChat = e.target.closest("[data-select-chat]");
    if (selChat) {
      state.activeChatId = selChat.dataset.selectChat;
      switchView("chat");
      renderSidebarChats();
      renderChatMessages();
      renderQuotaDock();
      return;
    }
    const loginSub = e.target.dataset?.loginSub;
    if (loginSub) {
      const res = await api(`/api/subscriptions/${encodeURIComponent(loginSub)}/login`, { method: "POST" });
      state.events.unshift({ kind: "auth", message: res.message || "Opened login terminal", timestamp: new Date().toISOString() });
      renderEvents();
      switchAuxTab("steps");
      return;
    }
    const toggleSub = e.target.dataset?.toggleSub;
    if (toggleSub) {
      await api(`/api/subscriptions/${encodeURIComponent(toggleSub)}/toggle`, { method: "POST" });
      refreshAll();
      return;
    }
    const deleteSub = e.target.dataset?.deleteSub;
    if (deleteSub) {
      await api(`/api/subscriptions/${encodeURIComponent(deleteSub)}`, { method: "DELETE" });
      refreshAll();
      return;
    }
    const inspectId = e.target.dataset?.inspectRun;
    if (inspectId) {
      const r = await api(`/api/runs/${encodeURIComponent(inspectId)}`);
      openInspector(r.title, `${r.status} · ${r.subscription || "auto"} · ${r.model || "-"} · ${r.latency_ms}ms`, r.output || r.error);
      return;
    }
    const abortId = e.target.dataset?.abortRun;
    if (abortId) {
      await api(`/api/runs/${encodeURIComponent(abortId)}/abort`, { method: "POST" });
      refreshAll();
      return;
    }
    const wtDiff = e.target.dataset?.wtDiff;
    if (wtDiff) {
      const res = await api(`/api/worktrees/diff?path=${encodeURIComponent(wtDiff)}`);
      openInspector("Worktree Diff", wtDiff, res.diff || "No uncommitted changes.");
      return;
    }
    const wtMerge = e.target.dataset?.wtMerge;
    if (wtMerge) {
      await api("/api/worktrees/merge", { method: "POST", body: JSON.stringify({ branch: wtMerge }) });
      refreshWorktrees();
      return;
    }
    const wtRemove = e.target.dataset?.wtRemove;
    if (wtRemove) {
      await api("/api/worktrees/remove", {
        method: "POST",
        body: JSON.stringify({ path: wtRemove, branch: e.target.dataset.wtBranch || null }),
      });
      refreshWorktrees();
    }
  });

  document.addEventListener("keydown", (e) => {
    const tag = document.activeElement?.tagName;
    const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
    if (e.key === "Escape" && !typing && !$$("dialog[open]").length) {
      const now = Date.now();
      if (now - state.lastEscAt < 600) $("#btn-abort-all").click();
      state.lastEscAt = now;
      return;
    }
    if (typing) return;
    if (e.key === "n" || e.key === "N") {
      e.preventDefault();
      createNewChat();
    } else if (e.key === "/") {
      e.preventDefault();
      switchView("swarms");
      $("#run-filter").focus();
    }
  });
}

initThemeControls();
initDialogFallbacks();
bindEvents();
refreshAll();
refreshAgyConvs();
refreshWorktrees();
connectSSE();
