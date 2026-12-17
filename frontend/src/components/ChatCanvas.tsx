import { useEffect, useRef, useState } from "react";
import {
  Brain,
  Check,
  ChevronRight,
  Copy,
  GitBranch,
  KeyRound,
  ShieldCheck,
  Terminal,
  Wrench,
} from "lucide-react";
import type { ChatMessage, ChatThread, ToolCallTrace } from "../lib/types";
import { Badge, Skeleton, StatusDot, statusToTone } from "./ui";

interface ChatCanvasProps {
  chat: ChatThread | null;
  loading: boolean;
  onStarterPrompt: (prompt: string) => void;
  onOpenSubscriptions: () => void;
}

function ThinkingPanel({ blocks }: { blocks: string[] }) {
  const [open, setOpen] = useState(false);
  if (!blocks.length) return null;
  return (
    <div className="overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-muted)] bg-[var(--bg-subtle)]">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[11.5px] font-medium text-[var(--text-secondary)] transition hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
      >
        <ChevronRight
          className={`h-3.5 w-3.5 text-[var(--text-tertiary)] transition-transform duration-150 ${
            open ? "rotate-90" : ""
          }`}
        />
        <Brain className="h-3.5 w-3.5 text-[var(--accent)]" />
        <span>Reasoning</span>
        <span className="ml-auto font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
          {blocks.length} {blocks.length === 1 ? "block" : "blocks"}
        </span>
      </button>
      {open && (
        <div className="space-y-2 border-t border-[var(--border-muted)] bg-[var(--bg-canvas)] px-3.5 py-2.5 font-mono text-[11.5px] leading-relaxed text-[var(--text-secondary)]">
          {blocks.map((b, i) => (
            <p key={i} className="m-0 whitespace-pre-wrap">
              {b}
            </p>
          ))}
        </div>
      )}
    </div>
  );
}

