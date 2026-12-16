// Orbiter Harness — Minimal vanilla ES module client (zero framework overhead)

const state = {
  view: "mission",
  runs: [],
  subs: [],
  worktrees: [],
  recipes: [],
  events: [],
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

function statusPill(status) {
  const s = escapeHtml(status || "none");
  return `<span class="status-pill" data-status="${s}"><span class="status-dot"></span>${s}</span>`;
}

// Theme toggle following Modern Web Guidance (dark-mode-toggle)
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
      try {
        return localStorage.getItem("color-scheme") || "system";
      } catch {
        return "system";
      }
    })();
    $$("[data-theme]").forEach((btn) => {
      btn.setAttribute("aria-pressed", String(btn.dataset.theme === stored));
    });
  };
  $$("[data-theme]").forEach((btn) => {
    btn.addEventListener("click", () => apply(btn.dataset.theme));
  });
  window.addEventListener("storage", (e) => {
    if (e.key === "color-scheme") {
      meta.content = e.newValue ?? "light dark";
      syncButtons();
    }
  });
  syncButtons();
}

// Light-dismiss fallback for browsers without <dialog closedby="any">
function initDialogFallbacks() {
  if (!("closedBy" in HTMLDialogElement.prototype)) {
    $$("dialog[closedby='any']").forEach((dialog) => {
      dialog.addEventListener("click", (event) => {
        if (event.target !== dialog) return;
        const rect = dialog.getBoundingClientRect();
        const inside =
          rect.top <= event.clientY &&
          event.clientY <= rect.top + rect.height &&
          rect.left <= event.clientX &&
          event.clientX <= rect.left + rect.width;
        if (!inside) dialog.close();
      });
    });
  }
  $$("[data-close-dialog]").forEach((btn) => {
    btn.addEventListener("click", () => btn.closest("dialog")?.close());
  });
}

function switchView(view) {
  state.view = view;
  const titles = {
    mission: "Mission",
    subscriptions: "Subscriptions",
    worktrees: "Worktrees",
    recipes: "Recipes",
  };
  $("#view-title").textContent = titles[view] || view;
  $$(".nav-item").forEach((b) =>
    b.setAttribute("aria-selected", String(b.dataset.view === view))
  );
  $$("[data-view-panel]").forEach((sec) => {
    sec.hidden = sec.dataset.viewPanel !== view;
  });
  if (view === "worktrees") refreshWorktrees();
}

