import { useState } from "react";
import { Activity, Plus, Search } from "lucide-react";
import type { RunRecord } from "../lib/types";
import { Badge, Button, EmptyState, statusToTone } from "./ui";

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
    <div className="flex-1 overflow-y-auto px-6 py-5">
      <div className="mx-auto max-w-5xl space-y-5">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border-muted)] pb-4">
          <div>
            <h2 className="m-0 text-[15px] font-semibold tracking-[-0.015em] text-[var(--text-primary)]">
              Swarm &amp; Worker Runs
            </h2>
            <p className="mt-0.5 mb-0 text-[12.5px] text-[var(--text-secondary)]">
              Execution telemetry across subscriptions, worktrees, and verification gates.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <div className="relative">
              <Search className="pointer-events-none absolute top-1/2 left-2.5 h-3.5 w-3.5 -translate-y-1/2 text-[var(--text-tertiary)]" />
              <input
                type="search"
                value={filter}
                onChange={(e) => setFilter(e.target.value)}
                placeholder="Filter runs…"
                className="h-7 rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] pr-3 pl-8 text-[12px] text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:border-[var(--accent)] focus:outline-none"
              />
            </div>
            <Button variant="primary" size="sm" onClick={onOpenDispatch}>
              <Plus className="h-3.5 w-3.5" /> Dispatch Worker
            </Button>
          </div>
        </div>

        {filtered.length === 0 ? (
          <EmptyState
            icon={<Activity className="h-4 w-4" />}
            title="No worker runs recorded"
            description="Dispatch a background worker or send a chat prompt to inspect real-time execution telemetry."
            action={
              <Button variant="primary" size="sm" onClick={onOpenDispatch}>
                <Plus className="h-3.5 w-3.5" /> Dispatch Worker
              </Button>
            }
          />
        ) : (
          <div className="overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)]">
            <table className="w-full border-collapse text-left text-[12.5px]">
              <thead>
                <tr className="border-b border-[var(--border-subtle)] bg-[var(--bg-elevated)] font-mono text-[10.5px] text-[var(--text-tertiary)] uppercase">
                  <th className="px-4 py-2.5 font-medium">Task</th>
                  <th className="px-4 py-2.5 font-medium">Status</th>
                  <th className="px-4 py-2.5 font-medium">Subscription</th>
                  <th className="px-4 py-2.5 font-medium">Model</th>
                  <th className="px-4 py-2.5 font-medium">Tokens / Time</th>
                  <th className="px-4 py-2.5 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-muted)]">
                {filtered.map((r) => {
                  const tok = (r.tokens_in || 0) + (r.tokens_out || 0);
                  const active = r.status === "running" || r.status === "queued";
                  return (
                    <tr key={r.id} className="transition hover:bg-[var(--bg-hover)]/45">
                      <td className="px-4 py-2.5 font-medium text-[var(--text-primary)]">
                        {r.title}
                      </td>
                      <td className="px-4 py-2.5">
                        <Badge tone={statusToTone(r.status)} pulse={active}>
                          {r.status}
                        </Badge>
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] text-[var(--text-secondary)]">
                        {r.subscription || "auto"}
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] text-[var(--text-secondary)]">
                        {r.model || "-"}
                      </td>
                      <td className="px-4 py-2.5 font-mono text-[11.5px] tabular-nums text-[var(--text-secondary)]">
                        {tok.toLocaleString()} ·{" "}
                        {r.latency_ms ? `${(r.latency_ms / 1000).toFixed(1)}s` : "—"}
                      </td>
                      <td className="px-4 py-2.5 text-right">
                        <div className="inline-flex gap-1.5">
                          <Button variant="secondary" size="xs" onClick={() => onInspect(r.id)}>
                            Inspect
                          </Button>
                          {active && (
                            <Button variant="danger" size="xs" onClick={() => onAbort(r.id)}>
                              Abort
                            </Button>
                          )}
                        </div>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
