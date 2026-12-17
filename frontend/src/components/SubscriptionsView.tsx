import { KeyRound, LogIn, Plus, Power, RefreshCw, Trash2 } from "lucide-react";
import type { ProfileSnapshot } from "../lib/types";
import { Badge, Button, EmptyState, statusToTone } from "./ui";

interface SubscriptionsViewProps {
  subscriptions: ProfileSnapshot[];
  onTestAll: () => void;
  onOpenAdd: () => void;
  onLogin: (name: string) => void;
  onToggle: (name: string) => void;
  onRequestDelete: (profile: ProfileSnapshot) => void;
}

export function SubscriptionsView({
  subscriptions,
  onTestAll,
  onOpenAdd,
  onLogin,
  onToggle,
  onRequestDelete,
}: SubscriptionsViewProps) {
  return (
    <div className="flex-1 overflow-y-auto px-6 py-5">
      <div className="mx-auto max-w-5xl space-y-5">
        <div className="flex flex-wrap items-center justify-between gap-3 border-b border-[var(--border-muted)] pb-4">
          <div>
            <h2 className="m-0 text-[15px] font-semibold tracking-[-0.015em] text-[var(--text-primary)]">
              Linked Subscriptions &amp; Quota Pool
            </h2>
            <p className="mt-0.5 mb-0 text-[12.5px] text-[var(--text-secondary)]">
              Combine multiple Antigravity accounts, BYOK keys, and CLI agents with automatic
              429 cooldown failover.
            </p>
          </div>
          <div className="flex items-center gap-2">
            <Button variant="secondary" size="sm" onClick={onTestAll}>
              <RefreshCw className="h-3.5 w-3.5" /> Health Check
            </Button>
            <Button variant="primary" size="sm" onClick={onOpenAdd}>
              <Plus className="h-3.5 w-3.5" /> Link Subscription
            </Button>
          </div>
        </div>

        {subscriptions.length === 0 ? (
          <EmptyState
            icon={<KeyRound className="h-4 w-4" />}
            title="No subscriptions configured"
            description="Link an Antigravity CLI profile, local session, or API key to start orchestrating."
            action={
              <Button variant="primary" size="sm" onClick={onOpenAdd}>
                <Plus className="h-3.5 w-3.5" /> Link Subscription
              </Button>
            }
          />
        ) : (
          <div className="overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)]">
            <table className="w-full border-collapse text-left text-[12.5px]">
              <thead>
                <tr className="border-b border-[var(--border-subtle)] bg-[var(--bg-elevated)] font-mono text-[10.5px] text-[var(--text-tertiary)] uppercase">
                  <th className="px-4 py-2.5 font-medium">Profile</th>
                  <th className="px-4 py-2.5 font-medium">Status</th>
                  <th className="px-4 py-2.5 font-medium">Model / Roles</th>
                  <th className="px-4 py-2.5 font-medium">Load</th>
                  <th className="px-4 py-2.5 font-medium">Tokens</th>
                  <th className="px-4 py-2.5 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-muted)]">
                {subscriptions.map((s) => {
                  const tok = (s.total_tokens_in || 0) + (s.total_tokens_out || 0);
                  const canLogin =
                    s.provider === "agy-profile" || s.provider === "cli-agent";
                  return (
                    <tr key={s.name} className="transition hover:bg-[var(--bg-hover)]/45">
                      <td className="px-4 py-3">
                        <div className="font-medium text-[var(--text-primary)]">{s.label}</div>
                        <div className="font-mono text-[11px] text-[var(--text-tertiary)]">
                          {s.name} · {s.provider} · p{s.priority}
                        </div>
                      </td>
                      <td className="px-4 py-3">
                        <Badge tone={statusToTone(s.status)} pulse={s.status === "busy"}>
                          {s.status}
                          {s.cooldown_remaining_secs > 0
                            ? ` (${s.cooldown_remaining_secs}s)`
                            : ""}
                        </Badge>
                      </td>
                      <td className="px-4 py-3 font-mono text-[11.5px]">
                        <div className="text-[var(--text-primary)]">{s.model}</div>
                        <div className="text-[10.5px] text-[var(--text-tertiary)]">
                          {s.roles.join(", ")}
                        </div>
                      </td>
                      <td className="px-4 py-3 font-mono text-[11.5px] tabular-nums text-[var(--text-secondary)]">
                        {s.active_tasks}/{s.max_concurrency} · {s.total_requests} req
                      </td>
                      <td className="px-4 py-3 font-mono text-[11.5px] tabular-nums text-[var(--text-secondary)]">
                        {tok.toLocaleString()}
                      </td>
                      <td className="px-4 py-3 text-right">
                        <div className="inline-flex items-center gap-1.5">
                          {canLogin && (
                            <Button variant="primary" size="xs" onClick={() => onLogin(s.name)}>
                              <LogIn className="h-3 w-3" /> Sign In
                            </Button>
                          )}
                          <Button variant="secondary" size="xs" onClick={() => onToggle(s.name)}>
                            <Power className="h-3 w-3" />
                            {s.enabled ? "Disable" : "Enable"}
                          </Button>
                          <Button
                            variant="ghost"
                            size="xs"
                            onClick={() => onRequestDelete(s)}
                            title="Remove subscription"
                            aria-label={`Remove ${s.label}`}
                            className="hover:text-[var(--status-error)]"
                          >
                            <Trash2 className="h-3.5 w-3.5" />
                          </Button>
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
