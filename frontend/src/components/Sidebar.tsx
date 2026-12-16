import {
  Activity,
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

interface SidebarProps {
  collapsed: boolean;
  onToggleCollapse: () => void;
  view: MainView;
  onSwitchView: (v: MainView) => void;
  chats: ChatThread[];
  activeChatId: string | null;
  onSelectChat: (id: string) => void;
  onDeleteChat: (id: string) => void;
  onNewChat: () => void;
  agyConvs: AgyConversation[];
  quota: SessionQuota;
  contextPct: number;
  routing: string;
  counts: { subs: number; runs: number; wt: number };
  onOpenLinkSub: () => void;
  onOpenQuotaInspector: () => void;
}

export function Sidebar({
  collapsed,
  onToggleCollapse,
  view,
  onSwitchView,
  chats,
  activeChatId,
  onSelectChat,
  onDeleteChat,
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

  if (collapsed) {
    return (
      <aside className="flex h-full w-14 shrink-0 flex-col items-center justify-between border-r border-white/10 bg-[#121215] py-3">
        <div className="flex flex-col items-center gap-2">
          <button
            onClick={onToggleCollapse}
            title="Expand sidebar (Ctrl+B)"
            className="flex h-8 w-8 items-center justify-center rounded-lg text-zinc-400 transition hover:bg-white/5 hover:text-zinc-100"
          >
            <PanelLeftOpen className="h-4 w-4" />
          </button>
          <button
            onClick={onNewChat}
            title="New conversation (N)"
            className="flex h-8 w-8 items-center justify-center rounded-lg bg-orange-500/15 text-orange-400 ring-1 ring-orange-500/30 transition hover:bg-orange-500/25"
          >
            <Plus className="h-4 w-4" />
          </button>
          <div className="my-1 h-px w-6 bg-white/10" />
          {(
            [
              ["chat", MessageSquare, "Chat"],
              ["subscriptions", KeyRound, "Subscriptions"],
              ["swarms", Activity, "Runs"],
              ["worktrees", GitBranch, "Worktrees"],
            ] as const
          ).map(([id, Icon, label]) => (
            <button
              key={id}
              onClick={() => onSwitchView(id)}
              title={label}
              className={`flex h-8 w-8 items-center justify-center rounded-lg transition ${
                view === id
                  ? "bg-white/10 text-zinc-100"
                  : "text-zinc-500 hover:bg-white/5 hover:text-zinc-300"
              }`}
            >
              <Icon className="h-4 w-4" />
            </button>
          ))}
        </div>
        <button
          onClick={onOpenQuotaInspector}
          title={`${quota.healthy_subscriptions}/${quota.active_subscriptions} ready · ${totalTok.toLocaleString()} tok`}
          className="flex h-8 w-8 items-center justify-center rounded-lg border border-white/10 bg-[#0A0A0C]"
        >
          <span className="h-2 w-2 rounded-full bg-emerald-400" />
        </button>
      </aside>
    );
  }

  return (
    <aside className="flex h-full w-[264px] shrink-0 flex-col border-r border-white/10 bg-[#121215] select-none">
      {/* Header */}
      <div className="flex h-12 shrink-0 items-center justify-between border-b border-white/10 px-3.5">
        <div className="flex items-center gap-2.5">
          <span className="relative flex h-5 w-5 items-center justify-center rounded-full border border-orange-500/80 bg-[#0A0A0C]">
            <span className="h-2 w-2 rounded-full bg-zinc-100" />
          </span>
          <div className="leading-none">
            <div className="text-[12px] font-semibold tracking-[0.09em] text-zinc-100">
              ORBITER
            </div>
            <div className="mt-0.5 font-mono text-[10px] text-zinc-500">
              HARNESS · v0.4
            </div>
          </div>
        </div>
        <button
          onClick={onToggleCollapse}
          title="Collapse sidebar (Ctrl+B)"
          className="flex h-7 w-7 items-center justify-center rounded-md text-zinc-500 transition hover:bg-white/5 hover:text-zinc-200"
        >
          <PanelLeftClose className="h-4 w-4" />
        </button>
      </div>

      {/* Primary Action + Section Nav */}
      <div className="flex shrink-0 flex-col gap-2.5 p-3">
        <button
          onClick={onNewChat}
          className="flex w-full items-center justify-between rounded-lg border border-white/10 bg-[#18181D] px-3 py-2 text-[12.5px] font-medium text-zinc-100 transition hover:border-orange-500/40 hover:bg-[#1E1E24]"
        >
          <span className="flex items-center gap-2">
            <Plus className="h-3.5 w-3.5 text-orange-400" />
            New Conversation
          </span>
          <kbd className="rounded border border-white/10 bg-[#0A0A0C] px-1.5 py-0.5 font-mono text-[10px] text-zinc-500">
            N
          </kbd>
        </button>

        <nav className="grid grid-cols-4 gap-1 rounded-lg border border-white/10 bg-[#0A0A0C] p-1">
          {(
            [
              ["chat", MessageSquare, "Chat", null],
              ["subscriptions", KeyRound, "Subs", counts.subs],
              ["swarms", Activity, "Runs", counts.runs],
              ["worktrees", GitBranch, "Git", counts.wt],
            ] as const
          ).map(([id, Icon, label, count]) => (
            <button
              key={id}
              onClick={() => onSwitchView(id)}
              className={`flex flex-col items-center justify-center gap-0.5 rounded-md py-1.5 text-[10.5px] font-medium transition ${
                view === id
                  ? "bg-[#1A1A20] text-zinc-100 ring-1 ring-white/10"
                  : "text-zinc-500 hover:text-zinc-300"
              }`}
            >
              <Icon className="h-3.5 w-3.5" />
              <span className="flex items-center gap-1">
                {label}
                {count !== null && (
                  <span className="font-mono text-[9.5px] text-zinc-500">
                    {count}
                  </span>
                )}
              </span>
            </button>
          ))}
        </nav>
      </div>

      {/* Scrollable Conversations */}
      <div className="flex-1 overflow-y-auto px-2.5 pb-2">
        <div className="px-2 pb-1.5 pt-1 text-[10px] font-medium tracking-[0.08em] text-zinc-500 uppercase">
          Sessions
        </div>
        <div className="flex flex-col gap-0.5">
          {chats.length === 0 ? (
            <div className="px-2 py-2 text-[12px] text-zinc-600">
              No sessions yet.
            </div>
          ) : (
            chats.map((c) => {
              const active = c.id === activeChatId && view === "chat";
              return (
                <div
                  key={c.id}
                  onClick={() => onSelectChat(c.id)}
                  className={`group flex cursor-pointer items-center justify-between gap-2 rounded-lg px-2.5 py-2 text-[12.5px] transition ${
                    active
                      ? "bg-white/[0.07] text-zinc-100 ring-1 ring-white/10"
                      : "text-zinc-400 hover:bg-white/[0.04] hover:text-zinc-200"
                  }`}
                >
                  <span className="truncate">{c.title}</span>
                  <button
                    onClick={(e) => {
                      e.stopPropagation();
                      onDeleteChat(c.id);
                    }}
                    title="Delete session"
                    className="opacity-0 transition hover:text-red-400 group-hover:opacity-100"
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                  </button>
                </div>
              );
            })
          )}
        </div>

        {/* Antigravity Synced */}
        <details className="mt-4 group" open>
          <summary className="flex cursor-pointer list-none items-center justify-between px-2 py-1 text-[10px] font-medium tracking-[0.08em] text-zinc-500 uppercase">
            <span>Antigravity Synced</span>
            <span className="font-mono text-[10px] text-zinc-600">
              {agyConvs.length}
            </span>
          </summary>
          <div className="mt-1 flex flex-col gap-0.5">
            {agyConvs.slice(0, 7).map((c, idx) => {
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
                  className="flex items-center justify-between gap-2 rounded-md px-2.5 py-1.5 text-[11.5px] text-zinc-500"
                >
                  <span className="truncate">{title}</span>
                  <span
                    className={`h-1.5 w-1.5 shrink-0 rounded-full ${
                      running ? "animate-pulse bg-orange-400" : "bg-zinc-700"
                    }`}
                  />
                </div>
              );
            })}
          </div>
        </details>
      </div>

      {/* Bottom Session Quota Card */}
      <div className="shrink-0 border-t border-white/10 p-2.5">
        <div className="rounded-lg border border-white/10 bg-[#0A0A0C] p-2.5">
          <div className="flex items-center justify-between text-[11px]">
            <span className="font-medium text-zinc-300">Session Quota</span>
            <span className="flex items-center gap-1.5 font-mono text-[10.5px] text-emerald-400 tabular-nums">
              <span className="h-1.5 w-1.5 rounded-full bg-emerald-400" />
              {quota.healthy_subscriptions ?? 0}/{quota.active_subscriptions ?? 0} ready
            </span>
          </div>
          <div className="mt-2 h-1 w-full overflow-hidden rounded-full bg-white/10">
            <div
              className="h-full rounded-full bg-orange-500 transition-all duration-300"
              style={{ width: `${Math.min(100, Math.max(4, contextPct))}%` }}
            />
          </div>
          <div className="mt-1.5 flex items-center justify-between font-mono text-[10.5px] text-zinc-500 tabular-nums">
            <span>{totalTok.toLocaleString()} tok</span>
            <span>{routing}</span>
          </div>
          <div className="mt-2 grid grid-cols-2 gap-1.5">
            <button
              onClick={onOpenLinkSub}
              className="rounded-md border border-white/10 bg-[#151519] px-2 py-1 text-[11px] font-medium text-zinc-200 transition hover:border-white/20 hover:bg-[#1C1C22]"
            >
              + Link Account
            </button>
            <button
              onClick={onOpenQuotaInspector}
              className="rounded-md border border-white/10 bg-[#151519] px-2 py-1 text-[11px] font-medium text-zinc-400 transition hover:border-white/20 hover:text-zinc-200"
            >
              Quota Details
            </button>
          </div>
        </div>
      </div>
    </aside>
  );
}
