import { useEffect, useRef } from "react";
import { X } from "lucide-react";
import type { ProfileSnapshot, RecipeConfig } from "../lib/types";
import { Button } from "./ui";

const INPUT_CLS =
  "w-full rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-2.5 py-1.5 text-[12.5px] text-[var(--text-primary)] placeholder:text-[var(--text-tertiary)] focus:border-[var(--accent)] focus:outline-none";

interface LinkSubModalProps {
  open: boolean;
  onClose: () => void;
  onSubmit: (data: Record<string, unknown>) => Promise<void>;
}

export function LinkSubModal({ open, onClose, onSubmit }: LinkSubModalProps) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={onClose}
      {...({ closedby: "any" } as Record<string, string>)}
      className="m-auto w-[min(540px,92vw)] rounded-[var(--radius-lg)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-0 text-[var(--text-primary)]"
    >
      <form
        onSubmit={async (e) => {
          e.preventDefault();
          const fd = new FormData(e.currentTarget);
          const ep = String(fd.get("endpoint_or_cmd") || "").trim();
          await onSubmit({
            name: fd.get("name"),
            label: fd.get("label") || fd.get("name"),
            provider: fd.get("provider"),
            model: fd.get("model") || "pro",
            roles: String(fd.get("roles") || "any")
              .split(",")
              .map((s) => s.trim())
              .filter(Boolean),
            priority: Number(fd.get("priority") || 10),
            api_key: String(fd.get("api_key") || "").trim() || null,
            base_url: ep.startsWith("http") ? ep : null,
            command: ep && !ep.startsWith("http") ? ep : null,
          });
          e.currentTarget.reset();
          onClose();
        }}
      >
        <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
          <h3 className="m-0 text-[13.5px] font-semibold">Link Subscription / Account</h3>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="rounded p-1 text-[var(--text-tertiary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>

        <div className="space-y-3 p-4 text-[12px]">
          <div className="grid grid-cols-2 gap-3">
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Profile ID</span>
              <input name="name" required placeholder="agy-work / gemini-byok" className={INPUT_CLS} />
            </label>
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Label</span>
              <input name="label" placeholder="Workspace Team / Personal Ultra" className={INPUT_CLS} />
            </label>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Provider</span>
              <select name="provider" className={INPUT_CLS}>
                <option value="agy-profile">Antigravity CLI Account (agy)</option>
                <option value="antigravity-ls">Antigravity Local Session</option>
                <option value="gemini-api">Gemini API (BYOK)</option>
                <option value="openai-compat">OpenAI / OpenRouter / Ollama</option>
                <option value="anthropic-api">Anthropic API</option>
                <option value="cli-agent">CLI Agent (codex / claude / opencode)</option>
              </select>
            </label>
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Default Model</span>
              <input name="model" defaultValue="pro" required className={`${INPUT_CLS} font-mono`} />
            </label>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Roles</span>
              <input name="roles" defaultValue="planner,coder,any" className={`${INPUT_CLS} font-mono`} />
            </label>
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Priority (1 = first)</span>
              <input type="number" name="priority" defaultValue={2} min={1} className={`${INPUT_CLS} font-mono`} />
            </label>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">API Key (OS Keyring)</span>
              <input type="password" name="api_key" autoComplete="off" placeholder="Optional" className={INPUT_CLS} />
            </label>
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Base URL or CLI Command</span>
              <input name="endpoint_or_cmd" placeholder="https://... or agy / codex" className={`${INPUT_CLS} font-mono`} />
            </label>
          </div>
        </div>

        <div className="flex justify-end gap-2 border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-4 py-2.5">
          <Button variant="secondary" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" variant="primary" size="sm">
            Link Profile
          </Button>
        </div>
      </form>
    </dialog>
  );
}

interface DispatchModalProps {
  open: boolean;
  onClose: () => void;
  subscriptions: ProfileSnapshot[];
  recipes: RecipeConfig[];
  onSubmit: (data: Record<string, unknown>) => Promise<void>;
}

