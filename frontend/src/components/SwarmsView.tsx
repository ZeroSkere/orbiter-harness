import { useState } from "react";
import { Plus, Search } from "lucide-react";
import type { RunRecord } from "../lib/types";

interface SwarmsViewProps {
  runs: RunRecord[];
  onInspect: (id: string) => void;
  onAbort: (id: string) => void;
  onOpenDispatch: () => void;
}

export function SwarmsView({
  runs,
  onInspect,
  onAbort,
  onOpenDispatch,
}: SwarmsViewProps) {
  const [filter, setFilter] = useState("");
  const filtered = runs.filter((r) => {
    if (!filter.trim()) return true;
    const q = filter.toLowerCase();
    return [r.title, r.status, r.subscription, r.model, r.role, r.branch]
      .filter(Boolean)
      .some((v) => String(v).toLowerCase().includes(q));
  });

  return (
    <div className="flex-1 overflow-y-auto p-6">
      <div className="mx-auto max-w-5xl space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div>
            <h2 className="text-[16px] font-semibold text-zinc-100">
              Swarm &amp; Worker Runs
            </h2>
            <p className="mt-0.5 text-[12.5px] text-zinc-400">
              Execution telemetry across all linked subscriptions and verification gates.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <div className="relative">
              <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-zinc-500" />
              <input
                type="search"
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
                placeholder="Filter runs…"
                className="rounded-lg border border-white/10 bg-[#121215] py-1.5 pr-3 pl-8 text-[12px] text-zinc-200 placeholder:text-zinc-500 focus:border-white/25 focus:outline-none"
              />
            </div>
            <button
              onClick={onOpenDispatch}
              className="inline-flex items-center gap-1.5 rounded-lg bg-zinc-100 px-3 py-1.5 text-[12px] font-medium text-[#0A0A0C] transition hover:bg-white"
            >
              <Plus className="h-3.5 w-3.5" /> Dispatch Worker
            </button>
          </div>
        </div>

        <div className="overflow-hidden rounded-xl border border-white/10 bg-[#121215]">
          <table className="w-full border-collapse text-left text-[12.5px]">
            <thead>
              <tr className="border-b border-white/10 bg-[#16161B] font-mono text-[10.5px] text-zinc-500 uppercase">
                <th className="px-4 py-2.5 font-medium">Task</th>
                <th className="px-4 py-2.5 font-medium">Status</th>
                <th className="px-4 py-2.5 font-medium">Subscription</th>
                <th className="px-4 py-2.5 font-medium">Model</th>
                <th className="px-4 py-2.5 font-medium">Tokens / Time</th>
                <th className="px-4 py-2.5 text-right font-medium">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-white/5">
              {filtered.length === 0 ? (
                <tr>
                  <td colSpan={6} className="px-4 py-10 text-center text-zinc-500">
                    No runs recorded yet.
                  </td>
                </tr>
              ) : (
                filtered.map((r) => {
                  const tok = (r.tokens_in || 0) + (r.tokens_out || 0);
                  const active = r.status === "running" || r.status === "queued";
                  return (
                    <tr key={r.id} className="transition hover:bg-white/[0.02]">
                      <td className="px-4 py-2.5 font-medium text-zinc-200">
                        {r.title}
                      </td>
                      <td className="px-4 py-2.5">
                        <span className="inline-flex items-center gap-1.5 rounded-full border border-white/10 bg-[#0A0A0C] px-2 py-0.5 font-mono text-[10.5px] text-zinc-300">
                          <span
                            className={`h-1.5 w-1.5 rounded-full ${
                              r.status === "done"
                                ? "bg-emerald-400"
                                : active
                                  ? "animate-pulse bg-orange-400"
                                  : "bg-red-400"
                            }`}
                          />
                          {r.status}
                        </span>
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] text-zinc-400">
                        {r.subscription || "auto"}
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] text-zinc-400">
                        {r.model || "-"}
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] text-zinc-400 tabular-nums">
                        {tok.toLocaleString()} ·{" "}
                        {r.latency_ms ? `${(r.latency_ms / 1000).toFixed(1)}s` : "—"}
                      </td>
                      <td className="px-4 py-2.5 text-right">
                        <div className="inline-flex gap-1.5">
                          <button
                            onClick={() => onInspect(r.id)}
                            className="rounded border border-white/10 bg-[#18181D] px-2.5 py-1 text-[11px] text-zinc-200 hover:bg-[#222229]"
                          >
                            Inspect
                          </button>
                          {active && (
                            <button
                              onClick={() => onAbort(r.id)}
                              className="rounded border border-red-500/30 bg-red-500/10 px-2.5 py-1 text-[11px] text-red-400 hover:bg-red-500/20"
                            >
                              Abort
                            </button>
                          )}
                        </div>
                      </td>
                    </tr>
                  );
                })
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
