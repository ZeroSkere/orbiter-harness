// Orbiter Harness Content Script — Set-of-Marks DOM Map [1..N] + Privacy Guard
// Batches DOM overlay badges with requestAnimationFrame to avoid blocking the main thread.

(() => {
  if (window.__orbiterDomLoaded) return;
  window.__orbiterDomLoaded = true;

  const MARK_ATTR = "data-orbiter-mark-id";
  const OVERLAY_ID = "__orbiter_som_layer";
  const BORDER_ID = "__orbiter_active_border";
  const TOAST_ID = "__orbiter_toast";

  function isPasswordOrSensitive(el) {
    if (!el) return false;
    if (el.tagName === "INPUT") {
      const t = (el.type || "").toLowerCase();
      if (t === "password") return true;
      const ac = (el.getAttribute("autocomplete") || "").toLowerCase();
      if (ac.includes("password") || ac.includes("cc-")) return true;
    }
    return false;
  }

  function isVisible(el) {
    const rect = el.getBoundingClientRect();
    if (rect.width < 6 || rect.height < 6) return false;
    if (rect.bottom < 0 || rect.top > window.innerHeight) return false;
    if (rect.right < 0 || rect.left > window.innerWidth) return false;
    const style = getComputedStyle(el);
    return style.visibility !== "hidden" && style.display !== "none" && style.opacity !== "0";
  }

  function buildSelector(el) {
    if (el.id) return `#${CSS.escape(el.id)}`;
    const testId = el.getAttribute("data-testid") || el.getAttribute("aria-label");
    if (testId && el.getAttribute("data-testid")) {
      return `[data-testid="${CSS.escape(testId)}"]`;
    }
    const name = el.getAttribute("name");
    if (name) return `${el.tagName.toLowerCase()}[name="${CSS.escape(name)}"]`;
    return el.tagName.toLowerCase();
  }

  function clearMarks() {
    document.getElementById(OVERLAY_ID)?.remove();
    document.getElementById(BORDER_ID)?.remove();
    document.querySelectorAll(`[${MARK_ATTR}]`).forEach((el) => el.removeAttribute(MARK_ATTR));
  }

  function showBorderAndToast(message) {
    let border = document.getElementById(BORDER_ID);
    if (!border) {
      border = document.createElement("div");
      border.id = BORDER_ID;
      border.style.cssText =
        "position:fixed;inset:0;pointer-events:none;z-index:2147483645;border:2px solid rgba(249,115,22,0.75);box-sizing:border-box;transition:opacity 200ms ease;";
      document.documentElement.appendChild(border);
    }
    let toast = document.getElementById(TOAST_ID);
    if (!toast) {
      toast = document.createElement("div");
      toast.id = TOAST_ID;
      toast.style.cssText =
        "position:fixed;top:12px;right:12px;z-index:2147483647;pointer-events:none;background:#121215;color:#f4f4f5;border:1px solid rgba(249,115,22,0.55);border-radius:8px;padding:6px 11px;font:500 12px/1.3 'Inter',system-ui,sans-serif;box-shadow:0 8px 24px rgba(0,0,0,0.4);";
      document.documentElement.appendChild(toast);
    }
    toast.textContent = `Orbiter · ${message}`;
    clearTimeout(window.__orbiterToastTimer);
    window.__orbiterToastTimer = setTimeout(() => {
      document.getElementById(TOAST_ID)?.remove();
    }, 2400);
  }

  async function renderMarksBatched(items) {
    let layer = document.getElementById(OVERLAY_ID);
    if (layer) layer.remove();
    layer = document.createElement("div");
    layer.id = OVERLAY_ID;
    layer.style.cssText = "position:fixed;inset:0;pointer-events:none;z-index:2147483646;";
    document.documentElement.appendChild(layer);

    const BATCH = 20;
    for (let i = 0; i < items.length; i += BATCH) {
      const slice = items.slice(i, i + BATCH);
      await new Promise((resolve) =>
        requestAnimationFrame(() => {
          const frag = document.createDocumentFragment();
          for (const { el, id } of slice) {
            const r = el.getBoundingClientRect();
            const badge = document.createElement("span");
            badge.textContent = String(id);
            badge.style.cssText = `position:fixed;left:${Math.max(2, r.left)}px;top:${Math.max(2, r.top)}px;background:#f97316;color:#0a0a0c;font:700 10px/1 'JetBrains Mono',monospace;padding:2px 4px;border-radius:3px;box-shadow:0 1px 4px rgba(0,0,0,0.45);`;
            frag.appendChild(badge);
          }
          layer.appendChild(frag);
          resolve();
        })
      );
      if (globalThis.scheduler?.yield) await scheduler.yield();
    }
  }

  async function buildDomMap(showBadges = true) {
    clearMarks();
    const candidates = Array.from(
      document.querySelectorAll(
        'a[href], button, input, select, textarea, [role="button"], [role="link"], [role="tab"], [tabindex]:not([tabindex="-1"])'
      )
    ).filter(isVisible);

    const result = [];
    const toMark = [];
    let idx = 1;

    for (const el of candidates) {
      if (idx > 80) break;
      const redacted = isPasswordOrSensitive(el);
      const rawLabel = redacted
        ? "[REDACTED PASSWORD FIELD]"
        : (
            el.getAttribute("aria-label") ||
            el.innerText ||
            el.getAttribute("placeholder") ||
            el.getAttribute("title") ||
            el.getAttribute("name") ||
            el.tagName
          )
            .replace(/\s+/g, " ")
            .trim()
            .slice(0, 72);

      el.setAttribute(MARK_ATTR, String(idx));
      toMark.push({ el, id: idx });
      result.push({
        id: idx,
        tag: el.tagName.toLowerCase(),
        role: el.getAttribute("role") || el.type || el.tagName.toLowerCase(),
        label: rawLabel || el.tagName.toLowerCase(),
        selector: buildSelector(el),
        redacted,
      });
      idx += 1;
    }

    if (showBadges && toMark.length > 0) {
      showBorderAndToast(`Mapped ${result.length} controls`);
      await renderMarksBatched(toMark);
    }
    return result;
  }

  function findTarget(elementId, selector) {
    if (elementId != null) {
      const byMark = document.querySelector(`[${MARK_ATTR}="${elementId}"]`);
      if (byMark) return byMark;
    }
    if (selector) return document.querySelector(selector);
    return null;
  }

  window.__orbiterDom = {
    domMap: (showBadges = true) => buildDomMap(showBadges),
    clearMarks: () => {
      clearMarks();
      return { ok: true, message: "Cleared Set-of-Marks overlay" };
    },
    click: (elementId, selector) => {
      const el = findTarget(elementId, selector);
      if (!el) return { ok: false, message: `Element not found (id=${elementId ?? "-"}, sel=${selector ?? "-"})` };
      el.scrollIntoView({ block: "center", behavior: "instant" });
      el.click();
      showBorderAndToast(`Clicked [${elementId ?? selector}]`);
      return { ok: true, message: `Clicked element ${elementId ?? selector}` };
    },
    type: (elementId, selector, text) => {
      const el = findTarget(elementId, selector);
      if (!el) return { ok: false, message: `Input not found (id=${elementId ?? "-"}, sel=${selector ?? "-"})` };
      el.focus();
      el.value = text || "";
      el.dispatchEvent(new Event("input", { bubbles: true }));
      el.dispatchEvent(new Event("change", { bubbles: true }));
      showBorderAndToast(`Typed into [${elementId ?? selector}]`);
      return { ok: true, message: `Typed into element ${elementId ?? selector}` };
    },
  };
})();
