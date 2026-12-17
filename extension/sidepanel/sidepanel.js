// Orbiter Harness Chrome Side Panel Client v0.5 (with Voice + DOM Set-of-Marks)

const BASE_URL = "http://127.0.0.1:4747";
let activeChatId = null;
let lastTabContext = null;
let marksVisible = false;
let recognition = null;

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
    box.innerHTML = `<div class="msg">Connected to local Orbiter Harness. Click <strong>Attach Page</strong> or <strong>DOM [1..N]</strong> to inspect this tab with Gemini 4 Neon.</div>`;
    return;
  }
  box.innerHTML = msgs
    .map((m) => {
      const meta =
        m.role === "assistant"
          ? `<div class="msg-meta mono">${m.subscription || "auto"} · ${m.model || ""} · ${m.status}</div>`
          : "";
      return `<div class="msg ${m.role}">${meta}<div></div></div>`;
    })
    .join("");
  const nodes = box.querySelectorAll(".msg > div:last-child");
  msgs.forEach((m, i) => {
    if (nodes[i]) {
      nodes[i].textContent =
        m.status === "running" ? "Thinking on Orbiter Harness…" : m.content || "";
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

$("#btn-stop").addEventListener("click", async () => {
  await api("/api/abort-all", { method: "POST" }).catch(() => {});
  await loadState();
});

$("#btn-shot").addEventListener("click", async () => {
  await syncTab(true);
});

$("#btn-marks").addEventListener("click", async () => {
  marksVisible = !marksVisible;
  const res = await chrome.runtime.sendMessage({ type: "DOM_MAP", clear: !marksVisible });
  $("#btn-marks").textContent = marksVisible ? "Hide [1..N]" : "DOM [1..N]";
  if (marksVisible && res?.dom_elements?.length) {
    const summary = res.dom_elements
      .slice(0, 20)
      .map((e) => `[${e.id}] ${e.tag}: ${e.label}`)
      .join("\n");
    const input = $("#prompt");
    input.value = `[DOM Controls (${res.dom_elements.length})]\n${summary}\n\n${input.value}`;
  }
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

// Web Speech API voice input
$("#btn-mic").addEventListener("click", () => {
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!SR) {
    $("#conn-status").textContent = "SpeechRecognition not supported in this browser";
    return;
  }
  if (recognition) {
    recognition.stop();
    recognition = null;
    $("#btn-mic").classList.remove("active-mic");
    return;
  }
  recognition = new SR();
  recognition.lang = navigator.language || "es-ES";
  recognition.interimResults = false;
  $("#btn-mic").classList.add("active-mic");
  recognition.onresult = (ev) => {
    const transcript = ev.results?.[0]?.[0]?.transcript || "";
    if (transcript) {
      const input = $("#prompt");
      input.value = (input.value ? input.value + " " : "") + transcript;
      input.focus();
    }
  };
  recognition.onend = () => {
    recognition = null;
    $("#btn-mic").classList.remove("active-mic");
  };
  recognition.start();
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

setInterval(async () => {
  await chrome.runtime.sendMessage({ type: "POLL_NOW" }).catch(() => {});
  await loadState();
}, 2500);

await syncTab(false);
await loadState();
