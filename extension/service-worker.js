// Orbiter Harness MV3 Service Worker
// Follows Chrome Extensions MV3 rules: async/await, chrome.alarms, chrome.storage.local, setPanelBehavior.

const DEFAULT_BASE_URL = "http://127.0.0.1:4747";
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

  try {
    await fetch(`${baseUrl}/api/browser/heartbeat`, {
      method: "POST",
      headers: { "Content-Type": "application/json" },
      body: JSON.stringify(payload),
    });
    await chrome.action.setBadgeText({ text: "ON" });
    await chrome.action.setBadgeBackgroundColor({ color: "#F97316" });
  } catch {
    await chrome.action.setBadgeText({ text: "" });
  }
  return payload;
}

async function pollAndExecuteCommands() {
  const baseUrl = await getBaseUrl();
  let cmds = [];
  try {
    const resp = await fetch(`${baseUrl}/api/browser/commands`);
    if (!resp.ok) return;
    const data = await resp.json();
    cmds = data.commands || [];
  } catch {
    return;
  }

  for (const cmd of cmds) {
    const result = await runBrowserCommand(cmd);
    try {
      await fetch(`${baseUrl}/api/browser/results`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify(result),
      });
    } catch {}
  }
}

async function runBrowserCommand(cmd) {
  const tab = await getActiveTab();
  if (!tab || !tab.id) {
    return { command_id: cmd.id, ok: false, message: "No active tab found", finished_at: new Date().toISOString() };
  }

  try {
    if (cmd.action === "navigate" && cmd.url) {
      await chrome.tabs.update(tab.id, { url: cmd.url });
      return { command_id: cmd.id, ok: true, message: `Navigated to ${cmd.url}`, url: cmd.url, finished_at: new Date().toISOString() };
    }
    if (cmd.action === "read_page") {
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
    if (cmd.action === "screenshot") {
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
    if (cmd.action === "click" && cmd.selector) {
      const [res] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        args: [cmd.selector],
        func: (sel) => {
          const el = document.querySelector(sel);
          if (!el) return { ok: false, msg: `Element not found: ${sel}` };
          el.click();
          return { ok: true, msg: `Clicked ${sel}` };
        },
      });
      return { command_id: cmd.id, ok: Boolean(res?.result?.ok), message: res?.result?.msg || "done", finished_at: new Date().toISOString() };
    }
    if (cmd.action === "type" && cmd.selector) {
      const [res] = await chrome.scripting.executeScript({
        target: { tabId: tab.id },
        args: [cmd.selector, cmd.text || ""],
        func: (sel, text) => {
          const el = document.querySelector(sel);
          if (!el) return { ok: false, msg: `Input not found: ${sel}` };
          el.focus();
          el.value = text;
          el.dispatchEvent(new Event("input", { bubbles: true }));
          el.dispatchEvent(new Event("change", { bubbles: true }));
          return { ok: true, msg: `Typed into ${sel}` };
        },
      });
      return { command_id: cmd.id, ok: Boolean(res?.result?.ok), message: res?.result?.msg || "done", finished_at: new Date().toISOString() };
    }
    if (cmd.action === "scroll") {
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
    if (message.type === "POLL_NOW") {
      await pollAndExecuteCommands();
      sendResponse({ ok: true });
      return;
    }
    sendResponse({ ok: false });
  })();
  return true;
});
