import {
  Activity,
  ChevronRight,
  GitBranch,
  KeyRound,
  MessageSquare,
  PanelLeftClose,
  PanelLeftOpen,
  Plus,
  Trash2,
} from "lucide-react";
import type {
  AgyConversation,
  ChatThread,
  MainView,
  SessionQuota,
} from "../lib/types";
import { Button, SectionHeader, StatusDot } from "./ui";

interface SidebarProps {
  collapsed: boolean;
  onToggleCollapse: () => void;
  view: MainView;
  onSwitchView: (v: MainView) => void;
  chats: ChatThread[];
  activeChatId: string | null;
  onSelectChat: (id: string) => void;
  onRequestDeleteChat: (chat: ChatThread) => void;
  onNewChat: () => void;
  agyConvs: AgyConversation[];
  quota: SessionQuota;
  contextPct: number;
  routing: string;
  counts: { subs: number; runs: number; wt: number };
  onOpenLinkSub: () => void;
  onOpenQuotaInspector: () => void;
}

const NAV_ITEMS: {
  id: MainView;
  label: string;
  icon: typeof MessageSquare;
  countKey?: "subs" | "runs" | "wt";
}[] = [
  { id: "chat", label: "Chat", icon: MessageSquare },
  { id: "subscriptions", label: "Subscriptions", icon: KeyRound, countKey: "subs" },
  { id: "swarms", label: "Runs", icon: Activity, countKey: "runs" },
  { id: "worktrees", label: "Worktrees", icon: GitBranch, countKey: "wt" },
];

