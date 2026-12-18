// Orbiter Harness MV3 Service Worker v0.5
// Follows Chrome Extensions MV3 rules: async/await, chrome.alarms, chrome.storage.local, setPanelBehavior.

const DEFAULT_BASE_URL = "http://127.0.0.1:4747";
const NATIVE_HOST_NAME = "com.zeroskere.orbiter_harness";
const ALARM_NAME = "orbiter-bridge-poll";

async function getBaseUrl() {
  const { harnessUrl } = await chrome.storage.local.get("harnessUrl");
  return (harnessUrl || DEFAULT_BASE_URL).replace(/\/+$/, "");
}

chrome.runtime.onInstalled.addListener(async () => {
  await chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true });
  await chrome.alarms.create(ALARM_NAME, { periodInMinutes: 0.25 });
  await syncActiveTab();
});

chrome.runtime.onStartup.addListener(async () => {
  await chrome.sidePanel.setPanelBehavior({ openPanelOnActionClick: true });
  await chrome.alarms.create(ALARM_NAME, { periodInMinutes: 0.25 });
});

chrome.alarms.onAlarm.addListener(async (alarm) => {
  if (alarm.name === ALARM_NAME) {
    await syncActiveTab();
    await pollAndExecuteCommands();
  }
});

chrome.tabs.onActivated.addListener(async () => {
  await syncActiveTab();
});

chrome.tabs.onUpdated.addListener(async (_tabId, changeInfo) => {
  if (changeInfo.status === "complete") {
    await syncActiveTab();
  }
});

async function getActiveTab() {
  const [tab] = await chrome.tabs.query({ active: true, lastFocusedWindow: true });
  return tab || null;
}

async function ensureDomScript(tabId) {
  await chrome.scripting.executeScript({
    target: { tabId },
    files: ["content/orbiter-dom.js"],
  });
}

async function extractTabContext(tabId) {
  try {
    const [res] = await chrome.scripting.executeScript({
      target: { tabId },
      func: () => {
        const selection = window.getSelection ? window.getSelection().toString() : "";
        const text = (document.body?.innerText || "").replace(/\s+/g, " ").trim().slice(0, 3000);
        return { selection: selection.slice(0, 1200), text_preview: text };
      },
    });
    return res?.result || { selection: "", text_preview: "" };
  } catch {
    return { selection: "", text_preview: "" };
  }
}

async function tryNativeSend(message) {
  if (!chrome.runtime.sendNativeMessage) return null;
  try {
    return await chrome.runtime.sendNativeMessage(NATIVE_HOST_NAME, message);
  } catch {
    return null;
  }
}

async function syncActiveTab(includeScreenshot = false) {
  const tab = await getActiveTab();
  if (!tab || !tab.id) return null;
  const baseUrl = await getBaseUrl();
  const isHttp = /^https?:\/\//i.test(tab.url || "");
  const ctx = isHttp ? await extractTabContext(tab.id) : { selection: "", text_preview: "" };

  let screenshot = null;
  if (includeScreenshot) {
    try {
      screenshot = await chrome.tabs.captureVisibleTab(tab.windowId, { format: "jpeg", quality: 70 });
    } catch {}
  }

  const payload = {
    connected: true,
    extension_version: chrome.runtime.getManifest().version,
    browser_name: "Chromium",
    tab_id: tab.id,
    title: tab.title || "",
    url: tab.url || "",
    selection: ctx.selection || "",
    text_preview: ctx.text_preview || "",
    screenshot_data_url: screenshot,
  };

  let ok = false;
  try {
    const r = await fetch(`${baseUrl}/api/browser/heartbeat`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    ok = r.ok;
  } catch {
    const nativeResp = await tryNativeSend({ type: "heartbeat", payload });
    ok = Boolean(nativeResp?.ok);
  }

  await chrome.action.setBadgeText({ text: ok ? "ON" : "" });
  if (ok) {
    await chrome.action.setBadgeBackgroundColor({ color: "#F97316" });
  }
  return payload;
}

async function pollAndExecuteCommands() {
  const baseUrl = await getBaseUrl();
  let cmds = [];
  try {
    const resp = await fetch(`${baseUrl}/api/browser/commands`);
    if (resp.ok) {
      const data = await resp.json();
      cmds = data.commands || [];
    }
  } catch {
    const nativeResp = await tryNativeSend({ type: "poll" });
    cmds = nativeResp?.commands || [];
  }

  for (const cmd of cmds) {
    const result = await runBrowserCommand(cmd);
    try {
      await fetch(`${baseUrl}/api/browser/results`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(result),
      });
    } catch {
      await tryNativeSend({ type: "result", payload: result });
    }
  }
}

async function flashActivity(tabId, label, durationMs = 2400) {
  try {
    await ensureDomScript(tabId);
    await chrome.scripting.executeScript({
      target: { tabId },
      args: [label, durationMs],
      func: (msg, ms) => window.__orbiterDom?.showActivity(msg, ms),
    });
  } catch {
    // Ignore restricted chrome:// pages
  }
}

