import { useCallback, useEffect, useRef, useState } from "react";
import { PanelRight, Minimize2, Square } from "lucide-react";
import { api } from "./lib/api";
import type {
  AgyConversation,
  AuxTab,
  HarnessState,
  LiveEvent,
  MainView,
  WorktreeInfo,
} from "./lib/types";
import { Sidebar } from "./components/Sidebar";
import { ChatCanvas } from "./components/ChatCanvas";
import { CommandComposer } from "./components/CommandComposer";
import { InspectorPane } from "./components/InspectorPane";
import { SubscriptionsView } from "./components/SubscriptionsView";
import { SwarmsView } from "./components/SwarmsView";
import { WorktreesView } from "./components/WorktreesView";
import { DetailModal, DispatchModal, LinkSubModal } from "./components/Modals";

export default function App() {
  const [data, setData] = useState<HarnessState | null>(null);
  const [agyConvs, setAgyConvs] = useState<AgyConversation[]>([]);
  const [worktrees, setWorktrees] = useState<WorktreeInfo[]>([]);
  const [events, setEvents] = useState<LiveEvent[]>([]);
  const [sseStatus, setSseStatus] = useState("connecting");

  const [view, setView] = useState<MainView>("chat");
  const [auxTab, setAuxTab] = useState<AuxTab>("quota");
  const [sidebarCollapsed, setSidebarCollapsed] = useState(false);
  const [auxOpen, setAuxOpen] = useState(true);
  const [activeChatId, setActiveChatId] = useState<string | null>(null);

  const [prompt, setPrompt] = useState("");
  const [selectedSub, setSelectedSub] = useState("");
  const [model, setModel] = useState("pro");
  const [role, setRole] = useState("coder");
  const [recipe, setRecipe] = useState("");
  const [useWorktree, setUseWorktree] = useState(false);
  const [sending, setSending] = useState(false);

  const [linkSubOpen, setLinkSubOpen] = useState(false);
  const [dispatchOpen, setDispatchOpen] = useState(false);
  const [detail, setDetail] = useState<{
    open: boolean;
    title: string;
    meta: string;
    content: string;
  }>({ open: false, title: "", meta: "", content: "" });

  const lastEscRef = useRef(0);

  const refreshAll = useCallback(async () => {
    try {
      const next = await api.getState();
      setData(next);
      setEvents((prev) => (prev.length ? prev : next.events || []));
      setActiveChatId((cur) => cur ?? next.chats[0]?.id ?? null);
    } catch {}
  }, []);

  const refreshAgy = useCallback(async () => {
    try {
      const res = await api.getAgyConversations();
      setAgyConvs(res.conversations || []);
    } catch {}
  }, []);

  const refreshWorktrees = useCallback(async () => {
    try {
      setWorktrees(await api.getWorktrees());
    } catch {}
  }, []);

  useEffect(() => {
    refreshAll();
    refreshAgy();
    refreshWorktrees();

    const es = new EventSource("/api/events");
    es.onopen = () => setSseStatus("live");
    es.onmessage = (msg) => {
      try {
        const ev = JSON.parse(msg.data) as LiveEvent;
        setEvents((prev) => [ev, ...prev].slice(0, 100));
        refreshAll();
      } catch {}
    };
    es.onerror = () => setSseStatus("reconnecting");
    return () => es.close();
  }, [refreshAll, refreshAgy, refreshWorktrees]);

  const activeChat =
    data?.chats.find((c) => c.id === activeChatId) ?? null;

  const handleNewChat = useCallback(async () => {
    const created = await api.createChat({
      subscription: selectedSub || null,
      model,
      agent_role: role,
    });
    setActiveChatId(created.id);
    setView("chat");
    await refreshAll();
  }, [selectedSub, model, role, refreshAll]);

  const handleSend = useCallback(
    async (overrideText?: string) => {
      const text = (overrideText ?? prompt).trim();
      if (!text || sending) return;
      setSending(true);
      if (overrideText === undefined) setPrompt("");
      try {
        if (text === "/compact") {
          if (activeChatId) {
            await api.compactChat(activeChatId);
            await refreshAll();
          }
          return;
        }
        let cid = activeChatId;
        if (!cid) {
          const created = await api.createChat({
            subscription: selectedSub || null,
            model,
            agent_role: role,
          });
          cid = created.id;
          setActiveChatId(cid);
        }
        await api.sendChatMessage(cid, {
          content: text,
          subscription: selectedSub || null,
          model,
          role,
          recipe: recipe || null,
          use_worktree: useWorktree,
        });
        setView("chat");
        await refreshAll();
      } finally {
        setSending(false);
      }
    },
    [
      prompt,
      sending,
      activeChatId,
      selectedSub,
      model,
      role,
      recipe,
      useWorktree,
      refreshAll,
    ]
  );

  // Global keyboard shortcuts (Ctrl+B sidebar, Ctrl+I inspector, N new chat, Esc×2 abort)
  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      const tag = document.activeElement?.tagName;
      const typing = tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT";
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "b") {
        e.preventDefault();
        setSidebarCollapsed((c) => !c);
        return;
      }
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "i") {
        e.preventDefault();
        setAuxOpen((o) => !o);
        return;
      }
      if (e.key === "Escape" && !typing) {
        const now = Date.now();
        if (now - lastEscRef.current < 600) {
          api.abortAll().then(refreshAll);
        }
        lastEscRef.current = now;
        return;
      }
      if (!typing && (e.key === "n" || e.key === "N")) {
        e.preventDefault();
        handleNewChat();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [handleNewChat, refreshAll]);

  const quota = data?.session_quota ?? {
    total_runs: 0,
    active_runs: 0,
    total_tokens_in: 0,
    total_tokens_out: 0,
    active_subscriptions: 0,
    healthy_subscriptions: 0,
  };
  const totalTok = (quota.total_tokens_in || 0) + (quota.total_tokens_out || 0);
  const ctxPct = activeChat?.context_pct ?? 0;

  return (
    <div className="flex h-dvh w-screen overflow-hidden bg-[#0A0A0C] text-zinc-100">
      <Sidebar
        collapsed={sidebarCollapsed}
        onToggleCollapse={() => setSidebarCollapsed((c) => !c)}
        view={view}
        onSwitchView={(v) => {
          setView(v);
          if (v === "worktrees") refreshWorktrees();
        }}
        chats={data?.chats || []}
        activeChatId={activeChatId}
        onSelectChat={(id) => {
          setActiveChatId(id);
          setView("chat");
        }}
        onDeleteChat={async (id) => {
          await api.deleteChat(id);
          if (activeChatId === id) setActiveChatId(null);
          refreshAll();
        }}
        onNewChat={handleNewChat}
        agyConvs={agyConvs}
        quota={quota}
        contextPct={ctxPct}
        routing={data?.routing || "role-based"}
        counts={{
          subs: data?.subscriptions.length || 0,
          runs: data?.runs.length || 0,
          wt: worktrees.length,
        }}
        onOpenLinkSub={() => setLinkSubOpen(true)}
        onOpenQuotaInspector={() => {
          setAuxOpen(true);
          setAuxTab("quota");
        }}
      />

      {/* CENTER WORKSPACE */}
      <main className="flex min-w-0 flex-1 flex-col bg-[#0A0A0C]">
        <header className="flex h-12 shrink-0 items-center justify-between gap-3 border-b border-white/10 bg-[#0E0E11] px-4">
          <div className="flex min-w-0 items-center gap-2.5">
            <h1 className="truncate text-[13px] font-medium text-zinc-100">
              {view === "chat"
                ? activeChat?.title || "New Conversation"
                : view === "subscriptions"
                  ? "Subscriptions"
                  : view === "swarms"
                    ? "Swarm Runs"
                    : "Git Worktrees"}
            </h1>
            <span
              title={data?.repo_path}
              className="hidden max-w-[220px] truncate rounded border border-white/10 bg-[#151519] px-2 py-0.5 font-mono text-[10.5px] text-zinc-500 md:inline"
            >
              {data?.repo_path || "."}
            </span>
          </div>

          <div className="flex shrink-0 items-center gap-1.5">
            <span className="rounded-full border border-white/10 bg-[#151519] px-2 py-0.5 font-mono text-[10.5px] text-zinc-400 tabular-nums">
              ctx {ctxPct}%
            </span>
            <button
              onClick={async () => {
                if (!activeChatId) return;
                await api.compactChat(activeChatId);
                refreshAll();
              }}
              title="Compact thread context (/compact)"
              className="inline-flex items-center gap-1 rounded-md border border-white/10 bg-[#151519] px-2 py-1 font-mono text-[11px] text-zinc-300 transition hover:bg-[#1D1D24]"
            >
              <Minimize2 className="h-3 w-3" /> /compact
            </button>
            <button
              onClick={async () => {
                await api.abortAll();
                refreshAll();
              }}
              title="Abort all active workers (Esc × 2)"
              className="inline-flex items-center gap-1 rounded-md border border-red-500/30 bg-red-500/10 px-2 py-1 text-[11px] font-medium text-red-400 transition hover:bg-red-500/20"
            >
              <Square className="h-2.5 w-2.5 fill-current" /> Stop
            </button>
            <button
              onClick={() => setAuxOpen((o) => !o)}
              title="Toggle inspector (Ctrl+I)"
              className={`inline-flex items-center gap-1 rounded-md border px-2 py-1 text-[11px] transition ${
                auxOpen
                  ? "border-white/20 bg-white/10 text-zinc-100"
                  : "border-white/10 bg-[#151519] text-zinc-400 hover:text-zinc-200"
              }`}
            >
              <PanelRight className="h-3.5 w-3.5" />
            </button>
          </div>
        </header>

        {view === "chat" && (
          <>
            <ChatCanvas
              chat={activeChat}
              onStarterPrompt={(p) => handleSend(p)}
              onOpenSubscriptions={() => setView("subscriptions")}
            />
            <CommandComposer
              value={prompt}
              onChange={setPrompt}
              onSend={() => handleSend()}
              subscriptions={data?.subscriptions || []}
              selectedSub={selectedSub}
              onSelectSub={setSelectedSub}
              model={model}
              onSelectModel={setModel}
              role={role}
              onSelectRole={setRole}
              recipes={data?.recipes || []}
              recipe={recipe}
              onSelectRecipe={setRecipe}
              useWorktree={useWorktree}
              onToggleWorktree={setUseWorktree}
              sending={sending}
            />
          </>
        )}

        {view === "subscriptions" && (
          <SubscriptionsView
            subscriptions={data?.subscriptions || []}
            onTestAll={async () => {
              const results = await api.testPool();
              const nextEvents: LiveEvent[] = results.map((r) => ({
                kind: r.healthy ? "ok" : "warn",
                message: `${r.profile} (${r.provider}): ${r.detail} [${r.latency_ms}ms]`,
                timestamp: new Date().toISOString(),
              }));
              setEvents((prev) => [...nextEvents, ...prev].slice(0, 100));
              setAuxOpen(true);
              setAuxTab("steps");
              refreshAll();
            }}
            onOpenAdd={() => setLinkSubOpen(true)}
            onLogin={async (name) => {
              const res = await api.loginSubscription(name);
              setEvents((prev) => [
                {
                  kind: "auth",
                  message: res.message,
                  timestamp: new Date().toISOString(),
                },
                ...prev,
              ]);
              setAuxOpen(true);
              setAuxTab("steps");
            }}
            onToggle={async (name) => {
              await api.toggleSubscription(name);
              refreshAll();
            }}
            onDelete={async (name) => {
              await api.deleteSubscription(name);
              refreshAll();
            }}
          />
        )}

        {view === "swarms" && (
          <SwarmsView
            runs={data?.runs || []}
            onInspect={async (id) => {
              const r = await api.getRun(id);
              setDetail({
                open: true,
                title: r.title,
                meta: `${r.status} · ${r.subscription || "auto"} · ${r.model || "-"} · ${r.latency_ms}ms`,
                content: r.output || r.error || "",
              });
            }}
            onAbort={async (id) => {
              await api.abortRun(id);
              refreshAll();
            }}
            onOpenDispatch={() => setDispatchOpen(true)}
          />
        )}

        {view === "worktrees" && (
          <WorktreesView
            worktrees={worktrees}
            onRefresh={refreshWorktrees}
            onDiff={async (p) => {
              const res = await api.getWorktreeDiff(p);
              setDetail({
                open: true,
                title: "Worktree Diff",
                meta: p,
                content: res.diff || "No uncommitted changes.",
              });
            }}
            onMerge={async (branch) => {
              await api.mergeWorktree(branch);
              refreshWorktrees();
            }}
            onRemove={async (p, b) => {
              await api.removeWorktree(p, b);
              refreshWorktrees();
            }}
          />
        )}
      </main>

      <InspectorPane
        open={auxOpen}
        tab={auxTab}
        onSelectTab={(t) => {
          setAuxTab(t);
          if (t === "diff") refreshWorktrees();
        }}
        antigravityLs={Boolean(data?.antigravity_ls)}
        orbiterCua={Boolean(data?.orbiter_cua)}
        sseStatus={sseStatus}
        totalTokens={totalTok}
        subscriptions={data?.subscriptions || []}
        routing={data?.routing || "role-based"}
        onChangeRouting={async (r) => {
          await api.setRouting(r);
          refreshAll();
        }}
        events={events}
        worktrees={worktrees}
        onViewDiff={async (p) => {
          const res = await api.getWorktreeDiff(p);
          setDetail({
            open: true,
            title: "Worktree Diff",
            meta: p,
            content: res.diff || "No uncommitted changes.",
          });
        }}
        browser={data?.browser}
        onBrowserNavigate={async (url) => {
          if (data?.browser?.connected) {
            await api.sendBrowserCommand({ action: "navigate", url });
          }
        }}
        onBrowserRead={async () => {
          await api.sendBrowserCommand({ action: "read_page" });
          setTimeout(refreshAll, 900);
        }}
        onBrowserShot={async () => {
          await api.sendBrowserCommand({ action: "screenshot" });
          setTimeout(refreshAll, 900);
        }}
        onBrowserAttach={(fallbackUrl) => {
          const b = data?.browser;
          const url = b?.url || fallbackUrl;
          const title = b?.title || "Browser Page";
          const snippet = (b?.selection || b?.text_preview || "").slice(0, 1200);
          setPrompt(
            (prev) =>
              `[Browser Context]\nTitle: ${title}\nURL: ${url}\n${
                snippet ? `Content:\n${snippet}\n` : ""
              }\n${prev}`
          );
          setView("chat");
        }}
      />

      <LinkSubModal
        open={linkSubOpen}
        onClose={() => setLinkSubOpen(false)}
        onSubmit={async (body) => {
          await api.addSubscription(body);
          refreshAll();
        }}
      />

      <DispatchModal
        open={dispatchOpen}
        onClose={() => setDispatchOpen(false)}
        subscriptions={data?.subscriptions || []}
        recipes={data?.recipes || []}
        onSubmit={async (body) => {
          await api.createRun(body);
          setView("swarms");
          refreshAll();
        }}
      />

      <DetailModal
        open={detail.open}
        title={detail.title}
        meta={detail.meta}
        content={detail.content}
        onClose={() => setDetail((d) => ({ ...d, open: false }))}
      />
    </div>
  );
}
