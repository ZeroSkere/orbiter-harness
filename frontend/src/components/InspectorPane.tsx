import { useEffect, useRef, useState } from "react";
import {
  Activity,
  ArrowLeft,
  ArrowRight,
  Camera,
  FileDiff,
  Gauge,
  Globe,
  Paperclip,
  RefreshCw,
  RotateCw,
} from "lucide-react";
import { api } from "../lib/api";
import type {
  AuxTab,
  BrowserTabState,
  LiveEvent,
  ProfileSnapshot,
  WorktreeInfo,
} from "../lib/types";

interface InspectorPaneProps {
  open: boolean;
  tab: AuxTab;
  onSelectTab: (t: AuxTab) => void;
  antigravityLs: boolean;
  orbiterCua: boolean;
  sseStatus: string;
  totalTokens: number;
  subscriptions: ProfileSnapshot[];
  routing: string;
  onChangeRouting: (r: string) => void;
  events: LiveEvent[];
  worktrees: WorktreeInfo[];
  onViewDiff: (path: string) => void;
  browser: BrowserTabState | null | undefined;
  onBrowserNavigate: (url: string) => void;
  onBrowserRead: () => void;
  onBrowserShot: () => void;
  onBrowserAttach: (url: string) => void;
}

export function InspectorPane({
  open,
  tab,
  onSelectTab,
  antigravityLs,
  orbiterCua,
  sseStatus,
  totalTokens,
  subscriptions,
  routing,
  onChangeRouting,
  events,
  worktrees,
  onViewDiff,
  browser,
  onBrowserNavigate,
  onBrowserRead,
  onBrowserShot,
  onBrowserAttach,
}: InspectorPaneProps) {
  const [urlInput, setUrlInput] = useState("https://www.google.com");
  const [nativeActive, setNativeActive] = useState(false);
  const [fallbackSrc, setFallbackSrc] = useState("");
  const viewportRef = useRef<HTMLDivElement>(null);

  const syncBounds = (action: "bounds" | "navigate", url?: string) => {
    const el = viewportRef.current;
    if (!el) return;
    const r = el.getBoundingClientRect();
    if (r.width < 40 || r.height < 40) return;
    api
      .nativeBrowser({
        action,
        url,
        x: r.left,
        y: r.top,
        width: r.width,
        height: r.height,
      })
      .then((res) => {
        if (res.native) {
          setNativeActive(true);
        } else if (action === "navigate" && url) {
          setFallbackSrc(url);
        }
      })
      .catch(() => {
        if (action === "navigate" && url) setFallbackSrc(url);
      });
  };

  useEffect(() => {
    if (!open || tab !== "browser") {
      api.nativeBrowser({ action: "hide" }).catch(() => {});
      return;
    }
    const id = setTimeout(() => {
      if (nativeActive) syncBounds("bounds");
    }, 50);
    const el = viewportRef.current;
    const ro = el ? new ResizeObserver(() => {
      if (nativeActive) syncBounds("bounds");
    }) : null;
    if (el && ro) ro.observe(el);
    const onResize = () => {
      if (nativeActive) syncBounds("bounds");
    };
    window.addEventListener("resize", onResize);
    return () => {
      clearTimeout(id);
      ro?.disconnect();
      window.removeEventListener("resize", onResize);
    };
  }, [open, tab, nativeActive]);

  if (!open) return null;

  return (
    <aside className="flex h-full w-[320px] shrink-0 flex-col border-l border-white/10 bg-[#121215]">
      <div className="grid h-12 shrink-0 grid-cols-4 gap-1 border-b border-white/10 px-2 py-2">
        {(
          [
            ["quota", Gauge, "Quota"],
            ["browser", Globe, "Browser"],
            ["steps", Activity, "Steps"],
            ["diff", FileDiff, "Files"],
          ] as const
        ).map(([id, Icon, label]) => (
          <button
            key={id}
            onClick={() => onSelectTab(id)}
            className={`flex items-center justify-center gap-1 rounded-md text-[11px] font-medium transition ${
              tab === id
                ? "bg-white/10 text-zinc-100"
                : "text-zinc-500 hover:bg-white/[0.04] hover:text-zinc-300"
            }`}
          >
            <Icon className="h-3.5 w-3.5" />
            <span>{label}</span>
          </button>
        ))}
      </div>

      {/* QUOTA & POOL */}
      {tab === "quota" && (
        <div className="flex-1 space-y-4 overflow-y-auto p-3.5">
          <div className="grid grid-cols-2 gap-2">
            {[
              ["Antigravity LS", antigravityLs ? "connected" : "standby", antigravityLs],
              ["Orbiter CUA", orbiterCua ? "detected" : "standby", orbiterCua],
              ["Session Tokens", totalTokens.toLocaleString(), true],
              ["SSE Stream", sseStatus, sseStatus === "live"],
            ].map(([label, val, ok]) => (
              <div
                key={String(label)}
                className="rounded-lg border border-white/10 bg-[#0A0A0C] px-2.5 py-2"
              >
                <div className="text-[10px] text-zinc-500">{label}</div>
                <div className="mt-0.5 flex items-center gap-1.5 font-mono text-[11.5px] text-zinc-200 tabular-nums">
                  <span
                    className={`h-1.5 w-1.5 rounded-full ${
                      ok ? "bg-emerald-400" : "bg-zinc-600"
                    }`}
                  />
                  {val}
                </div>
              </div>
            ))}
          </div>

          <div className="flex items-center justify-between rounded-lg border border-white/10 bg-[#0A0A0C] px-3 py-2 text-[11.5px]">
            <span className="text-zinc-400">Routing</span>
            <select
              value={routing}
              onChange={(e) => onChangeRouting(e.target.value)}
              className="rounded border border-white/10 bg-[#151519] px-2 py-0.5 font-mono text-[11px] text-zinc-200 focus:outline-none"
            >
              <option value="role-based">role-based</option>
              <option value="failover">failover</option>
              <option value="least-loaded">least-loaded</option>
              <option value="round-robin">round-robin</option>
            </select>
          </div>

          <div>
            <div className="mb-2 text-[10px] font-medium tracking-[0.08em] text-zinc-500 uppercase">
              Subscriptions ({subscriptions.length})
            </div>
            <div className="space-y-2">
              {subscriptions.map((s) => {
                const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
                const pct = Math.min(100, Math.round((tok / 128000) * 100));
                return (
                  <div
                    key={s.name}
                    className="rounded-lg border border-white/10 bg-[#0A0A0C] p-2.5"
                  >
                    <div className="flex items-center justify-between gap-2">
                      <span className="truncate text-[12px] font-medium text-zinc-200">
                        {s.label}
                      </span>
                      <span className="flex items-center gap-1 font-mono text-[10px] text-zinc-400">
                        <span
                          className={`h-1.5 w-1.5 rounded-full ${
                            s.status === "ready"
                              ? "bg-emerald-400"
                              : s.status === "busy"
                                ? "animate-pulse bg-orange-400"
                                : "bg-amber-400"
                          }`}
                        />
                        {s.status}
                      </span>
                    </div>
                    <div className="mt-2 h-1 w-full overflow-hidden rounded-full bg-white/10">
                      <div
                        className="h-full rounded-full bg-orange-500/90"
                        style={{ width: `${Math.max(2, pct)}%` }}
                      />
                    </div>
                    <div className="mt-1.5 flex items-center justify-between font-mono text-[10.5px] text-zinc-500 tabular-nums">
                      <span>{s.model}</span>
                      <span>
                        {tok.toLocaleString()} tok · {s.total_requests} req
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      )}

      {/* INTEGRATED CHROMIUM BROWSER & EXTENSION BRIDGE */}
      {tab === "browser" && (
        <div className="flex flex-1 flex-col gap-2.5 overflow-hidden p-3">
          <form
            onSubmit={(e) => {
              e.preventDefault();
              const normalized = /^https?:\/\//i.test(urlInput.trim())
                ? urlInput.trim()
                : `https://${urlInput.trim()}`;
              setUrlInput(normalized);
              syncBounds("navigate", normalized);
              onBrowserNavigate(normalized);
            }}
            className="flex items-center gap-1"
          >
            <button
              type="button"
              onClick={() => api.nativeBrowser({ action: "back" }).catch(() => {})}
              title="Back"
              className="rounded-md border border-white/10 bg-[#0A0A0C] p-1 text-zinc-400 hover:text-zinc-100"
            >
              <ArrowLeft className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => api.nativeBrowser({ action: "forward" }).catch(() => {})}
              title="Forward"
              className="rounded-md border border-white/10 bg-[#0A0A0C] p-1 text-zinc-400 hover:text-zinc-100"
            >
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => api.nativeBrowser({ action: "reload" }).catch(() => {})}
              title="Reload"
              className="rounded-md border border-white/10 bg-[#0A0A0C] p-1 text-zinc-400 hover:text-zinc-100"
            >
              <RotateCw className="h-3.5 w-3.5" />
            </button>
            <input
              type="text"
              value={urlInput}
              onChange={(e) => setUrlInput(e.target.value)}
              placeholder="https://google.com"
              className="min-w-0 flex-1 rounded-md border border-white/10 bg-[#0A0A0C] px-2 py-1 font-mono text-[11px] text-zinc-200 focus:border-white/25 focus:outline-none"
            />
            <button
              type="submit"
              className="rounded-md bg-zinc-100 px-2.5 py-1 text-[11px] font-medium text-[#0A0A0C] transition hover:bg-white"
            >
              Go
            </button>
          </form>

          <div className="rounded-lg border border-white/10 bg-[#0A0A0C] p-2.5">
            <div className="flex items-center justify-between">
              <span className="text-[11px] font-medium text-zinc-300">
                Chrome Extension Bridge
              </span>
              <span className="flex items-center gap-1 font-mono text-[10px] text-zinc-400">
                <span
                  className={`h-1.5 w-1.5 rounded-full ${
                    browser?.connected ? "bg-emerald-400" : "bg-zinc-600"
                  }`}
                />
                {browser?.connected ? "connected" : "standby"}
              </span>
            </div>
            <div className="mt-1 truncate font-mono text-[10.5px] text-zinc-500">
              {browser?.connected
                ? `${browser.title || "Active Tab"} — ${browser.url}`
                : "Load extension/ in chrome://extensions"}
            </div>
            <div className="mt-2 flex flex-wrap gap-1.5">
              <button
                type="button"
                onClick={onBrowserRead}
                className="inline-flex items-center gap-1 rounded border border-white/10 bg-[#151519] px-2 py-1 text-[10.5px] text-zinc-300 hover:bg-[#1C1C22]"
              >
                <RefreshCw className="h-3 w-3" /> Read Tab
              </button>
              <button
                type="button"
                onClick={() => api.sendBrowserCommand({ action: "dom_map" }).catch(() => {})}
                className="inline-flex items-center gap-1 rounded border border-white/10 bg-[#151519] px-2 py-1 text-[10.5px] text-zinc-300 hover:bg-[#1C1C22]"
              >
                DOM [1..N]{browser?.dom_elements?.length ? ` (${browser.dom_elements.length})` : ""}
              </button>
              <button
                type="button"
                onClick={onBrowserShot}
                className="inline-flex items-center gap-1 rounded border border-white/10 bg-[#151519] px-2 py-1 text-[10.5px] text-zinc-300 hover:bg-[#1C1C22]"
              >
                <Camera className="h-3 w-3" /> Shot
              </button>
              <button
                type="button"
                onClick={() => onBrowserAttach(urlInput)}
                className="inline-flex items-center gap-1 rounded border border-orange-500/40 bg-orange-500/15 px-2 py-1 text-[10.5px] text-orange-300 hover:bg-orange-500/25"
              >
                <Paperclip className="h-3 w-3" /> Attach
              </button>
            </div>
          </div>

          {browser?.screenshot_data_url && (
            <img
              src={browser.screenshot_data_url}
              alt="Connected tab"
              className="max-h-32 w-full rounded-lg border border-white/10 object-cover"
            />
          )}

          <div
            ref={viewportRef}
            className="flex-1 overflow-hidden rounded-lg border border-white/10 bg-[#0A0A0C]"
          >
            {fallbackSrc && !nativeActive ? (
              <iframe
                src={fallbackSrc}
                title="Integrated Chromium Preview"
                sandbox="allow-scripts allow-forms allow-same-origin allow-popups"
                className="h-full w-full border-0 bg-white"
              />
            ) : (
              <div className="flex h-full items-center justify-center p-4 text-center text-[11.5px] text-zinc-500">
                {nativeActive
                  ? "Native Chromium WebView2 active"
                  : "Enter any URL (google.com, github.com, localhost) and press Go to open in native Chromium WebView2."}
              </div>
            )}
          </div>
        </div>
      )}

      {/* LIVE STEPS */}
      {tab === "steps" && (
        <div className="flex-1 space-y-1.5 overflow-y-auto p-3 font-mono text-[11px]">
          {events.length === 0 ? (
            <div className="p-2 text-zinc-600">No events yet.</div>
          ) : (
            events.slice(0, 40).map((e, idx) => (
              <div
                key={e.id ?? idx}
                className="rounded-lg border border-white/10 bg-[#0A0A0C] px-2.5 py-2"
              >
                <div className="flex items-center justify-between text-[10px]">
                  <span className="font-semibold text-orange-400">[{e.kind}]</span>
                  <span className="text-zinc-600">
                    {(e.timestamp || e.created_at || "").slice(11, 19)}
                  </span>
                </div>
                <div className="mt-1 break-words text-zinc-300">{e.message}</div>
              </div>
            ))
          )}
        </div>
      )}

      {/* FILES / DIFF */}
      {tab === "diff" && (
        <div className="flex-1 space-y-2 overflow-y-auto p-3">
          {worktrees.length === 0 ? (
            <div className="p-2 text-[12px] text-zinc-600">
              No active git worktrees.
            </div>
          ) : (
            worktrees.map((w) => (
              <div
                key={w.path}
                className="rounded-lg border border-white/10 bg-[#0A0A0C] p-2.5"
              >
                <div className="truncate font-mono text-[11.5px] font-medium text-zinc-200">
                  {w.branch || "(detached)"}
                </div>
                <div className="mt-1 truncate font-mono text-[10.5px] text-zinc-500">
                  {w.diff_stat || "working tree clean"}
                </div>
                <button
                  onClick={() => onViewDiff(w.path)}
                  className="mt-2 rounded border border-white/10 bg-[#151519] px-2 py-1 text-[11px] text-zinc-300 hover:bg-[#1C1C22]"
                >
                  Inspect Diff
                </button>
              </div>
            ))
          )}
        </div>
      )}
    </aside>
  );
}
