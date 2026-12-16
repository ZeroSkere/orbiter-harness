import { GitMerge, RefreshCw, Trash2 } from "lucide-react";
import type { WorktreeInfo } from "../lib/types";

interface WorktreesViewProps {
  worktrees: WorktreeInfo[];
  onRefresh: () => void;
  onDiff: (path: string) => void;
  onMerge: (branch: string) => void;
  onRemove: (path: string, branch?: string) => void;
}

export function WorktreesView({
  worktrees,
  onRefresh,
  onDiff,
  onMerge,
  onRemove,
}: WorktreesViewProps) {
  return (
    <div className="flex-1 overflow-y-auto p-6">
      <div className="mx-auto max-w-5xl space-y-4">
        <div className="flex items-center justify-between gap-3">
          <div>
            <h2 className="text-[16px] font-semibold text-zinc-100">
              Isolated Git Worktrees
            </h2>
            <p className="mt-0.5 text-[12.5px] text-zinc-400">
              Inspect diffs from parallel workers, merge clean branches, or prune.
            </p>
          </div>
          <button
            onClick={onRefresh}
            className="inline-flex items-center gap-1.5 rounded-lg border border-white/10 bg-[#121215] px-3 py-1.5 text-[12px] text-zinc-200 hover:bg-[#1A1A20]"
          >
            <RefreshCw className="h-3.5 w-3.5" /> Refresh
          </button>
        </div>

        <div className="overflow-hidden rounded-xl border border-white/10 bg-[#121215]">
          <table className="w-full border-collapse text-left text-[12.5px]">
            <thead>
              <tr className="border-b border-white/10 bg-[#16161B] font-mono text-[10.5px] text-zinc-500 uppercase">
                <th className="px-4 py-2.5 font-medium">Branch</th>
                <th className="px-4 py-2.5 font-medium">Head</th>
                <th className="px-4 py-2.5 font-medium">Working Tree</th>
                <th className="px-4 py-2.5 text-right font-medium">Actions</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-white/5">
              {worktrees.length === 0 ? (
                <tr>
                  <td colSpan={4} className="px-4 py-10 text-center text-zinc-500">
                    No git worktrees detected.
                  </td>
                </tr>
              ) : (
                worktrees.map((w) => (
                  <tr key={w.path} className="hover:bg-white/[0.02]">
                    <td className="px-4 py-2.5 font-mono text-[12px] text-zinc-200">
                      {w.branch || "(detached)"}
                    </td>
                    <td className="px-4 py-2.5 font-mono text-[11.5px] text-zinc-500">
                      {w.head}
                    </td>
                    <td className="px-4 py-2.5 font-mono text-[11.5px] text-zinc-400">
                      {w.diff_stat || "clean"}
                    </td>
                    <td className="px-4 py-2.5 text-right">
                      <div className="inline-flex gap-1.5">
                        <button
                          onClick={() => onDiff(w.path)}
                          className="rounded border border-white/10 bg-[#18181D] px-2.5 py-1 text-[11px] text-zinc-200 hover:bg-[#222229]"
                        >
                          Diff
                        </button>
                        {w.is_orbiter && (
                          <>
                            <button
                              onClick={() => onMerge(w.branch)}
                              className="inline-flex items-center gap-1 rounded bg-zinc-100 px-2.5 py-1 text-[11px] font-medium text-[#0A0A0C] hover:bg-white"
                            >
                              <GitMerge className="h-3 w-3" /> Merge
                            </button>
                            <button
                              onClick={() => onRemove(w.path, w.branch)}
                              className="inline-flex items-center rounded border border-red-500/30 bg-red-500/10 p-1.5 text-red-400 hover:bg-red-500/20"
                              title="Prune worktree"
                            >
                              <Trash2 className="h-3.5 w-3.5" />
                            </button>
                          </>
                        )}
                      </div>
                    </td>
                  </tr>
                ))
              )}
            </tbody>
          </table>
        </div>
      </div>
    </div>
  );
}
