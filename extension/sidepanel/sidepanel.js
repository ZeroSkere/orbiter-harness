// Orbiter Harness Chrome Side Panel Client

const BASE_URL = "http://127.0.0.1:4747";
let activeChatId = null;
let lastTabContext = null;

const $ = (s) => document.querySelector(s);

async function api(path, opts = {}) {
  const res = await fetch(`${BASE_URL}${path}`, {
    headers: { "Content-Type": "application/json" },
    ...opts,
  });
  if (!res.ok) throw new Error(await res.text());
  return res.json();
}

async function syncTab(screenshot = false) {
  const resp = await chrome.runtime.sendMessage({ type: "SYNC_TAB", screenshot });
  if (resp?.data) {
    lastTabContext = resp.data;
    $("#tab-title").textContent = resp.data.title || "Active tab";
    $("#tab-url").textContent = resp.data.url || "";
  }
}

async function loadState() {
  try {
    const data = await api("/api/state");
    $("#conn-status").textContent = `connected · ${(data.subscriptions || []).length} sub(s)`;
    const sel = $("#sub-select");
    const prev = sel.value;
    sel.innerHTML =
      `<option value="">Auto Failover</option>` +
      (data.subscriptions || [])
        .filter((s) => s.enabled)
        .map((s) => `<option value="${s.name}">${s.label}</option>`)
        .join("");
    sel.value = prev;

    const chats = data.chats || [];
    if (!activeChatId && chats.length) activeChatId = chats[0].id;
    const chat = chats.find((c) => c.id === activeChatId);
    renderMessages(chat?.messages || []);
  } catch {
    $("#conn-status").textContent = "harness offline (run orbiter-harness app)";
  }
}

function renderMessages(msgs) {
  const box = $("#messages");
  if (!msgs.length) {
    box.innerHTML = `<div class="msg">Connected to local Orbiter Harness. Click <strong>Attach Page</strong> to send this tab's content to Gemini 4 Neon or any linked subscription.</div>`;
    return;
  }
  box.innerHTML = msgs
    .map((m) => {
      const meta = m.role === "assistant"
        ? `<div class="msg-meta mono">${m.subscription || "auto"} · ${m.model || ""} · ${m.status}</div>`
        : "";
      const body = m.status === "running" ? "Thinking on Orbiter Harness…" : (m.content || "");
      return `<div class="msg ${m.role}">${meta}<div></div></div>`;
    })
    .join("");
  // Safely inject textContent to avoid XSS
  const nodes = box.querySelectorAll(".msg > div:last-child");
  msgs.forEach((m, i) => {
    if (nodes[i]) {
      nodes[i].textContent = m.status === "running" ? "Thinking on Orbiter Harness…" : (m.content || "");
    }
  });
  box.scrollTop = box.scrollHeight;
}

async function sendPrompt() {
  const input = $("#prompt");
  const text = input.value.trim();
  if (!text) return;
  input.value = "";

  if (!activeChatId) {
    const created = await api("/api/chats", {
      method: "POST",
      body: JSON.stringify({
        title: lastTabContext?.title || text.slice(0, 48),
        subscription: $("#sub-select").value || null,
        model: $("#model-select").value || "pro",
      }),
    });
    activeChatId = created.id;
  }

  await api(`/api/chats/${encodeURIComponent(activeChatId)}/messages`, {
    method: "POST",
    body: JSON.stringify({
      content: text,
      subscription: $("#sub-select").value || null,
      model: $("#model-select").value || "pro",
      role: "coder",
    }),
  });
  await loadState();
}

$("#btn-sync").addEventListener("click", async () => {
  await syncTab(false);
  await loadState();
});

$("#btn-shot").addEventListener("click", async () => {
  await syncTab(true);
});

$("#btn-attach").addEventListener("click", async () => {
  await syncTab(false);
  if (!lastTabContext) return;
  const snippet = (lastTabContext.selection || lastTabContext.text_preview || "").slice(0, 1500);
  const block = `[Page: ${lastTabContext.title}]\nURL: ${lastTabContext.url}\n${snippet}\n\n`;
  const input = $("#prompt");
  input.value = block + input.value;
  input.focus();
});

$("#prompt").addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    $("#composer-form").requestSubmit();
  }
});

$("#composer-form").addEventListener("submit", async (e) => {
  e.preventDefault();
  await sendPrompt();
});

// Poll live updates while side panel is open
setInterval(async () => {
  await chrome.runtime.sendMessage({ type: "POLL_NOW" }).catch(() => {});
  await loadState();
}, 2500);

await syncTab(false);
await loadState();
