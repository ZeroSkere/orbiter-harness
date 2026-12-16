import { KeyRound, LogIn, Plus, Power, RefreshCw, Trash2 } from "lucide-react";
import type { ProfileSnapshot } from "../lib/types";

interface SubscriptionsViewProps {
  subscriptions: ProfileSnapshot[];
  onTestAll: () => void;
  onOpenAdd: () => void;
  onLogin: (name: string) => void;
  onToggle: (name: string) => void;
  onDelete: (name: string) => void;
}

export function SubscriptionsView({
  subscriptions,
  onTestAll,
  onOpenAdd,
  onLogin,
  onToggle,
  onDelete,
}: SubscriptionsViewProps) {
  return (
    <div className="flex-1 overflow-y-auto p-6">
      <div className="mx-auto max-w-5xl space-y-5">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="text-[16px] font-semibold text-zinc-100">
              Linked Subscriptions &amp; Quota Pool
            </h2>
            <p className="mt-0.5 text-[12.5px] text-zinc-400">
              Run multiple Antigravity accounts, BYOK API keys, and CLI agents simultaneously
              with automatic 429 cooldown failover.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={onTestAll}
              className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-[#121215] px-3 py-1.5 text-[12px] font-medium text-zinc-200 transition hover:bg-[#1A1A20]"
            >
              <RefreshCw className="h-3.5 w-3.5" /> Health Check
            </button>
            <button
              onClick={onOpenAdd}
              className="inline-flex items-center gap-1.5 rounded-lg bg-zinc-100 px-3 py-1.5 text-[12px] font-medium text-[#0A0A0C] transition hover:bg-white"
            >
              <Plus className="h-3.5 w-3.5" /> Link Subscription
            </button>
          </div>
        </div>

        <div className="grid grid-cols-1 gap-3 md:grid-cols-2">
          {subscriptions.map((s) => {
            const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
            const loadPct = Math.min(
              100,
              Math.round((s.active_tasks / Math.max(1, s.max_concurrency)) * 100)
            );
            const canLogin =
              s.provider === "agy-profile" || s.provider === "cli-agent";
            return (
              <article
                key={s.name}
                className="flex flex-col gap-3 rounded-xl border border-white/10 bg-[#121215] p-4"
              >
                <div className="flex items-start justify-between gap-2">
                  <div className="flex items-center gap-2.5">
                    <div className="flex h-8 w-8 items-center justify-center rounded-lg border border-white/10 bg-[#0A0A0C] text-zinc-300">
                      <KeyRound className="h-4 w-4" />
                    </div>
                    <div>
                      <div className="text-[13.5px] font-medium text-zinc-100">
                        {s.label}
                      </div>
                      <div className="font-mono text-[11px] text-zinc-500">
                        {s.name} · {s.provider} · p{s.priority}
                      </div>
                    </div>
                  </div>
                  <span className="inline-flex items-center gap-1.5 rounded-full border border-white/10 bg-[#0A0A0C] px-2.5 py-0.5 font-mono text-[10.5px] text-zinc-300">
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

                <div className="h-1 w-full overflow-hidden rounded-full bg-white/10">
                  <div
                    className="h-full rounded-full bg-orange-500"
                    style={{ width: `${loadPct}%` }}
                  />
                </div>

                <div className="grid grid-cols-3 gap-2 rounded-lg border border-white/5 bg-[#0A0A0C] p-2.5 font-mono text-[11px] tabular-nums">
                  <div>
                    <div className="text-[9.5px] text-zinc-500">MODEL</div>
                    <div className="truncate text-zinc-200">{s.model}</div>
                  </div>
                  <div>
                    <div className="text-[9.5px] text-zinc-500">LOAD</div>
                    <div className="text-zinc-200">
                      {s.active_tasks}/{s.max_concurrency} · {s.total_requests} req
                    </div>
                  </div>
                  <div>
                    <div className="text-[9.5px] text-zinc-500">TOKENS</div>
                    <div className="text-zinc-200">{tok.toLocaleString()}</div>
                  </div>
                </div>

                <div className="flex items-center justify-between pt-1">
                  <span className="font-mono text-[10.5px] text-zinc-500">
                    roles: {s.roles.join(", ")}
                  </span>
                  <div className="flex items-center gap-1.5">
                    {canLogin && (
                      <button
                        onClick={() => onLogin(s.name)}
                        className="inline-flex items-center gap-1 rounded-md border border-orange-500/40 bg-orange-500/15 px-2.5 py-1 text-[11px] font-medium text-orange-300 hover:bg-orange-500/25"
                      >
                        <LogIn className="h-3 w-3" /> Sign In
                      </button>
                    )}
                    <button
                      onClick={() => onToggle(s.name)}
                      className="inline-flex items-center gap-1 rounded-md border border-white/10 bg-[#18181D] px-2.5 py-1 text-[11px] text-zinc-300 hover:bg-[#202027]"
                    >
                      <Power className="h-3 w-3" />
                      {s.enabled ? "Disable" : "Enable"}
                    </button>
                    <button
                      onClick={() => onDelete(s.name)}
                      className="inline-flex items-center rounded-md border border-white/10 bg-[#18181D] p-1.5 text-zinc-400 hover:border-red-500/40 hover:text-red-400"
                      title="Remove subscription"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </button>
                  </div>
                </div>
              </article>
            );
          })}
        </div>
      </div>
    </div>
  );
}
