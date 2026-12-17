import { GitBranch, GitMerge, RefreshCw, Trash2 } from "lucide-react";
import type { WorktreeInfo } from "../lib/types";
import { Button, EmptyState } from "./ui";

interface WorktreesViewProps {
  worktrees: WorktreeInfo[];
  onRefresh: () => void;
  onDiff: (path: string) => void;
  onMerge: (branch: string) => void;
  onRequestRemove: (wt: WorktreeInfo) => void;
}

export function WorktreesView({
  worktrees,
  onRefresh,
  onDiff,
  onMerge,
  onRequestRemove,
}: WorktreesViewProps) {
  return (
    <div className="flex-1 overflow-y-auto px-6 py-5">
      <div className="mx-auto max-w-5xl space-y-5">
        <div className="flex items-center justify-between gap-3 border-b border-[var(--border-muted)] pb-4">
          <div>
            <h2 className="m-0 text-[15px] font-semibold tracking-[-0.015em] text-[var(--text-primary)]">
              Isolated Git Worktrees
            </h2>
            <p className="mt-0.5 mb-0 text-[12.5px] text-[var(--text-secondary)]">
              Inspect diffs from parallel workers, merge clean branches, or prune completed
              worktrees.
            </p>
          </div>
          <Button variant="secondary" size="sm" onClick={onRefresh}>
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </Button>
        </div>

        {worktrees.length === 0 ? (
          <EmptyState
            icon={<GitBranch className="h-4 w-4" />}
            title="No git worktrees detected"
            description="Enable the Worktree toggle in the composer or dispatch a swarm to isolate parallel changes."
          />
        ) : (
          <div className="overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)]">
            <table className="w-full border-collapse text-left text-[12.5px]">
              <thead>
                <tr className="border-b border-[var(--border-subtle)] bg-[var(--bg-elevated)] font-mono text-[10.5px] text-[var(--text-tertiary)] uppercase">
                  <th className="px-4 py-2.5 font-medium">Branch</th>
                  <th className="px-4 py-2.5 font-medium">Head</th>
                  <th className="px-4 py-2.5 font-medium">Working Tree</th>
                  <th className="px-4 py-2.5 text-right font-medium">Actions</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-[var(--border-muted)]">
                {worktrees.map((w) => (
                  <tr key={w.path} className="transition hover:bg-[var(--bg-hover)]/45">
                    <td className="px-4 py-2.5 font-mono text-[12px] text-[var(--text-primary)]">
                      {w.branch || "(detached)"}
                    </td>
                    <td className="px-4 py-2.5 font-mono text-[11.5px] text-[var(--text-tertiary)]">
                      {w.head}
                    </td>
                    <td className="px-4 py-2.5 font-mono text-[11.5px] text-[var(--text-secondary)]">
                      {w.diff_stat || "clean"}
                    </td>
                    <td className="px-4 py-2.5 text-right">
                      <div className="inline-flex gap-1.5">
                        <Button variant="secondary" size="xs" onClick={() => onDiff(w.path)}>
                          Diff
                        </Button>
                        {w.is_orbiter && (
                          <>
                            <Button
                              variant="primary"
                              size="xs"
                              onClick={() => onMerge(w.branch)}
                            >
                              <GitMerge className="h-3 w-3" /> Merge
                            </Button>
                            <Button
                              variant="danger"
                              size="xs"
                              onClick={() => onRequestRemove(w)}
                              title="Prune worktree"
                              aria-label={`Prune ${w.branch}`}
                            >
                              <Trash2 className="h-3 w-3" />
                            </Button>
                          </>
                        )}
                      </div>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </div>
    </div>
  );
}
