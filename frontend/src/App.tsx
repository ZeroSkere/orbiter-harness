import { useCallback, useEffect, useRef, useState } from "react";
import { Folder, Minimize2, PanelRight, Square, X } from "lucide-react";
import { api } from "./lib/api";
import { loadPreferences, savePreferences } from "./lib/preferences";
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
import { Badge, Button, ConfirmDialog } from "./components/ui";

export default function App() {
  const initialPrefs = useRef(loadPreferences()).current;

  const [data, setData] = useState<HarnessState | null>(null);
  const [loading, setLoading] = useState(true);
  const [errorBanner, setErrorBanner] = useState<string | null>(null);
  const [agyConvs, setAgyConvs] = useState<AgyConversation[]>([]);
  const [worktrees, setWorktrees] = useState<WorktreeInfo[]>([]);
  const [events, setEvents] = useState<LiveEvent[]>([]);
  const [sseStatus, setSseStatus] = useState("connecting");

  const [view, setView] = useState<MainView>("chat");
  const [auxTab, setAuxTab] = useState<AuxTab>(initialPrefs.auxTab);
  const [sidebarCollapsed, setSidebarCollapsed] = useState(initialPrefs.sidebarCollapsed);
  const [auxOpen, setAuxOpen] = useState(initialPrefs.auxOpen);
  const [auxWidth, setAuxWidth] = useState(initialPrefs.auxWidth);
  const [activeChatId, setActiveChatId] = useState<string | null>(null);

  const [prompt, setPrompt] = useState("");
  const [selectedSub, setSelectedSub] = useState("");
  const [model, setModel] = useState("pro");
  const [role, setRole] = useState("coder");
  const [recipe, setRecipe] = useState("");
  const [useWorktree, setUseWorktree] = useState(false);
  const [agentMode, setAgentMode] = useState(true);
  const [verifyCmd, setVerifyCmd] = useState("");
  const [sending, setSending] = useState(false);

  const [linkSubOpen, setLinkSubOpen] = useState(false);
  const [dispatchOpen, setDispatchOpen] = useState(false);
  const [detail, setDetail] = useState({
    open: false,
    title: "",
    meta: "",
    content: "",
  });
  const [confirmState, setConfirmState] = useState<{
    open: boolean;
    title: string;
    message: string;
    confirmLabel: string;
    onConfirm: () => void;
  }>({
    open: false,
    title: "",
    message: "",
    confirmLabel: "Confirm",
    onConfirm: () => {},
  });

  const lastEscRef = useRef(0);

  // Persist UI preferences
  useEffect(() => {
    savePreferences({ sidebarCollapsed, auxOpen, auxWidth, auxTab });
  }, [sidebarCollapsed, auxOpen, auxWidth, auxTab]);

  const refreshAll = useCallback(async () => {
    try {
      const next = await api.getState();
      setData(next);
      setErrorBanner(null);
      setEvents((prev) => (prev.length ? prev : next.events || []));
      setActiveChatId((cur) => cur ?? next.chats[0]?.id ?? null);
    } catch (e) {
      setErrorBanner(e instanceof Error ? e.message : "Failed to reach local harness");
    } finally {
      setLoading(false);
    }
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

  const activeChat = data?.chats.find((c) => c.id === activeChatId) ?? null;
  const isGenerating = Boolean(
    activeChat?.messages.some((m) => m.status === "running") ||
      (data?.session_quota?.active_runs ?? 0) > 0
  );

  const handleNewChat = useCallback(async () => {
    try {
      const created = await api.createChat({
        subscription: selectedSub || null,
        model,
        agent_role: role,
      });
      setActiveChatId(created.id);
      setView("chat");
      await refreshAll();
    } catch (e) {
      setErrorBanner(e instanceof Error ? e.message : "Could not create session");
    }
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
          agent: agentMode,
          verify: agentMode && verifyCmd.trim() ? [verifyCmd.trim()] : undefined,
        });
        setView("chat");
        await refreshAll();
      } catch (e) {
        setErrorBanner(e instanceof Error ? e.message : "Failed to send message");
      } finally {
        setSending(false);
      }
    },
    [prompt, sending, activeChatId, selectedSub, model, role, recipe, useWorktree, agentMode, verifyCmd, refreshAll]
  );

  // Keyboard shortcuts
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
    <div className="flex h-dvh w-screen overflow-hidden bg-[var(--bg-canvas)] text-[var(--text-primary)]">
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
        onRequestDeleteChat={(chat) =>
          setConfirmState({
            open: true,
            title: "Delete Session",
            message: `Delete "${chat.title}" and its message history? This cannot be undone.`,
            confirmLabel: "Delete",
            onConfirm: async () => {
              await api.deleteChat(chat.id);
              if (activeChatId === chat.id) setActiveChatId(null);
              refreshAll();
            },
          })
        }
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
      <main className="flex min-w-0 flex-1 flex-col bg-[var(--bg-canvas)]">
        {/* Context-Aware Topbar */}
        <header className="flex h-11 shrink-0 items-center justify-between gap-3 border-b border-[var(--border-subtle)] bg-[var(--bg-subtle)] px-4">
          <div className="flex min-w-0 items-center gap-2.5">
            <h1 className="m-0 truncate text-[13px] font-semibold tracking-[-0.01em] text-[var(--text-primary)]">
              {view === "chat"
                ? activeChat?.title || "New Session"
                : view === "subscriptions"
                  ? "Subscriptions"
                  : view === "swarms"
                    ? "Runs"
                    : "Worktrees"}
            </h1>
            <span
              title={data?.repo_path}
              className="hidden max-w-[240px] items-center gap-1.5 truncate rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 py-0.5 font-mono text-[10.5px] text-[var(--text-tertiary)] md:inline-flex"
            >
              <Folder className="h-3 w-3 shrink-0" />
              <span className="truncate">{data?.repo_path || "."}</span>
            </span>
          </div>

          <div className="flex shrink-0 items-center gap-1.5">
            {view === "chat" && (
              <>
                <Badge tone={ctxPct >= 75 ? "warning" : "neutral"}>ctx {ctxPct}%</Badge>
                <Button
                  variant="ghost"
                  size="xs"
                  onClick={async () => {
                    if (!activeChatId) return;
                    await api.compactChat(activeChatId);
                    refreshAll();
                  }}
                  title="Compact conversation context (/compact)"
                >
                  <Minimize2 className="h-3 w-3" /> /compact
                </Button>
              </>
            )}

            {isGenerating && (
              <Button
                variant="danger"
                size="xs"
                onClick={async () => {
                  await api.abortAll();
                  refreshAll();
                }}
                title="Stop all running workers (Esc × 2)"
              >
                <Square className="h-2.5 w-2.5 fill-current" /> Stop
              </Button>
            )}

            <Button
              variant={auxOpen ? "secondary" : "ghost"}
              size="xs"
              onClick={() => setAuxOpen((o) => !o)}
              title="Toggle inspector (Ctrl+I)"
              aria-label="Toggle inspector"
            >
              <PanelRight className="h-3.5 w-3.5" />
            </Button>
          </div>
        </header>

        {errorBanner && (
          <div className="flex items-center justify-between gap-2 border-b border-[rgba(224,99,99,0.3)] bg-[var(--status-error-bg)] px-4 py-1.5 text-[12px] text-[var(--status-error)]">
            <span>{errorBanner}</span>
            <button
              type="button"
              onClick={() => setErrorBanner(null)}
              aria-label="Dismiss error"
              className="rounded p-0.5 hover:bg-black/20"
            >
              <X className="h-3.5 w-3.5" />
            </button>
          </div>
        )}

        {view === "chat" && (
          <>
            <ChatCanvas
              chat={activeChat}
              loading={loading}
              onStarterPrompt={(p) => handleSend(p)}
              onOpenSubscriptions={() => setView("subscriptions")}
            />
            <CommandComposer
              value={prompt}
              onChange={setPrompt}
              onSend={() => handleSend()}
              onStop={async () => {
                await api.abortAll();
                refreshAll();
              }}
              isGenerating={isGenerating}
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
              agentMode={agentMode}
              onToggleAgentMode={setAgentMode}
              verifyCmd={verifyCmd}
              onChangeVerifyCmd={setVerifyCmd}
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
                { kind: "auth", message: res.message, timestamp: new Date().toISOString() },
                ...prev,
              ]);
              setAuxOpen(true);
              setAuxTab("steps");
            }}
            onToggle={async (name) => {
              await api.toggleSubscription(name);
              refreshAll();
            }}
            onRequestDelete={(profile) =>
              setConfirmState({
                open: true,
                title: "Remove Subscription",
                message: `Remove "${profile.label}" (${profile.name}) and delete any stored keyring secret?`,
                confirmLabel: "Remove",
                onConfirm: async () => {
                  await api.deleteSubscription(profile.name);
                  refreshAll();
                },
              })
            }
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
            onRequestRemove={(wt) =>
              setConfirmState({
                open: true,
                title: "Prune Git Worktree",
                message: `Remove worktree at "${wt.path}" and delete branch "${wt.branch}"? Uncommitted changes in that worktree will be lost.`,
                confirmLabel: "Prune",
                onConfirm: async () => {
                  await api.removeWorktree(wt.path, wt.branch);
                  refreshWorktrees();
                },
              })
            }
          />
        )}
      </main>

      <InspectorPane
        open={auxOpen}
        width={auxWidth}
        onResizeWidth={setAuxWidth}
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

      <ConfirmDialog
        open={confirmState.open}
        title={confirmState.title}
        message={confirmState.message}
        confirmLabel={confirmState.confirmLabel}
        onConfirm={confirmState.onConfirm}
        onClose={() => setConfirmState((s) => ({ ...s, open: false }))}
      />
    </div>
  );
}
