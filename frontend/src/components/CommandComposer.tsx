import { ArrowUp, Bot, GitBranch, Square } from "lucide-react";
import type { ProfileSnapshot, RecipeConfig } from "../lib/types";

interface CommandComposerProps {
  value: string;
  onChange: (v: string) => void;
  onSend: () => void;
  onStop: () => void;
  isGenerating: boolean;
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
  agentMode: boolean;
  onToggleAgentMode: (v: boolean) => void;
  verifyCmd: string;
  onChangeVerifyCmd: (v: string) => void;
  sending: boolean;
}

const SELECT_CLS =
  "h-7 shrink-0 rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2 text-[11.5px] text-[var(--text-secondary)] transition hover:border-[var(--border-strong)] hover:text-[var(--text-primary)] focus:border-[var(--accent)] focus:outline-none";

export function CommandComposer({
  value,
  onChange,
  onSend,
  onStop,
  isGenerating,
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
  agentMode,
  onToggleAgentMode,
  verifyCmd,
  onChangeVerifyCmd,
  sending,
}: CommandComposerProps) {
  return (
    <div className="shrink-0 border-t border-[var(--border-muted)] bg-[var(--bg-canvas)] px-6 py-3">
      <form
        onSubmit={(e) => {
          e.preventDefault();
          onSend();
        }}
        className="mx-auto w-full max-w-[820px] rounded-[var(--radius-lg)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-2.5 transition focus-within:border-[var(--accent-border)]"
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
          placeholder={
            agentMode
              ? "Give ORBITER a coding goal — it will read/edit files, run checks, and loop until done…"
              : "Instruct ORBITER, orchestrate a worktree task, or run /compact…"
          }
          className="max-h-36 w-full resize-none bg-transparent px-1.5 py-0.5 text-[13.5px] leading-relaxed text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:outline-none"
        />

        {agentMode && (
          <div className="mt-1.5 flex items-center gap-2 rounded-[var(--radius-sm)] border border-[var(--border-muted)] bg-[var(--bg-canvas)] px-2 py-1">
            <span className="shrink-0 font-mono text-[10.5px] text-[var(--accent)]">
              until passes
            </span>
            <input
              type="text"
              value={verifyCmd}
              onChange={(e) => onChangeVerifyCmd(e.target.value)}
              placeholder="Optional verification command (e.g. cargo test, npm run build)"
              className="w-full bg-transparent font-mono text-[11.5px] text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:outline-none"
            />
          </div>
        )}

        <div className="mt-2 flex items-center justify-between gap-2 border-t border-[var(--border-muted)] pt-2">
          {/* Grouped Routing & Execution Controls */}
          <div className="flex min-w-0 flex-1 items-center gap-1.5 overflow-x-auto">
            <select
              value={selectedSub}
              onChange={(e) => onSelectSub(e.target.value)}
              title="Subscription / Routing"
              className={`${SELECT_CLS} max-w-[144px]`}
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
              className={`${SELECT_CLS} max-w-[152px]`}
            >
              <option value="pro">Gemini 4 Neon (pro)</option>
              <option value="flash">Gemini 4 Hydrogen (flash)</option>
              <option value="flash_lite">Flash Lite</option>
              <option value="gemini-2.5-pro">gemini-2.5-pro</option>
              <option value="gpt-5">gpt-5</option>
              <option value="claude-sonnet-4-5">claude-sonnet-4-5</option>
            </select>

            <span className="h-4 w-px shrink-0 bg-[var(--border-subtle)]" />

            <select
              value={role}
              onChange={(e) => onSelectRole(e.target.value)}
              title="Execution Mode / Role"
              className={SELECT_CLS}
            >
              <option value="coder">Mode: coder</option>
              <option value="planner">Mode: planner</option>
              <option value="reviewer">Mode: reviewer</option>
              <option value="any">Mode: any</option>
            </select>

            <select
              value={recipe}
              onChange={(e) => onSelectRecipe(e.target.value)}
              title="Verification Gate"
              className={`${SELECT_CLS} max-w-[116px]`}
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
              onClick={() => onToggleAgentMode(!agentMode)}
              title="Autonomous coding-agent loop: reads/edits files, runs commands, and keeps working until verified done"
              className={`inline-flex h-7 shrink-0 items-center gap-1 rounded-[var(--radius-sm)] border px-2 text-[11.5px] transition ${
                agentMode
                  ? "border-[var(--accent-border)] bg-[var(--accent-muted)] text-[var(--accent)]"
                  : "border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-tertiary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
              }`}
            >
              <Bot className="h-3 w-3" />
              <span>Agent Loop</span>
            </button>

            <button
              type="button"
              onClick={() => onToggleWorktree(!useWorktree)}
              title="Isolate changes in a dedicated git worktree branch"
              className={`inline-flex h-7 shrink-0 items-center gap-1 rounded-[var(--radius-sm)] border px-2 text-[11.5px] transition ${
                useWorktree
                  ? "border-[var(--accent-border)] bg-[var(--accent-muted)] text-[var(--accent)]"
                  : "border-[var(--border-subtle)] bg-[var(--bg-canvas)] text-[var(--text-tertiary)] hover:border-[var(--border-strong)] hover:text-[var(--text-primary)]"
              }`}
            >
              <GitBranch className="h-3 w-3" />
              <span>Worktree</span>
            </button>
          </div>

          {/* Submit / Stop */}
          <div className="flex shrink-0 items-center gap-2">
            <span className="hidden font-mono text-[10px] text-[var(--text-tertiary)] sm:inline">
              ↵
            </span>
            {isGenerating ? (
              <button
                type="button"
                onClick={onStop}
                title="Stop generation (Esc × 2)"
                aria-label="Stop generation"
                className="flex h-7 items-center gap-1.5 rounded-[var(--radius-sm)] border border-[rgba(224,99,99,0.35)] bg-[var(--status-error-bg)] px-2.5 text-[11.5px] font-medium text-[var(--status-error)] transition hover:bg-[rgba(224,99,99,0.2)]"
              >
                <Square className="h-2.5 w-2.5 fill-current" />
                Stop
              </button>
            ) : (
              <button
                type="submit"
                disabled={!value.trim() || sending}
                title="Send prompt (Enter)"
                aria-label="Send prompt"
                className="flex h-7 w-7 items-center justify-center rounded-[var(--radius-sm)] bg-[var(--accent)] text-[#0A0D14] transition hover:bg-[var(--accent-hover)] disabled:opacity-35"
              >
                <ArrowUp className="h-4 w-4 stroke-[2.25]" />
              </button>
            )}
          </div>
        </div>
      </form>
    </div>
  );
}