async function runBrowserCommand(cmd) {
  const tab = await getActiveTab();
  if (!tab || !tab.id) {
    return { command_id: cmd.id, ok: false, message: "No active tab found", finished_at: new Date().toISOString() };
  }

  try {
    if (cmd.action === "navigate" && cmd.url) {
      await flashActivity(tab.id, `Navigating to ${cmd.url}`, 3000);
      await chrome.tabs.update(tab.id, { url: cmd.url });
      // Show arrival animation once the new page finishes loading
      const targetTabId = tab.id;
      const targetUrl = cmd.url;
      const onLoaded = (updatedId, info) => {
        if (updatedId === targetTabId && info.status === "complete") {
          chrome.tabs.onUpdated.removeListener(onLoaded);
          flashActivity(targetTabId, `Loaded ${targetUrl}`, 2200);
        }
      };
      chrome.tabs.onUpdated.addListener(onLoaded);
      setTimeout(() => chrome.tabs.onUpdated.removeListener(onLoaded), 12000);
      return { command_id: cmd.id, ok: true, message: `Navigated to ${cmd.url}`, url: cmd.url, finished_at: new Date().toISOString() };
    }
    if (cmd.action === "read_page") {
      await flashActivity(tab.id, "Reading page context...", 1800);
      const ctx = await extractTabContext(tab.id);
      return {
        command_id: cmd.id,
        ok: true,
        message: "Page context captured",
        title: tab.title || "",
        url: tab.url || "",
        text_preview: ctx.text_preview,
        finished_at: new Date().toISOString(),
      };
    }
    if (cmd.action === "dom_map") {
      await ensureDomScript(tab.id);
      const [res] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        func: async () => await window.__orbiterDom.domMap(true),
      });
      const elements = res?.result || [];
      return {
        command_id: cmd.id,
        ok: true,
        message: `Mapped ${elements.length} interactive DOM elements`,
        title: tab.title || "",
        url: tab.url || "",
        dom_elements: elements,
        finished_at: new Date().toISOString(),
      };
    }
    if (cmd.action === "clear_marks") {
      await ensureDomScript(tab.id);
      await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        func: () => window.__orbiterDom.clearMarks(),
      });
      return { command_id: cmd.id, ok: true, message: "Cleared DOM marks", finished_at: new Date().toISOString() };
    }
    if (cmd.action === "dom_click" || cmd.action === "click") {
      await ensureDomScript(tab.id);
      const [res] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        args: [cmd.element_id ?? null, cmd.selector ?? null],
        func: async (elId, sel) => await window.__orbiterDom.click(elId, sel),
      });
      return {
        command_id: cmd.id,
        ok: Boolean(res?.result?.ok),
        message: res?.result?.message || "done",
        finished_at: new Date().toISOString(),
      };
    }
    if (cmd.action === "dom_type" || cmd.action === "type") {
      await ensureDomScript(tab.id);
      const [res] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        args: [cmd.element_id ?? null, cmd.selector ?? null, cmd.text || ""],
        func: async (elId, sel, text) => await window.__orbiterDom.type(elId, sel, text),
      });
      return {
        command_id: cmd.id,
        ok: Boolean(res?.result?.ok),
        message: res?.result?.message || "done",
        finished_at: new Date().toISOString(),
      };
    }
    if (cmd.action === "screenshot") {
      await flashActivity(tab.id, "Capturing screenshot...", 1200);
      const shot = await chrome.tabs.captureVisibleTab(tab.windowId, { format: "jpeg", quality: 72 });
      return {
        command_id: cmd.id,
        ok: true,
        message: "Screenshot captured",
        title: tab.title || "",
        url: tab.url || "",
        screenshot_data_url: shot,
        finished_at: new Date().toISOString(),
      };
    }
    if (cmd.action === "scroll") {
      await flashActivity(tab.id, `Scrolling ${cmd.delta_y || 500}px...`, 1600);
      await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        args: [cmd.delta_y || 500],
        func: (dy) => window.scrollBy({ top: dy, behavior: "smooth" }),
      });
      return { command_id: cmd.id, ok: true, message: `Scrolled ${cmd.delta_y || 500}px`, finished_at: new Date().toISOString() };
    }
    return { command_id: cmd.id, ok: false, message: `Unsupported action: ${cmd.action}`, finished_at: new Date().toISOString() };
  } catch (err) {
    return { command_id: cmd.id, ok: false, message: String(err), finished_at: new Date().toISOString() };
  }
}

chrome.runtime.onMessage.addListener((message, _sender, sendResponse) => {
  (async () => {
    if (message.type === "SYNC_TAB") {
      const data = await syncActiveTab(Boolean(message.screenshot));
      sendResponse({ ok: true, data });
      return;
    }
    if (message.type === "DOM_MAP") {
      const res = await runBrowserCommand({ id: "local", action: message.clear ? "clear_marks" : "dom_map" });
      sendResponse(res);
      return;
    }
    if (message.type === "POLL_NOW") {
      await pollAndExecuteCommands();
      sendResponse({ ok: true });
      return;
    }
    sendResponse({ ok: false });
  })();
  return true;
});
