import { ArrowUp, GitBranch } from "lucide-react";
import type { ProfileSnapshot, RecipeConfig } from "../lib/types";

interface CommandComposerProps {
  value: string;
  onChange: (v: string) => void;
  onSend: () => void;
  subscriptions: ProfileSnapshot[];
  selectedSub: string;
  onSelectSub: (v: string) => void;
  model: string;
  onSelectModel: (v: string) => void;
  role: string;
  onSelectRole: (v: string) => void;
  recipes: RecipeConfig[];
  recipe: string;
  onSelectRecipe: (v: string) => void;
  useWorktree: boolean;
  onToggleWorktree: (v: boolean) => void;
  sending: boolean;
}

export function CommandComposer({
  value,
  onChange,
  onSend,
  subscriptions,
  selectedSub,
  onSelectSub,
  model,
  onSelectModel,
  role,
  onSelectRole,
  recipes,
  recipe,
  onSelectRecipe,
  useWorktree,
  onToggleWorktree,
  sending,
}: CommandComposerProps) {
  return (
    <div className="shrink-0 px-6 pb-4 pt-2">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          onSend();
        }}
        className="mx-auto w-full max-w-[780px] rounded-2xl border border-white/10 bg-[#121215] p-3 transition focus-within:border-white/25"
      >
        <textarea
          rows={2}
          value={value}
          onChange={(e) => onChange(e.target.value)}
          onKeyDown={(e) => {
            if (e.key === "Enter" && !e.shiftKey) {
              e.preventDefault();
              onSend();
            }
          }}
          placeholder="Message Orbiter Harness, run a worktree task, or type /compact…"
          className="max-h-40 w-full resize-none bg-transparent px-1 text-[13.5px] leading-relaxed text-zinc-100 placeholder:text-zinc-500 focus:outline-none"
        />

        <div className="mt-2.5 flex items-center justify-between gap-2 border-t border-white/10 pt-2.5">
          <div className="flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto">
            <select
              value={selectedSub}
              onChange={(e) => onSelectSub(e.target.value)}
              title="Subscription"
              className="max-w-[148px] shrink-0 rounded-md border border-white/10 bg-[#0A0A0C] px-2 py-1 text-[11px] text-zinc-300 focus:border-white/25 focus:outline-none"
            >
              <option value="">Auto Failover</option>
              {subscriptions
                .filter((s) => s.enabled)
                .map((s) => (
                  <option key={s.name} value={s.name}>
                    {s.label}
                  </option>
                ))}
            </select>

            <select
              value={model}
              onChange={(e) => onSelectModel(e.target.value)}
              title="Model"
              className="max-w-[146px] shrink-0 rounded-md border border-white/10 bg-[#0A0A0C] px-2 py-1 text-[11px] text-zinc-300 focus:border-white/25 focus:outline-none"
            >
              <option value="pro">Gemini 4 Neon (pro)</option>
              <option value="flash">Gemini 4 Hydrogen (flash)</option>
              <option value="flash_lite">Flash Lite</option>
              <option value="gemini-2.5-pro">gemini-2.5-pro</option>
              <option value="gpt-5">gpt-5</option>
              <option value="claude-sonnet-4-5">claude-sonnet-4-5</option>
            </select>

            <select
              value={role}
              onChange={(e) => onSelectRole(e.target.value)}
              title="Role"
              className="shrink-0 rounded-md border border-white/10 bg-[#0A0A0C] px-2 py-1 text-[11px] text-zinc-400 focus:border-white/25 focus:outline-none"
            >
              <option value="coder">coder</option>
              <option value="planner">planner</option>
              <option value="reviewer">reviewer</option>
              <option value="any">any</option>
            </select>

            <select
              value={recipe}
              onChange={(e) => onSelectRecipe(e.target.value)}
              title="Verification Gate"
              className="max-w-[116px] shrink-0 rounded-md border border-white/10 bg-[#0A0A0C] px-2 py-1 text-[11px] text-zinc-400 focus:border-white/25 focus:outline-none"
            >
              <option value="">No gate</option>
              {recipes.map((r) => (
                <option key={r.name} value={r.name}>
                  {r.name}
                </option>
              ))}
            </select>

            <button
              type="button"
              onClick={() => onToggleWorktree(!useWorktree)}
              title="Isolate task in a dedicated git worktree"
              className={`inline-flex shrink-0 items-center gap-1 rounded-md border px-2 py-1 text-[11px] transition ${
                useWorktree
                  ? "border-orange-500/50 bg-orange-500/15 text-orange-300"
                  : "border-white/10 bg-[#0A0A0C] text-zinc-500 hover:text-zinc-300"
              }`}
            >
              <GitBranch className="h-3 w-3" />
              Worktree
            </button>
          </div>

          <div className="flex shrink-0 items-center gap-2">
            <span className="hidden font-mono text-[10px] text-zinc-600 sm:inline">
              ↵ send
            </span>
            <button
              type="submit"
              disabled={!value.trim() || sending}
              className="flex h-7 w-7 items-center justify-center rounded-lg bg-zinc-100 text-[#0A0A0C] transition hover:bg-white disabled:opacity-30"
              title="Send message (Enter)"
            >
              <ArrowUp className="h-4 w-4 stroke-[2.25]" />
            </button>
          </div>
        </div>
      </form>
    </div>
  );
}