export function Sidebar({
  collapsed,
  onToggleCollapse,
  view,
  onSwitchView,
  chats,
  activeChatId,
  onSelectChat,
  onRequestDeleteChat,
  onNewChat,
  agyConvs,
  quota,
  contextPct,
  routing,
  counts,
  onOpenLinkSub,
  onOpenQuotaInspector,
}: SidebarProps) {
  const totalTok = (quota.total_tokens_in || 0) + (quota.total_tokens_out || 0);
  const healthy = quota.healthy_subscriptions ?? 0;
  const active = quota.active_subscriptions ?? 0;

  if (collapsed) {
    return (
      <aside className="flex h-full w-[52px] shrink-0 flex-col items-center justify-between border-r border-[var(--border-subtle)] bg-[var(--bg-subtle)] py-2.5 select-none">
        <div className="flex flex-col items-center gap-1.5">
          <button
            type="button"
            onClick={onToggleCollapse}
            title="Expand sidebar (Ctrl+B)"
            aria-label="Expand sidebar"
            className="flex h-8 w-8 items-center justify-center rounded-[var(--radius-md)] text-[var(--text-secondary)] transition hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
          >
            <PanelLeftOpen className="h-4 w-4" />
          </button>
          <button
            type="button"
            onClick={onNewChat}
            title="New conversation (N)"
            aria-label="New conversation"
            className="flex h-8 w-8 items-center justify-center rounded-[var(--radius-md)] bg-[var(--accent-muted)] text-[var(--accent)] transition hover:bg-[rgba(100,137,245,0.22)]"
          >
            <Plus className="h-4 w-4" />
          </button>
          <div className="my-1.5 h-px w-6 bg-[var(--border-subtle)]" />
          {NAV_ITEMS.map(({ id, label, icon: Icon }) => {
            const isActive = view === id;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onSwitchView(id)}
                title={label}
                aria-label={label}
                aria-current={isActive ? "page" : undefined}
                className={`relative flex h-8 w-8 items-center justify-center rounded-[var(--radius-md)] transition ${
                  isActive
                    ? "bg-[var(--bg-elevated)] text-[var(--text-primary)]"
                    : "text-[var(--text-tertiary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-secondary)]"
                }`}
              >
                {isActive && (
                  <span className="absolute left-0 top-1.5 bottom-1.5 w-[2px] rounded-r bg-[var(--accent)]" />
                )}
                <Icon className="h-4 w-4" />
              </button>
            );
          })}
        </div>

        <button
          type="button"
          onClick={onOpenQuotaInspector}
          title={`Pool ${healthy}/${active} ready · ${totalTok.toLocaleString()} tok`}
          aria-label="Open quota inspector"
          className="flex h-8 w-8 items-center justify-center rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] transition hover:border-[var(--border-strong)]"
        >
          <StatusDot tone={healthy > 0 ? "success" : "warning"} />
        </button>
      </aside>
    );
  }

  return (
    <aside className="flex h-full w-[248px] shrink-0 flex-col border-r border-[var(--border-subtle)] bg-[var(--bg-subtle)] select-none">
      {/* Brand Header */}
      <div className="flex h-11 shrink-0 items-center justify-between border-b border-[var(--border-subtle)] px-3">
        <div className="flex items-center gap-2">
          <span className="flex h-5 w-5 items-center justify-center rounded-[5px] border border-[var(--accent-border)] bg-[var(--accent-muted)]">
            <span className="h-2 w-2 rounded-full bg-[var(--accent)]" />
          </span>
          <span className="text-[12px] font-semibold tracking-[0.08em] text-[var(--text-primary)]">
            ORBITER
          </span>
          <span className="rounded-[4px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-1.5 py-0.5 font-mono text-[9.5px] text-[var(--text-tertiary)]">
            v0.5
          </span>
        </div>
        <button
          type="button"
          onClick={onToggleCollapse}
          title="Collapse sidebar (Ctrl+B)"
          aria-label="Collapse sidebar"
          className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] text-[var(--text-tertiary)] transition hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
        >
          <PanelLeftClose className="h-3.5 w-3.5" />
        </button>
      </div>

      {/* New Session + Primary Navigation */}
      <div className="shrink-0 space-y-2 border-b border-[var(--border-muted)] p-2.5">
        <button
          type="button"
          onClick={onNewChat}
          className="flex h-8 w-full items-center justify-between rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-2.5 text-[12px] font-medium text-[var(--text-primary)] transition hover:border-[var(--border-strong)] hover:bg-[var(--bg-hover)]"
        >
          <span className="flex items-center gap-2">
            <Plus className="h-3.5 w-3.5 text-[var(--accent)]" />
            New Session
          </span>
          <kbd className="rounded-[4px] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-1.5 py-0.5 font-mono text-[9.5px] text-[var(--text-tertiary)]">
            N
          </kbd>
        </button>

        <nav aria-label="Primary navigation" className="flex flex-col gap-0.5">
          {NAV_ITEMS.map(({ id, label, icon: Icon, countKey }) => {
            const isActive = view === id;
            const count = countKey ? counts[countKey] : undefined;
            return (
              <button
                key={id}
                type="button"
                onClick={() => onSwitchView(id)}
                aria-current={isActive ? "page" : undefined}
                className={`relative flex h-8 w-full items-center justify-between rounded-[var(--radius-md)] px-2.5 text-[12.5px] transition ${
                  isActive
                    ? "bg-[var(--bg-elevated)] font-medium text-[var(--text-primary)]"
                    : "text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
                }`}
              >
                {isActive && (
                  <span className="absolute left-0 top-1.5 bottom-1.5 w-[2px] rounded-r bg-[var(--accent)]" />
                )}
                <span className="flex items-center gap-2">
                  <Icon
                    className={`h-3.5 w-3.5 ${
                      isActive ? "text-[var(--accent)]" : "text-[var(--text-tertiary)]"
                    }`}
                  />
                  <span>{label}</span>
                </span>
                {count !== undefined && (
                  <span className="font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
                    {count}
                  </span>
                )}
              </button>
            );
          })}
        </nav>
      </div>

      {/* Scrollable Sessions + Antigravity Synced */}
      <div className="flex-1 overflow-y-auto px-2.5 py-2.5">
        <SectionHeader title="Recent Sessions" count={chats.length} className="mb-1.5 px-1.5" />
        <div className="flex flex-col gap-0.5">
          {chats.length === 0 ? (
            <div className="px-2 py-2 text-[11.5px] text-[var(--text-tertiary)]">
              No sessions yet. Press N to start.
            </div>
          ) : (
            chats.map((c) => {
              const isSelected = c.id === activeChatId && view === "chat";
              return (
                <div
                  key={c.id}
                  onClick={() => onSelectChat(c.id)}
                  className={`group flex cursor-pointer items-center justify-between gap-2 rounded-[var(--radius-md)] px-2 py-1.5 text-[12px] transition ${
                    isSelected
                      ? "bg-[var(--bg-elevated)] text-[var(--text-primary)]"
                      : "text-[var(--text-secondary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
                  }`}
                >
                  <span className="truncate">{c.title}</span>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      onRequestDeleteChat(c);
                    }}
                    title="Delete session"
                    aria-label={`Delete ${c.title}`}
                    className="rounded p-0.5 text-[var(--text-tertiary)] opacity-0 transition hover:text-[var(--status-error)] group-hover:opacity-100"
                  >
                    <Trash2 className="h-3 w-3" />
                  </button>
                </div>
              );
            })
          )}
        </div>

        <details className="group mt-4" open>
          <summary className="flex cursor-pointer list-none items-center justify-between px-1.5 py-1 text-[10px] font-semibold tracking-[0.08em] text-[var(--text-tertiary)] uppercase">
            <span className="flex items-center gap-1">
              <ChevronRight className="h-3 w-3 transition-transform group-open:rotate-90" />
              Antigravity Synced
            </span>
            <span className="font-mono font-normal tabular-nums">{agyConvs.length}</span>
          </summary>
          <div className="mt-1 flex flex-col gap-0.5">
            {agyConvs.length === 0 ? (
              <div className="px-2 py-1 text-[11px] text-[var(--text-tertiary)]">
                No synced sessions
              </div>
            ) : (
              agyConvs.slice(0, 7).map((c, idx) => {
                const title =
                  c.annotations?.title ||
                  c.state?.summary ||
                  c.id?.slice(0, 12) ||
                  "Session";
                const running = c.state?.runState === "RUN_STATE_RUNNING";
                return (
                  <div
                    key={c.id || idx}
                    title={c.id}
                    className="flex items-center justify-between gap-2 rounded-[var(--radius-sm)] px-2 py-1 text-[11.5px] text-[var(--text-tertiary)]"
                  >
                    <span className="truncate">{title}</span>
                    <StatusDot tone={running ? "info" : "neutral"} pulse={running} />
                  </div>
                );
              })
            )}
          </div>
        </details>
      </div>

      {/* Flat Session Quota Footer (No Nested Card Chrome) */}
      <div className="shrink-0 border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-3 py-2.5">
        <div className="flex items-center justify-between text-[11px]">
          <span className="font-medium text-[var(--text-secondary)]">Session Quota</span>
          <span className="inline-flex items-center gap-1.5 font-mono text-[10.5px] tabular-nums text-[var(--text-primary)]">
            <StatusDot tone={healthy > 0 ? "success" : "warning"} />
            {healthy}/{active} ready
          </span>
        </div>
        <div className="mt-1.5 h-1 w-full overflow-hidden rounded-full bg-[var(--bg-elevated)]">
          <div
            className="h-full rounded-full bg-[var(--accent)] transition-all duration-200"
            style={{ width: `${Math.min(100, Math.max(3, contextPct))}%` }}
          />
        </div>
        <div className="mt-1.5 flex items-center justify-between font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
          <span>{totalTok.toLocaleString()} tok</span>
          <span>{routing}</span>
        </div>
        <div className="mt-2 flex items-center gap-1.5">
          <Button variant="secondary" size="xs" className="flex-1" onClick={onOpenLinkSub}>
            + Link Account
          </Button>
          <Button variant="ghost" size="xs" onClick={onOpenQuotaInspector}>
            Quota
          </Button>
        </div>
      </div>
    </aside>
  );
}