function ToolCallsPanel({ calls }: { calls: ToolCallTrace[] }) {
  const [open, setOpen] = useState(false);
  if (!calls.length) return null;
  return (
    <div className="overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-muted)] bg-[var(--bg-subtle)]">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center gap-2 px-3 py-1.5 text-left text-[11.5px] font-medium text-[var(--text-secondary)] transition hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)]"
      >
        <ChevronRight
          className={`h-3.5 w-3.5 text-[var(--text-tertiary)] transition-transform duration-150 ${
            open ? "rotate-90" : ""
          }`}
        />
        <Wrench className="h-3.5 w-3.5 text-[var(--text-secondary)]" />
        <span>Tool Execution</span>
        <span className="ml-auto font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
          {calls.length} {calls.length === 1 ? "call" : "calls"}
        </span>
      </button>
      {open && (
        <div className="divide-y divide-[var(--border-muted)] border-t border-[var(--border-muted)] bg-[var(--bg-canvas)]">
          {calls.map((tc, i) => (
            <div key={i} className="flex items-start gap-2.5 px-3.5 py-2 font-mono text-[11px]">
              <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-[var(--accent)]" />
              <div className="min-w-0 flex-1">
                <div className="font-medium text-[var(--text-primary)]">{tc.name}</div>
                {tc.summary && (
                  <div className="mt-0.5 truncate text-[var(--text-tertiary)]">{tc.summary}</div>
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

function CodeBlock({ lang, code }: { lang: string; code: string }) {
  const [copied, setCopied] = useState(false);
  return (
    <div className="my-3 overflow-hidden rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)]">
      <div className="flex items-center justify-between border-b border-[var(--border-muted)] px-3 py-1.5 font-mono text-[10.5px] text-[var(--text-tertiary)]">
        <span>{lang || "text"}</span>
        <button
          type="button"
          onClick={() => {
            navigator.clipboard?.writeText(code);
            setCopied(true);
            setTimeout(() => setCopied(false), 1400);
          }}
          className="inline-flex items-center gap-1 text-[var(--text-secondary)] transition hover:text-[var(--text-primary)]"
        >
          {copied ? (
            <Check className="h-3 w-3 text-[var(--status-success)]" />
          ) : (
            <Copy className="h-3 w-3" />
          )}
          <span>{copied ? "Copied" : "Copy"}</span>
        </button>
      </div>
      <pre className="m-0 overflow-x-auto bg-[var(--bg-canvas)] p-3.5 font-mono text-[12px] leading-relaxed text-[var(--text-primary)]">
        <code>{code}</code>
      </pre>
    </div>
  );
}

function InlineFormatted({ text }: { text: string }) {
  return (
    <>
      {text.split(/(`[^`\n]+`|\*\*[^*]+\*\*)/g).map((seg, i) => {
        if (seg.startsWith("`") && seg.endsWith("`")) {
          return (
            <code
              key={i}
              className="rounded-[4px] border border-[var(--border-subtle)] bg-[var(--bg-elevated)] px-1.5 py-0.5 font-mono text-[12px] text-[var(--text-primary)]"
            >
              {seg.slice(1, -1)}
            </code>
          );
        }
        if (seg.startsWith("**") && seg.endsWith("**")) {
          return (
            <strong key={i} className="font-semibold text-[var(--text-primary)]">
              {seg.slice(2, -2)}
            </strong>
          );
        }
        return <span key={i}>{seg}</span>;
      })}
    </>
  );
}

function MarkdownProse({ text }: { text: string }) {
  const segments: { type: "text" | "code"; lang?: string; value: string }[] = [];
  const regex = /```(\w*)\n([\s\S]*?)```/g;
  let lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = regex.exec(text)) !== null) {
    if (match.index > lastIndex) {
      segments.push({ type: "text", value: text.slice(lastIndex, match.index) });
    }
    segments.push({ type: "code", lang: match[1], value: match[2] });
    lastIndex = regex.lastIndex;
  }
  if (lastIndex < text.length) {
    segments.push({ type: "text", value: text.slice(lastIndex) });
  }

  return (
    <div className="space-y-2.5 text-[13.5px] leading-[1.65] text-[var(--text-primary)]">
      {segments.map((seg, idx) => {
        if (seg.type === "code") {
          return <CodeBlock key={idx} lang={seg.lang || ""} code={seg.value} />;
        }
        return (
          <div key={idx} className="space-y-2">
            {seg.value.split(/\n{2,}/).map((block, bIdx) => {
              const trimmed = block.trim();
              if (!trimmed) return null;
              if (trimmed.startsWith("### ")) {
                return (
                  <h4 key={bIdx} className="pt-1 text-[13.5px] font-semibold text-[var(--text-primary)]">
                    <InlineFormatted text={trimmed.slice(4)} />
                  </h4>
                );
              }
              if (trimmed.startsWith("## ")) {
                return (
                  <h3 key={bIdx} className="pt-1 text-[14.5px] font-semibold text-[var(--text-primary)]">
                    <InlineFormatted text={trimmed.slice(3)} />
                  </h3>
                );
              }
              const lines = trimmed.split("\n");
              if (lines.every((l) => /^[-*]\s+/.test(l.trim()))) {
                return (
                  <ul key={bIdx} className="m-0 list-disc space-y-1 pl-5 text-[var(--text-primary)]">
                    {lines.map((l, li) => (
                      <li key={li}>
                        <InlineFormatted text={l.trim().replace(/^[-*]\s+/, "")} />
                      </li>
                    ))}
                  </ul>
                );
              }
              return (
                <p key={bIdx} className="m-0 whitespace-pre-wrap break-words">
                  <InlineFormatted text={trimmed} />
                </p>
              );
            })}
          </div>
        );
      })}
    </div>
  );
}

function AssistantTurn({ msg }: { msg: ChatMessage }) {
  const running = msg.status === "running";
  const totalTok = (msg.tokens_in || 0) + (msg.tokens_out || 0);
  return (
    <article className="mx-auto w-full max-w-[820px] space-y-2.5">
      <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-muted)] pb-1.5">
        <div className="flex items-center gap-2 text-[11.5px]">
          <StatusDot tone={statusToTone(msg.status)} pulse={running} />
          <span className="font-semibold text-[var(--text-primary)]">ORBITER</span>
          <span className="font-mono text-[11px] text-[var(--text-tertiary)]">
            {msg.subscription || "auto"} / {msg.model || "default"}
          </span>
        </div>
        <div className="flex items-center gap-2 font-mono text-[10.5px] tabular-nums text-[var(--text-tertiary)]">
          {running ? (
            <Badge tone="info" pulse>
              generating
            </Badge>
          ) : (
            <>
              <span>{totalTok.toLocaleString()} tok</span>
              {msg.latency_ms > 0 && <span>{(msg.latency_ms / 1000).toFixed(1)}s</span>}
            </>
          )}
        </div>
      </div>

      {msg.thinking && msg.thinking.length > 0 && <ThinkingPanel blocks={msg.thinking} />}
      {msg.tool_calls && msg.tool_calls.length > 0 && <ToolCallsPanel calls={msg.tool_calls} />}

      {running ? (
        <div className="space-y-2 py-2">
          <div className="flex items-center gap-2 text-[12px] text-[var(--text-secondary)]">
            <StatusDot tone="info" pulse />
            <span>
              Executing via <span className="font-mono text-[var(--text-primary)]">{msg.subscription || "subscription pool"}</span>…
            </span>
          </div>
          <Skeleton className="h-3.5 w-3/4" />
          <Skeleton className="h-3.5 w-1/2" />
        </div>
      ) : (
        <MarkdownProse text={msg.content} />
      )}

      {!running && (msg.branch || (msg.gate_status && msg.gate_status !== "none")) && (
        <div className="flex flex-wrap items-center gap-2 pt-1 font-mono text-[10.5px] text-[var(--text-tertiary)]">
          {msg.branch && (
            <span className="inline-flex items-center gap-1 rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] px-2 py-0.5">
              <GitBranch className="h-3 w-3 text-[var(--text-secondary)]" />
              {msg.branch}
            </span>
          )}
          {msg.gate_status && msg.gate_status !== "none" && (
            <span className="inline-flex items-center gap-1 rounded-[var(--radius-sm)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] px-2 py-0.5">
              <ShieldCheck className="h-3 w-3 text-[var(--status-success)]" />
              gate: {msg.gate_status}
            </span>
          )}
        </div>
      )}
    </article>
  );
}

export function ChatCanvas({
  chat,
  loading,
  onStarterPrompt,
  onOpenSubscriptions,
}: ChatCanvasProps) {
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [chat?.messages.length, chat?.updated_at]);

  if (loading) {
    return (
      <div className="flex-1 overflow-y-auto px-6 py-8">
        <div className="mx-auto max-w-[820px] space-y-4">
          <Skeleton className="h-10 w-full" />
          <Skeleton className="h-4 w-2/3" />
          <Skeleton className="h-4 w-1/2" />
        </div>
      </div>
    );
  }

  if (!chat || chat.messages.length === 0) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center overflow-y-auto px-6 py-8">
        <div className="w-full max-w-[640px]">
          <div className="mb-6 border-b border-[var(--border-muted)] pb-4">
            <div className="flex items-center gap-2">
              <span className="flex h-6 w-6 items-center justify-center rounded-[6px] border border-[var(--accent-border)] bg-[var(--accent-muted)]">
                <span className="h-2 w-2 rounded-full bg-[var(--accent)]" />
              </span>
              <h2 className="m-0 text-[16px] font-semibold tracking-[-0.015em] text-[var(--text-primary)]">
                ORBITER Harness
              </h2>
            </div>
            <p className="mt-1.5 mb-0 text-[12.5px] text-[var(--text-secondary)]">
              Orchestrate Antigravity models, multi-subscription failover pools, isolated git
              worktrees, and browser automation from a single native workspace.
            </p>
          </div>

          <div className="grid grid-cols-1 gap-2 sm:grid-cols-2">
            {[
              {
                title: "Analyze repository architecture",
                desc: "Inspect modules and identify high-impact improvements",
                prompt:
                  "Analiza la arquitectura de este repositorio y propón 3 mejoras concretas de alto impacto.",
              },
              {
                title: "Verify active Neon route",
                desc: "Check model response, real token count, and latency",
                prompt:
                  "Responde brevemente confirmando el modelo activo y el estado del workspace.",
              },
              {
                title: "Audit unit test coverage",
                desc: "Find missing edge cases in Rust orchestration modules",
                prompt:
                  "Revisa las pruebas unitarias del proyecto e identifica casos límite faltantes.",
              },
              {
                title: "Configure subscription pool",
                desc: "Link multiple Antigravity accounts & BYOK fallback keys",
                icon: KeyRound,
                action: onOpenSubscriptions,
              },
            ].map((item) => (
              <button
                key={item.title}
                type="button"
                onClick={() => (item.action ? item.action() : onStarterPrompt(item.prompt!))}
                className="group rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-3 text-left transition hover:border-[var(--border-strong)] hover:bg-[var(--bg-elevated)]"
              >
                <div className="text-[12.5px] font-medium text-[var(--text-primary)] group-hover:text-[var(--accent)]">
                  {item.title}
                </div>
                <div className="mt-0.5 text-[11.5px] text-[var(--text-secondary)]">
                  {item.desc}
                </div>
              </button>
            ))}
          </div>
        </div>
      </div>
    );
  }

  return (
    <div className="flex-1 overflow-y-auto px-6 py-6">
      <div className="space-y-6">
        {chat.messages.map((m) => {
          if (m.role === "user") {
            return (
              <div
                key={m.id}
                className="mx-auto w-full max-w-[820px] rounded-[var(--radius-md)] border border-[var(--border-subtle)] border-l-2 border-l-[var(--accent)] bg-[var(--bg-subtle)] px-4 py-2.5"
              >
                <div className="mb-1 flex items-center justify-between text-[10.5px] text-[var(--text-tertiary)]">
                  <span className="font-medium tracking-wide uppercase">Prompt</span>
                  <span className="font-mono tabular-nums">
                    {(m.created_at || "").slice(11, 19)}
                  </span>
                </div>
                <div className="whitespace-pre-wrap text-[13.5px] leading-relaxed text-[var(--text-primary)]">
                  {m.content}
                </div>
              </div>
            );
          }
          if (m.role === "system") {
            return (
              <div
                key={m.id}
                className="mx-auto w-full max-w-[820px] rounded-[var(--radius-md)] border border-dashed border-[var(--border-subtle)] bg-[var(--bg-subtle)] px-3.5 py-2 font-mono text-[11.5px] text-[var(--text-secondary)]"
              >
                {m.content}
              </div>
            );
          }
          return <AssistantTurn key={m.id} msg={m} />;
        })}
        <div ref={endRef} />
      </div>
    </div>
  );
}
