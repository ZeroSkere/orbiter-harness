// Orbiter Harness Content Script — Set-of-Marks DOM Map [1..N] + Live Orbiter Execution Animation
// Follows the permanent ORBITER Design System (#0D0F12, #181C22, #292F38, #E8ECF2, #6489F5).

(() => {
  if (window.__orbiterDomLoaded) return;
  window.__orbiterDomLoaded = true;

  const MARK_ATTR = "data-orbiter-mark-id";
  const STYLE_ID = "__orbiter_anim_css";
  const OVERLAY_ID = "__orbiter_som_layer";
  const AURA_ID = "__orbiter_active_aura";
  const PILL_ID = "__orbiter_status_pill";
  const CURSOR_ID = "__orbiter_cursor";

  let lastCursorX = Math.round(window.innerWidth * 0.5);
  let lastCursorY = Math.round(window.innerHeight * 0.5);

  function ensureStyles() {
    if (document.getElementById(STYLE_ID)) return;
    const style = document.createElement("style");
    style.id = STYLE_ID;
    style.textContent = `
      @keyframes orbiter-aura-pulse {
        0%, 100% {
          box-shadow: inset 0 0 0 2px rgba(100, 137, 245, 0.72), inset 0 0 22px rgba(100, 137, 245, 0.22);
        }
        50% {
          box-shadow: inset 0 0 0 2px rgba(100, 137, 245, 0.98), inset 0 0 38px rgba(100, 137, 245, 0.36);
        }
      }
      @keyframes orbiter-spin {
        from { transform: rotate(0deg); }
        to { transform: rotate(360deg); }
      }
      @keyframes orbiter-ripple-out {
        0% { transform: translate(-50%, -50%) scale(0.35); opacity: 0.95; }
        100% { transform: translate(-50%, -50%) scale(2.4); opacity: 0; }
      }
      @keyframes orbiter-pill-in {
        from { opacity: 0; transform: translate(-50%, -8px); }
        to { opacity: 1; transform: translate(-50%, 0); }
      }
      #${AURA_ID} {
        position: fixed;
        inset: 0;
        pointer-events: none;
        z-index: 2147483644;
        box-sizing: border-box;
        animation: orbiter-aura-pulse 1.8s ease-in-out infinite;
        transition: opacity 260ms ease;
      }
      #${PILL_ID} {
        position: fixed;
        top: 14px;
        left: 50%;
        transform: translateX(-50%);
        z-index: 2147483647;
        pointer-events: none;
        display: inline-flex;
        align-items: center;
        gap: 8px;
        background: rgba(13, 15, 18, 0.94);
        color: #E8ECF2;
        border: 1px solid #292F38;
        border-radius: 999px;
        padding: 6px 13px 6px 9px;
        font: 500 12px/1.25 'Inter', system-ui, -apple-system, sans-serif;
        letter-spacing: 0.01em;
        box-shadow: 0 10px 30px rgba(0, 0, 0, 0.48), 0 0 0 1px rgba(100, 137, 245, 0.28);
        animation: orbiter-pill-in 180ms cubic-bezier(0.22, 1, 0.36, 1);
        transition: opacity 240ms ease;
      }
      #${PILL_ID} .orb-ring {
        width: 14px;
        height: 14px;
        border-radius: 50%;
        border: 2px solid rgba(100, 137, 245, 0.25);
        border-top-color: #6489F5;
        animation: orbiter-spin 0.85s linear infinite;
        flex-shrink: 0;
      }
      #${PILL_ID} .orb-brand {
        font: 600 10px/1 'JetBrains Mono', ui-monospace, monospace;
        color: #6489F5;
        letter-spacing: 0.08em;
      }
      #${CURSOR_ID} {
        position: fixed;
        left: 0;
        top: 0;
        width: 24px;
        height: 24px;
        margin-left: -12px;
        margin-top: -12px;
        pointer-events: none;
        z-index: 2147483646;
        transition: transform 280ms cubic-bezier(0.22, 1, 0.36, 1), opacity 220ms ease;
      }
      .orbiter-click-ripple {
        position: fixed;
        width: 28px;
        height: 28px;
        border-radius: 50%;
        border: 2px solid #6489F5;
        background: rgba(100, 137, 245, 0.22);
        pointer-events: none;
        z-index: 2147483646;
        animation: orbiter-ripple-out 480ms cubic-bezier(0.22, 1, 0.36, 1) forwards;
      }
      .orbiter-target-ring {
        position: fixed;
        pointer-events: none;
        z-index: 2147483645;
        border: 2px solid #6489F5;
        border-radius: 6px;
        background: rgba(100, 137, 245, 0.12);
        transition: opacity 320ms ease;
      }
    `;
    document.documentElement.appendChild(style);
  }

  function sleep(ms) {
    return new Promise((resolve) => setTimeout(resolve, ms));
  }

  function showActivity(message, durationMs = 2400) {
    ensureStyles();

    let aura = document.getElementById(AURA_ID);
    if (!aura) {
      aura = document.createElement("div");
      aura.id = AURA_ID;
      document.documentElement.appendChild(aura);
    }
    aura.style.opacity = "1";

    let pill = document.getElementById(PILL_ID);
    if (!pill) {
      pill = document.createElement("div");
      pill.id = PILL_ID;
      pill.innerHTML = `<span class="orb-ring"></span><span class="orb-brand">ORBITER</span><span class="orb-msg"></span>`;
      document.documentElement.appendChild(pill);
    }
    pill.style.opacity = "1";
    const msgEl = pill.querySelector(".orb-msg");
    if (msgEl) msgEl.textContent = message;

    clearTimeout(window.__orbiterActivityTimer);
    if (durationMs > 0) {
      window.__orbiterActivityTimer = setTimeout(() => {
        const a = document.getElementById(AURA_ID);
        const p = document.getElementById(PILL_ID);
        const c = document.getElementById(CURSOR_ID);
        if (a) a.style.opacity = "0";
        if (p) p.style.opacity = "0";
        if (c) c.style.opacity = "0";
        setTimeout(() => {
          if (a && a.style.opacity === "0") a.remove();
          if (p && p.style.opacity === "0") p.remove();
          if (c && c.style.opacity === "0") c.remove();
        }, 280);
      }, durationMs);
    }
  }

  async function animateCursorToElement(el, label) {
    ensureStyles();
    showActivity(label, 2800);

    const rect = el.getBoundingClientRect();
    const targetX = Math.max(8, Math.min(window.innerWidth - 8, rect.left + rect.width / 2));
    const targetY = Math.max(8, Math.min(window.innerHeight - 8, rect.top + rect.height / 2));

    let cursor = document.getElementById(CURSOR_ID);
    if (!cursor) {
      cursor = document.createElement("div");
      cursor.id = CURSOR_ID;
      cursor.innerHTML = `
        <svg viewBox="0 0 24 24" width="24" height="24" fill="none">
          <circle cx="12" cy="12" r="9" stroke="#6489F5" stroke-width="2" fill="rgba(13,15,18,0.72)"/>
          <circle cx="12" cy="12" r="3" fill="#E8ECF2"/>
        </svg>
      `;
      cursor.style.transform = `translate3d(${lastCursorX}px, ${lastCursorY}px, 0)`;
      document.documentElement.appendChild(cursor);
      // Force layout before animating to target
      void cursor.offsetWidth;
    }
    cursor.style.opacity = "1";
    cursor.style.transform = `translate3d(${Math.round(targetX)}px, ${Math.round(targetY)}px, 0)`;
    lastCursorX = targetX;
    lastCursorY = targetY;

    // Highlight target bounding box
    const ring = document.createElement("div");
    ring.className = "orbiter-target-ring";
    ring.style.left = `${Math.max(0, rect.left - 3)}px`;
    ring.style.top = `${Math.max(0, rect.top - 3)}px`;
    ring.style.width = `${rect.width + 6}px`;
    ring.style.height = `${rect.height + 6}px`;
    document.documentElement.appendChild(ring);

    await sleep(270);

    // Click/focus ripple
    const ripple = document.createElement("div");
    ripple.className = "orbiter-click-ripple";
    ripple.style.left = `${Math.round(targetX)}px`;
    ripple.style.top = `${Math.round(targetY)}px`;
    document.documentElement.appendChild(ripple);

    setTimeout(() => {
      ripple.remove();
      ring.style.opacity = "0";
      setTimeout(() => ring.remove(), 340);
    }, 480);
  }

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
    document.getElementById(AURA_ID)?.remove();
    document.getElementById(PILL_ID)?.remove();
    document.getElementById(CURSOR_ID)?.remove();
    document.querySelectorAll(`[${MARK_ATTR}]`).forEach((el) => el.removeAttribute(MARK_ATTR));
  }

  async function renderMarksBatched(items) {
    let layer = document.getElementById(OVERLAY_ID);
    if (layer) layer.remove();
    layer = document.createElement("div");
    layer.id = OVERLAY_ID;
    layer.style.cssText = "position:fixed;inset:0;pointer-events:none;z-index:2147483645;";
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
            badge.style.cssText = `position:fixed;left:${Math.max(2, r.left)}px;top:${Math.max(2, r.top)}px;background:#6489F5;color:#0D0F12;font:700 10px/1 'JetBrains Mono',ui-monospace,monospace;padding:2px 4px;border-radius:3px;box-shadow:0 1px 4px rgba(0,0,0,0.45);`;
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
      showActivity(`Mapped ${result.length} controls`, 2600);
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
    showActivity: (message, durationMs = 2400) => {
      showActivity(message, durationMs);
      return { ok: true };
    },
    domMap: (showBadges = true) => buildDomMap(showBadges),
    clearMarks: () => {
      clearMarks();
      return { ok: true, message: "Cleared Set-of-Marks overlay" };
    },
    click: async (elementId, selector) => {
      const el = findTarget(elementId, selector);
      if (!el) return { ok: false, message: `Element not found (id=${elementId ?? "-"}, sel=${selector ?? "-"})` };
      el.scrollIntoView({ block: "center", behavior: "smooth" });
      await sleep(120);
      await animateCursorToElement(el, `Clicking [${elementId ?? selector}]`);
      el.click();
      return { ok: true, message: `Clicked element ${elementId ?? selector}` };
    },
    type: async (elementId, selector, text) => {
      const el = findTarget(elementId, selector);
      if (!el) return { ok: false, message: `Input not found (id=${elementId ?? "-"}, sel=${selector ?? "-"})` };
      el.scrollIntoView({ block: "center", behavior: "smooth" });
      await sleep(120);
      await animateCursorToElement(el, `Typing into [${elementId ?? selector}]`);
      el.focus();
      el.value = text || "";
      el.dispatchEvent(new Event("input", { bubbles: true }));
      el.dispatchEvent(new Event("change", { bubbles: true }));
      return { ok: true, message: `Typed into element ${elementId ?? selector}` };
    },
  };
})();