function renderRuns() {
  const tbody = $("#runs-tbody");
  const q = state.filter.trim().toLowerCase();
  const filtered = state.runs.filter((r) => {
    if (!q) return true;
    return [r.title, r.role, r.subscription, r.model, r.status, r.branch]
      .filter(Boolean)
      .some((v) => String(v).toLowerCase().includes(q));
  });

  const active = state.runs.filter((r) => r.status === "running" || r.status === "queued").length;
  const totalTok = state.runs.reduce((acc, r) => acc + (r.tokens_in || 0) + (r.tokens_out || 0), 0);
  $("#nav-runs-count").textContent = String(state.runs.length);
  $("#mission-summary").textContent = `${active} active · ${state.runs.length} total · ${totalTok.toLocaleString()} tok`;

  if (!filtered.length) {
    tbody.innerHTML = `<tr><td colspan="8" class="empty-row">No runs yet. Press <kbd>N</kbd> or click <strong>+ New Run</strong> to dispatch an agent.</td></tr>`;
    return;
  }

  tbody.innerHTML = filtered
    .map((r) => {
      const tok = (r.tokens_in || 0) + (r.tokens_out || 0);
      const time = r.latency_ms ? `${(r.latency_ms / 1000).toFixed(1)}s` : "—";
      const canAbort = r.status === "running" || r.status === "queued";
      return `
        <tr>
          <th scope="row">${escapeHtml(r.title)}</th>
          <td data-label="Status">${statusPill(r.status)}</td>
          <td data-label="Subscription" class="mono">${escapeHtml(r.subscription || "auto")}</td>
          <td data-label="Role / Model" class="mono">${escapeHtml(r.role)} · ${escapeHtml(r.model || "default")}</td>
          <td data-label="Branch" class="mono">${escapeHtml(r.branch || "—")}</td>
          <td data-label="Gate">${statusPill(r.gate_status)}</td>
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

function renderSubs() {
  const tbody = $("#subs-tbody");
  $("#nav-subs-count").textContent = String(state.subs.length);

  // Sync dropdown inside New Run modal
  const sel = $("#run-sub-select");
  const cur = sel.value;
  sel.innerHTML =
    `<option value="">Auto (Pool Router + Failover)</option>` +
    state.subs
      .filter((s) => s.enabled)
      .map((s) => `<option value="${escapeHtml(s.name)}">${escapeHtml(s.name)} (${escapeHtml(s.provider)})</option>`)
      .join("");
  sel.value = cur;

  if (!state.subs.length) {
    tbody.innerHTML = `<tr><td colspan="8" class="empty-row">No subscriptions configured.</td></tr>`;
    return;
  }

  tbody.innerHTML = state.subs
    .map((s) => {
      const cd = s.cooldown_remaining_secs > 0 ? ` (${s.cooldown_remaining_secs}s)` : "";
      const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
      return `
        <tr>
          <th scope="row">
            <div>${escapeHtml(s.label)}</div>
            <div class="mono muted" style="font-size:11px">${escapeHtml(s.name)} · p${s.priority}</div>
          </th>
          <td data-label="Status">${statusPill(s.status)}<span class="mono muted">${cd}</span></td>
          <td data-label="Provider" class="mono">${escapeHtml(s.provider)}</td>
          <td data-label="Model" class="mono">${escapeHtml(s.model)}</td>
          <td data-label="Roles" class="mono">${escapeHtml((s.roles || []).join(", "))}</td>
          <td data-label="Load" class="mono">${s.active_tasks}/${s.max_concurrency} · ${s.total_requests} req</td>
          <td data-label="Tokens / Cost" class="mono">${tok.toLocaleString()} · $${Number(s.estimated_cost_usd || 0).toFixed(4)}</td>
          <td data-label="Actions">
            <div class="action-group">
              <button class="btn small" data-toggle-sub="${escapeHtml(s.name)}">${s.enabled ? "Disable" : "Enable"}</button>
              <button class="btn small danger" data-delete-sub="${escapeHtml(s.name)}">Remove</button>
            </div>
          </td>
        </tr>`;
    })
    .join("");
}

function renderWorktrees() {
  const tbody = $("#wt-tbody");
  $("#nav-wt-count").textContent = String(state.worktrees.length);
  if (!state.worktrees.length) {
    tbody.innerHTML = `<tr><td colspan="5" class="empty-row">No git worktrees detected in current workspace.</td></tr>`;
    return;
  }
  tbody.innerHTML = state.worktrees
    .map(
      (w) => `
      <tr>
        <th scope="row" class="mono">${escapeHtml(w.branch || "(detached)")}</th>
        <td data-label="Head" class="mono">${escapeHtml(w.head)}</td>
        <td data-label="Path" class="mono">${escapeHtml(w.path)}</td>
        <td data-label="Working Tree" class="mono">${escapeHtml(w.diff_stat || "clean")}</td>
        <td data-label="Actions">
          <div class="action-group">
            <button class="btn small" data-wt-diff="${escapeHtml(w.path)}">Diff</button>
            ${
              w.is_orbiter
                ? `<button class="btn small primary" data-wt-merge="${escapeHtml(w.branch)}">Merge</button>
                   <button class="btn small danger" data-wt-remove="${escapeHtml(w.path)}" data-wt-branch="${escapeHtml(w.branch)}">Prune</button>`
                : ""
            }
          </div>
        </td>
      </tr>`
    )
    .join("");
}

function renderRecipes() {
  const grid = $("#recipes-list");
  $("#nav-rec-count").textContent = String(state.recipes.length);
  const sel = $("#run-recipe-select");
  sel.innerHTML =
    `<option value="">None</option>` +
    state.recipes
      .map((r) => `<option value="${escapeHtml(r.name)}">${escapeHtml(r.name)}</option>`)
      .join("");

  grid.innerHTML = state.recipes
    .map(
      (r) => `
      <article class="recipe-card">
        <h3>${escapeHtml(r.name)}</h3>
        <p class="muted" style="margin:0;font-size:12px">${escapeHtml(r.description)}</p>
        <div class="mono" style="font-size:11px;color:var(--muted)">
          worktree: ${r.use_worktrees ? "yes" : "no"} · retries: ${r.max_gate_retries} · gates: ${(r.gates || []).map((g) => g.name).join(", ") || "none"}
        </div>
      </article>`
    )
    .join("");
}

function pushFeed(ev) {
  state.events.unshift(ev);
  if (state.events.length > 100) state.events.pop();
  $("#event-count").textContent = `(${state.events.length})`;
  const feed = $("#event-feed");
  feed.innerHTML = state.events
    .slice(0, 40)
    .map((e) => {
      const ts = (e.timestamp || "").slice(11, 19);
      return `<div class="feed-line"><span class="muted">${escapeHtml(ts)}</span><span class="feed-kind">[${escapeHtml(e.kind)}]</span><span>${escapeHtml(e.message)}</span></div>`;
    })
    .join("");
}

async function refreshAll() {
  const data = await api("/api/state");
  state.runs = data.runs || [];
  state.subs = data.subscriptions || [];
  state.recipes = data.recipes || [];
  $("#active-repo").textContent = data.repo_path || ".";
  $("#rail-routing").textContent = data.routing || "role-based";
  $("#routing-select").value = data.routing || "role-based";
  $("#rail-ls").textContent = data.antigravity_ls ? "connected" : "standby";
  $("#rail-orbiter").textContent = data.orbiter_cua ? "detected" : "not found";
  renderRuns();
  renderSubs();
  renderRecipes();
}

async function refreshWorktrees() {
  try {
    state.worktrees = await api("/api/worktrees");
    renderWorktrees();
  } catch (e) {
    pushFeed({ kind: "error", message: e.message, timestamp: new Date().toISOString() });
  }
}

function connectSSE() {
  const es = new EventSource("/api/events");
  es.onopen = () => {
    $("#rail-sse").textContent = "live";
  };
  es.onmessage = (msg) => {
    try {
      const ev = JSON.parse(msg.data);
      pushFeed(ev);
      refreshAll();
    } catch {}
  };
  es.onerror = () => {
    $("#rail-sse").textContent = "reconnecting";
  };
}

function openInspector(title, meta, content) {
  $("#detail-title").textContent = title;
  $("#detail-meta").textContent = meta;
  $("#detail-content").textContent = content || "(empty)";
  $("#detail-dialog").showModal();
}

function bindEvents() {
  $$(".nav-item").forEach((b) => b.addEventListener("click", () => switchView(b.dataset.view)));

  $("#btn-new-run").addEventListener("click", () => $("#new-run-dialog").showModal());
  $("#btn-add-sub").addEventListener("click", () => $("#add-sub-dialog").showModal());
  $("#btn-refresh").addEventListener("click", () => {
    refreshAll();
    refreshWorktrees();
  });
  $("#btn-refresh-wt").addEventListener("click", refreshWorktrees);

  $("#btn-abort-all").addEventListener("click", async () => {
    const res = await api("/api/abort-all", { method: "POST" });
    pushFeed({ kind: "abort", message: `Aborted ${res.aborted} active worker(s)`, timestamp: new Date().toISOString() });
    refreshAll();
  });

  const runHealth = async () => {
    pushFeed({ kind: "health", message: "Running parallel subscription pool health checks…", timestamp: new Date().toISOString() });
    const results = await api("/api/pool/test", { method: "POST" });
    for (const r of results) {
      pushFeed({
        kind: r.healthy ? "ok" : "warn",
        message: `${r.profile} (${r.provider}): ${r.detail} [${r.latency_ms}ms]`,
        timestamp: new Date().toISOString(),
      });
    }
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

  $("#new-run-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const fd = new FormData(e.target);
    const body = {
      title: fd.get("title"),
      prompt: fd.get("prompt"),
      role: fd.get("role") || "coder",
      subscription: fd.get("subscription") || null,
      recipe: fd.get("recipe") || null,
      model: fd.get("model") || null,
      use_worktree: fd.get("use_worktree") === "on",
    };
    await api("/api/runs", { method: "POST", body: JSON.stringify(body) });
    e.target.reset();
    $("#new-run-dialog").close();
    switchView("mission");
    refreshAll();
  });

  $("#add-sub-form").addEventListener("submit", async (e) => {
    e.preventDefault();
    const fd = new FormData(e.target);
    const provider = fd.get("provider");
    const ep = String(fd.get("endpoint_or_cmd") || "").trim();
    const body = {
      name: fd.get("name"),
      label: fd.get("label") || fd.get("name"),
      provider,
      model: fd.get("model") || "flash",
      roles: String(fd.get("roles") || "any")
        .split(",")
        .map((s) => s.trim())
        .filter(Boolean),
      priority: Number(fd.get("priority") || 10),
      api_key: String(fd.get("api_key") || "").trim() || null,
      base_url: ep.startsWith("http") ? ep : null,
      command: ep && !ep.startsWith("http") ? ep : null,
    };
    await api("/api/subscriptions", { method: "POST", body: JSON.stringify(body) });
    e.target.reset();
    $("#add-sub-dialog").close();
    refreshAll();
  });

  // Delegated table actions
  document.addEventListener("click", async (e) => {
    const inspectId = e.target.dataset?.inspectRun;
    if (inspectId) {
      const r = await api(`/api/runs/${encodeURIComponent(inspectId)}`);
      const meta = `${r.status} · sub=${r.subscription || "auto"} · model=${r.model || "-"} · gate=${r.gate_status} · ${r.latency_ms}ms`;
      const body = [r.output, r.error ? `\n--- ERROR ---\n${r.error}` : ""].filter(Boolean).join("\n");
      openInspector(r.title, meta, body);
      return;
    }
    const abortId = e.target.dataset?.abortRun;
    if (abortId) {
      await api(`/api/runs/${encodeURIComponent(abortId)}/abort`, { method: "POST" });
      refreshAll();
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
    const wtDiff = e.target.dataset?.wtDiff;
    if (wtDiff) {
      const res = await api(`/api/worktrees/diff?path=${encodeURIComponent(wtDiff)}`);
      openInspector("Worktree Diff", wtDiff, res.diff || "No uncommitted changes.");
      return;
    }
    const wtMerge = e.target.dataset?.wtMerge;
    if (wtMerge) {
      const res = await api("/api/worktrees/merge", { method: "POST", body: JSON.stringify({ branch: wtMerge }) });
      pushFeed({ kind: "merge", message: res.output || `Merged ${wtMerge}`, timestamp: new Date().toISOString() });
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

  // Keyboard shortcuts
  document.addEventListener("keydown", (e) => {
    const tag = document.activeElement?.tagName;
    const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
    if (e.key === "Escape" && !typing && !$$("dialog[open]").length) {
      const now = Date.now();
      if (now - state.lastEscAt < 600) {
        $("#btn-abort-all").click();
      }
      state.lastEscAt = now;
      return;
    }
    if (typing) return;
    if (e.key === "n" || e.key === "N") {
      e.preventDefault();
      $("#new-run-dialog").showModal();
    } else if (e.key === "s" || e.key === "S") {
      e.preventDefault();
      $("#add-sub-dialog").showModal();
    } else if (e.key === "/") {
      e.preventDefault();
      switchView("mission");
      $("#run-filter").focus();
    }
  });
}

initThemeControls();
initDialogFallbacks();
bindEvents();
refreshAll();
refreshWorktrees();
connectSSE();