export function DispatchModal({
  open,
  onClose,
  subscriptions,
  recipes,
  onSubmit,
}: DispatchModalProps) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={onClose}
      {...({ closedby: "any" } as Record<string, string>)}
      className="m-auto w-[min(540px,92vw)] rounded-[var(--radius-lg)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-0 text-[var(--text-primary)]"
    >
      <form
        onSubmit={async (e) => {
          e.preventDefault();
          const fd = new FormData(e.currentTarget);
          await onSubmit({
            title: fd.get("title"),
            prompt: fd.get("prompt"),
            role: fd.get("role") || "coder",
            subscription: fd.get("subscription") || null,
            recipe: fd.get("recipe") || null,
            model: fd.get("model") || null,
            use_worktree: fd.get("use_worktree") === "on",
          });
          e.currentTarget.reset();
          onClose();
        }}
      >
        <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
          <h3 className="m-0 text-[13.5px] font-semibold">Dispatch Parallel Worker</h3>
          <button
            type="button"
            onClick={onClose}
            aria-label="Close"
            className="rounded p-1 text-[var(--text-tertiary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
          >
            <X className="h-4 w-4" />
          </button>
        </div>
        <div className="space-y-3 p-4 text-[12px]">
          <label className="block space-y-1">
            <span className="text-[var(--text-secondary)]">Title</span>
            <input name="title" required placeholder="e.g. Add rate-limit regression tests" className={INPUT_CLS} />
          </label>
          <label className="block space-y-1">
            <span className="text-[var(--text-secondary)]">Prompt</span>
            <textarea name="prompt" rows={4} required className={INPUT_CLS} />
          </label>
          <div className="grid grid-cols-2 gap-3">
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Subscription</span>
              <select name="subscription" className={INPUT_CLS}>
                <option value="">Auto Failover</option>
                {subscriptions
                  .filter((s) => s.enabled)
                  .map((s) => (
                    <option key={s.name} value={s.name}>
                      {s.label}
                    </option>
                  ))}
              </select>
            </label>
            <label className="space-y-1">
              <span className="text-[var(--text-secondary)]">Gate Recipe</span>
              <select name="recipe" className={INPUT_CLS}>
                <option value="">None</option>
                {recipes.map((r) => (
                  <option key={r.name} value={r.name}>
                    {r.name}
                  </option>
                ))}
              </select>
            </label>
          </div>
          <label className="flex items-center gap-2 text-[var(--text-secondary)]">
            <input type="checkbox" name="use_worktree" defaultChecked />
            <span>Isolate in dedicated git worktree branch</span>
          </label>
        </div>
        <div className="flex justify-end gap-2 border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-4 py-2.5">
          <Button variant="secondary" size="sm" onClick={onClose}>
            Cancel
          </Button>
          <Button type="submit" variant="primary" size="sm">
            Launch
          </Button>
        </div>
      </form>
    </dialog>
  );
}

interface DetailModalProps {
  title: string;
  meta: string;
  content: string;
  open: boolean;
  onClose: () => void;
}

export function DetailModal({
  title,
  meta,
  content,
  open,
  onClose,
}: DetailModalProps) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (!d) return;
    if (open && !d.open) d.showModal();
    if (!open && d.open) d.close();
  }, [open]);

  return (
    <dialog
      ref={ref}
      onClose={onClose}
      {...({ closedby: "any" } as Record<string, string>)}
      className="m-auto w-[min(700px,92vw)] rounded-[var(--radius-lg)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-0 text-[var(--text-primary)]"
    >
      <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
        <div>
          <h3 className="m-0 text-[13.5px] font-semibold">{title}</h3>
          <div className="font-mono text-[11px] text-[var(--text-tertiary)]">{meta}</div>
        </div>
        <button
          type="button"
          onClick={onClose}
          aria-label="Close"
          className="rounded p-1 text-[var(--text-tertiary)] hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
        >
          <X className="h-4 w-4" />
        </button>
      </div>
      <pre className="m-0 max-h-[60vh] overflow-auto bg-[var(--bg-canvas)] p-4 font-mono text-[12px] leading-relaxed whitespace-pre-wrap text-[var(--text-primary)]">
        {content || "(empty)"}
      </pre>
    </dialog>
  );
}
