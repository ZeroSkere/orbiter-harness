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
  Scan,
} from "lucide-react";
import { api } from "../lib/api";
import type {
  AuxTab,
  BrowserTabState,
  LiveEvent,
  ProfileSnapshot,
  WorktreeInfo,
} from "../lib/types";
import { Badge, Button, KeyValueRow, SectionHeader, StatusDot, statusToTone } from "./ui";

interface InspectorPaneProps {
  open: boolean;
  width: number;
  onResizeWidth: (w: number) => void;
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
  width,
  onResizeWidth,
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
    }, 40);
    const el = viewportRef.current;
    const ro = el
      ? new ResizeObserver(() => {
          if (nativeActive) syncBounds("bounds");
        })
      : null;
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
  }, [open, tab, nativeActive, width]);

  const startResize = (e: React.MouseEvent) => {
    e.preventDefault();
    const startX = e.clientX;
    const startW = width;
    const onMove = (ev: MouseEvent) => {
      const next = Math.min(560, Math.max(280, startW + (startX - ev.clientX)));
      onResizeWidth(next);
    };
    const onUp = () => {
      window.removeEventListener("mousemove", onMove);
      window.removeEventListener("mouseup", onUp);
    };
    window.addEventListener("mousemove", onMove);
    window.addEventListener("mouseup", onUp);
  };

  if (!open) return null;

  return (
    <aside
      style={{ width }}
      className="relative flex h-full shrink-0 flex-col border-l border-[var(--border-subtle)] bg-[var(--bg-subtle)]"
    >
      {/* Left drag-resize handle */}
      <div
        onMouseDown={startResize}
        title="Drag to resize inspector"
        className="absolute top-0 bottom-0 -left-[3px] z-20 w-[6px] cursor-col-resize transition hover:bg-[var(--accent)]/40"
      />

      {/* Tabs */}
      <div
        role="tablist"
        aria-label="Inspector sections"
        className="grid h-11 shrink-0 grid-cols-4 border-b border-[var(--border-subtle)] px-1.5"
      >
        {(
          [
            ["quota", Gauge, "Quota"],
            ["browser", Globe, "Browser"],
            ["steps", Activity, "Steps"],
            ["diff", FileDiff, "Files"],
          ] as const
        ).map(([id, Icon, label]) => {
          const active = tab === id;
          return (
            <button
              key={id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => onSelectTab(id)}
              className={`relative flex items-center justify-center gap-1.5 text-[11.5px] font-medium transition ${
                active
                  ? "text-[var(--text-primary)]"
                  : "text-[var(--text-tertiary)] hover:text-[var(--text-secondary)]"
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span>{label}</span>
              {active && (
                <span className="absolute right-2 bottom-0 left-2 h-[2px] rounded-t bg-[var(--accent)]" />
              )}
            </button>
          );
        })}
      </div>

      {/* TAB 1: QUOTA (Flat rows & sections — zero card-inside-card) */}
      {tab === "quota" && (
        <div className="flex-1 space-y-5 overflow-y-auto px-3.5 py-3.5">
          <section>
            <SectionHeader title="Runtime & Connections" className="mb-1.5" />
            <div>
              <KeyValueRow
                label="Antigravity LS"
                value={antigravityLs ? "connected" : "standby"}
                tone={antigravityLs ? "success" : "warning"}
              />
              <KeyValueRow
                label="Orbiter CLI / CUA"
                value={orbiterCua ? "detected" : "not found"}
                tone={orbiterCua ? "success" : "neutral"}
              />
              <KeyValueRow
                label="SSE Event Stream"
                value={sseStatus}
                tone={statusToTone(sseStatus)}
                pulse={sseStatus === "live"}
              />
              <KeyValueRow
                label="Session Tokens"
                value={totalTokens.toLocaleString()}
              />
              <div className="flex items-center justify-between gap-3 py-2 text-[12px]">
                <span className="text-[var(--text-secondary)]">Routing Policy</span>
                <select
                  value={routing}
                  onChange={(e) => onChangeRouting(e.target.value)}
                  className="h-6 rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 font-mono text-[11px] text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
                >
                  <option value="role-based">role-based</option>
                  <option value="failover">failover</option>
                  <option value="least-loaded">least-loaded</option>
                  <option value="round-robin">round-robin</option>
                </select>
              </div>
            </div>
          </section>

          <section>
            <SectionHeader
              title="Subscriptions"
              count={subscriptions.length}
              className="mb-2"
            />
            <div className="divide-y divide-[var(--border-muted)] border-t border-b border-[var(--border-muted)]">
              {subscriptions.map((s) => {
                const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
                const pct = Math.min(100, Math.round((tok / 128000) * 100));
                return (
                  <div key={s.name} className="space-y-1.5 py-2.5">
                    <div className="flex items-center justify-between gap-2">
                      <span className="truncate text-[12px] font-medium text-[var(--text-primary)]">
                        {s.label}
                      </span>
                      <Badge
                        tone={statusToTone(s.status)}
                        pulse={s.status === "busy"}
                      >
                        {s.status}
                      </Badge>
                    </div>
                    <div className="h-1 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
                      <div
                        className="h-full rounded-full bg-[var(--accent)]"
                        style={{ width: `${Math.max(2, pct)}%` }}
                      />
                    </div>
                    <div className="flex items-center justify-between font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
                      <span>{s.model}</span>
                      <span>
                        {tok.toLocaleString()} tok · {s.total_requests} req
                      </span>
                    </div>
                  </div>
                );
              })}
            </div>
          </section>
        </div>
      )}

      {/* TAB 2: BROWSER */}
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
              aria-label="Back"
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
            >
              <ArrowLeft className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => api.nativeBrowser({ action: "forward" }).catch(() => {})}
              title="Forward"
              aria-label="Forward"
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
            >
              <ArrowRight className="h-3.5 w-3.5" />
            </button>
            <button
              type="button"
              onClick={() => api.nativeBrowser({ action: "reload" }).catch(() => {})}
              title="Reload"
              aria-label="Reload"
              className="flex h-7 w-7 shrink-0 items-center justify-center rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
            >
              <RotateCw className="h-3.5 w-3.5" />
            </button>
            <input
              type="text"
              value={urlInput}
              onChange={(e) => setUrlInput(e.target.value)}
              placeholder="https://google.com"
              className="h-7 min-w-0 flex-1 rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 font-mono text-[11px] text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none"
            />
            <Button type="submit" variant="primary" size="sm">
              Go
            </Button>
          </form>

          {/* Compact Extension Bridge Strip (clean single-row actions) */}
          <div className="space-y-1.5 border-y border-[var(--border-muted)] py-2">
            <div className="flex items-center justify-between gap-2 text-[11px]">
              <span className="font-medium text-[var(--text-secondary)]">
                Extension Bridge
              </span>
              <Badge tone={browser?.connected ? "success" : "warning"}>
                {browser?.connected ? "connected" : "standby"}
              </Badge>
            </div>
            <div className="truncate font-mono text-[10.5px] text-[var(--text-tertiary)]">
              {browser?.connected
                ? `${browser.title || "Active Tab"} — ${browser.url}`
                : "Load extension/ in chrome://extensions"}
            </div>
            <div className="grid grid-cols-4 gap-1 pt-0.5">
              <Button variant="secondary" size="xs" onClick={onBrowserRead} title="Read active tab">
                <RefreshCw className="h-3 w-3" /> Read
              </Button>
              <Button
                variant="secondary"
                size="xs"
                onClick={() => api.sendBrowserCommand({ action: "dom_map" }).catch(() => {})}
                title="Map interactive DOM controls [1..N]"
              >
                <Scan className="h-3 w-3" /> DOM
              </Button>
              <Button variant="secondary" size="xs" onClick={onBrowserShot} title="Capture tab screenshot">
                <Camera className="h-3 w-3" /> Shot
              </Button>
              <Button
                variant="primary"
                size="xs"
                onClick={() => onBrowserAttach(urlInput)}
                title="Attach tab context to chat"
              >
                <Paperclip className="h-3 w-3" /> Attach
              </Button>
            </div>
          </div>

          {browser?.screenshot_data_url && (
            <img
              src={browser.screenshot_data_url}
              alt="Connected Chromium tab"
              className="max-h-32 w-full rounded-[var(--radius-md)] border border-[var(--border-subtle)] object-cover"
            />
          )}

          <div
            ref={viewportRef}
            className="flex-1 overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)]"
          >
            {fallbackSrc && !nativeActive ? (
              <iframe
                src={fallbackSrc}
                title="Integrated Chromium Preview"
                sandbox="allow-scripts allow-forms allow-same-origin allow-popups"
                className="h-full w-full border-0 bg-white"
              />
            ) : (
              <div className="flex h-full items-center justify-center p-4 text-center text-[11.5px] text-[var(--text-tertiary)]">
                {nativeActive
                  ? "Native Chromium WebView2 active"
                  : "Enter any URL and click Go to launch in native Chromium WebView2."}
              </div>
            )}
          </div>
        </div>
      )}

      {/* TAB 3: STEPS */}
      {tab === "steps" && (
        <div className="flex-1 overflow-y-auto px-3.5 py-3">
          <SectionHeader title="Execution Timeline" count={events.length} className="mb-2" />
          {events.length === 0 ? (
            <div className="py-6 text-center text-[12px] text-[var(--text-tertiary)]">
              No execution events yet.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-muted)] font-mono text-[11px]">
              {events.slice(0, 50).map((e, idx) => (
                <div key={e.id ?? idx} className="py-2">
                  <div className="flex items-center justify-between text-[10px]">
                    <span className="font-medium text-[var(--accent)]">[{e.kind}]</span>
                    <span className="tabular-nums text-[var(--text-tertiary)]">
                      {(e.timestamp || e.created_at || "").slice(11, 19)}
                    </span>
                  </div>
                  <div className="mt-0.5 break-words text-[var(--text-secondary)]">
                    {e.message}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}

      {/* TAB 4: FILES / WORKTREES */}
      {tab === "diff" && (
        <div className="flex-1 overflow-y-auto px-3.5 py-3">
          <SectionHeader title="Workspace Worktrees" count={worktrees.length} className="mb-2" />
          {worktrees.length === 0 ? (
            <div className="py-6 text-center text-[12px] text-[var(--text-tertiary)]">
              No git worktrees detected in workspace.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-muted)]">
              {worktrees.map((w) => (
                <div key={w.path} className="py-2.5">
                  <div className="flex items-center justify-between gap-2">
                    <span className="truncate font-mono text-[11.5px] font-medium text-[var(--text-primary)]">
                      {w.branch || "(detached)"}
                    </span>
                    <Button variant="ghost" size="xs" onClick={() => onViewDiff(w.path)}>
                      Diff
                    </Button>
                  </div>
                  <div className="mt-0.5 truncate font-mono text-[10.5px] text-[var(--text-tertiary)]">
                    {w.diff_stat || "working tree clean"}
                  </div>
                </div>
              ))}
            </div>
          )}
        </div>
      )}
    </aside>
  );
}
