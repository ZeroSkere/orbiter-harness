import { useEffect, useRef, useState } from "react";
import {
  Brain,
  Check,
  ChevronRight,
  Copy,
  GitBranch,
  ShieldCheck,
  Sparkles,
  Terminal,
  Wrench,
} from "lucide-react";
import type { ChatMessage, ChatThread, ToolCallTrace } from "../lib/types";

interface ChatCanvasProps {
  chat: ChatThread | null;
  onStarterPrompt: (prompt: string) => void;
  onOpenSubscriptions: () => void;
}

function ThinkingBlock({ blocks }: { blocks: string[] }) {
  const [open, setOpen] = useState(false);
  if (!blocks.length) return null;
  return (
    <div className="my-2 overflow-hidden rounded-lg border border-white/10 bg-[#121215]">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center gap-2 px-3 py-2 text-left text-[11.5px] font-medium text-zinc-400 transition hover:bg-white/[0.03] hover:text-zinc-200"
      >
        <ChevronRight
          className={`h-3.5 w-3.5 text-zinc-500 transition-transform duration-150 ${
            open ? "rotate-90" : ""
          }`}
        />
        <Brain className="h-3.5 w-3.5 text-orange-400/80" />
        <span>Reasoning</span>
        <span className="ml-auto font-mono text-[10.5px] text-zinc-500">
          {blocks.length} {blocks.length === 1 ? "thought" : "thoughts"}
        </span>
      </button>
      {open && (
        <div className="space-y-2 border-t border-white/10 bg-[#0D0D10] px-3.5 py-3 font-mono text-[11.5px] leading-relaxed text-zinc-400">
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

function ToolCallsBlock({ calls }: { calls: ToolCallTrace[] }) {
  const [open, setOpen] = useState(false);
  if (!calls.length) return null;
  return (
    <div className="my-2 overflow-hidden rounded-lg border border-white/10 bg-[#121215]">
      <button
        type="button"
        onClick={() => setOpen((o) => !o)}
        className="flex w-full items-center gap-2 px-3 py-2 text-left text-[11.5px] font-medium text-zinc-400 transition hover:bg-white/[0.03] hover:text-zinc-200"
      >
        <ChevronRight
          className={`h-3.5 w-3.5 text-zinc-500 transition-transform duration-150 ${
            open ? "rotate-90" : ""
          }`}
        />
        <Wrench className="h-3.5 w-3.5 text-zinc-400" />
        <span>Tool Execution</span>
        <span className="ml-auto font-mono text-[10.5px] text-zinc-500">
          {calls.length} {calls.length === 1 ? "call" : "calls"}
        </span>
      </button>
      {open && (
        <div className="divide-y divide-white/5 border-t border-white/10 bg-[#0D0D10]">
          {calls.map((tc, i) => (
            <div key={i} className="flex items-start gap-2.5 px-3.5 py-2 font-mono text-[11px]">
              <Terminal className="mt-0.5 h-3.5 w-3.5 shrink-0 text-orange-400/70" />
              <div className="min-w-0 flex-1">
                <span className="font-medium text-zinc-200">{tc.name}</span>
                {tc.summary && (
                  <div className="mt-0.5 truncate text-zinc-500">{tc.summary}</div>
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
    <div className="my-3 overflow-hidden rounded-lg border border-white/10 bg-[#121215]">
      <div className="flex items-center justify-between border-b border-white/10 px-3 py-1.5 font-mono text-[10.5px] text-zinc-500">
        <span>{lang || "code"}</span>
        <button
          type="button"
          onClick={() => {
            navigator.clipboard?.writeText(code);
            setCopied(true);
            setTimeout(() => setCopied(false), 1400);
          }}
          className="flex items-center gap-1 text-zinc-400 transition hover:text-zinc-100"
        >
          {copied ? <Check className="h-3 w-3 text-emerald-400" /> : <Copy className="h-3 w-3" />}
          {copied ? "Copied" : "Copy"}
        </button>
      </div>
      <pre className="m-0 overflow-x-auto p-3.5 font-mono text-[12px] leading-relaxed text-zinc-200">
        <code>{code}</code>
      </pre>
    </div>
  );
}

function FormattedContent({ text }: { text: string }) {
  const parts: { type: "text" | "code"; lang?: string; value: string }[] = [];
  const regex = /```(\w*)\n([\s\S]*?)```/g;
  let lastIndex = 0;
  let match: RegExpExecArray | null;
  while ((match = regex.exec(text)) !== null) {
    if (match.index > lastIndex) {
      parts.push({ type: "text", value: text.slice(lastIndex, match.index) });
    }
    parts.push({ type: "code", lang: match[1], value: match[2] });
    lastIndex = regex.lastIndex;
  }
  if (lastIndex < text.length) {
    parts.push({ type: "text", value: text.slice(lastIndex) });
  }

  return (
    <div className="space-y-2.5 text-[13.5px] leading-[1.65] text-zinc-200">
      {parts.map((part, idx) =>
        part.type === "code" ? (
          <CodeBlock key={idx} lang={part.lang || ""} code={part.value} />
        ) : (
          <div key={idx} className="whitespace-pre-wrap break-words">
            {part.value.split(/(`[^`\n]+`|\*\*[^*]+\*\*)/g).map((seg, i) => {
              if (seg.startsWith("`") && seg.endsWith("`")) {
                return (
                  <code
                    key={i}
                    className="rounded border border-white/10 bg-[#17171C] px-1.5 py-0.5 font-mono text-[12px] text-orange-200"
                  >
                    {seg.slice(1, -1)}
                  </code>
                );
              }
              if (seg.startsWith("**") && seg.endsWith("**")) {
                return (
                  <strong key={i} className="font-semibold text-zinc-100">
                    {seg.slice(2, -2)}
                  </strong>
                );
              }
              return <span key={i}>{seg}</span>;
            })}
          </div>
        )
      )}
    </div>
  );
}

function AssistantMessage({ msg }: { msg: ChatMessage }) {
  const running = msg.status === "running";
  const totalTok = (msg.tokens_in || 0) + (msg.tokens_out || 0);
  return (
    <article className="mx-auto w-full max-w-[780px] space-y-2">
      <div className="flex items-center gap-2 text-[11.5px]">
        <span className="flex h-5 w-5 items-center justify-center rounded-full border border-orange-500/50 bg-[#121215]">
          <Sparkles className="h-3 w-3 text-orange-400" />
        </span>
        <span className="font-medium text-zinc-200">Orbiter</span>
        <span className="font-mono text-[11px] text-zinc-500">
          {msg.subscription || "auto"} · {msg.model || "default"}
        </span>
        {running ? (
          <span className="ml-auto flex items-center gap-1.5 font-mono text-[10.5px] text-orange-400">
            <span className="h-1.5 w-1.5 animate-pulse rounded-full bg-orange-400" />
            executing
          </span>
        ) : (
          <span className="ml-auto font-mono text-[10.5px] text-zinc-500 tabular-nums">
            {totalTok.toLocaleString()} tok
            {msg.latency_ms ? ` · ${(msg.latency_ms / 1000).toFixed(1)}s` : ""}
          </span>
        )}
      </div>

      {msg.thinking && msg.thinking.length > 0 && (
        <ThinkingBlock blocks={msg.thinking} />
      )}
      {msg.tool_calls && msg.tool_calls.length > 0 && (
        <ToolCallsBlock calls={msg.tool_calls} />
      )}

      {running ? (
        <div className="flex items-center gap-2.5 rounded-lg border border-white/10 bg-[#121215] px-3.5 py-3 text-[12.5px] text-zinc-400">
          <span className="h-2 w-2 animate-pulse rounded-full bg-orange-500" />
          Running agent turn on{" "}
          <span className="font-mono text-zinc-200">
            {msg.subscription || "subscription pool"}
          </span>
          …
        </div>
      ) : (
        <div className="pl-7">
          <FormattedContent text={msg.content} />
        </div>
      )}

      {!running && (msg.branch || (msg.gate_status && msg.gate_status !== "none")) && (
        <div className="flex flex-wrap items-center gap-2 pl-7 pt-1 font-mono text-[10.5px] text-zinc-500">
          {msg.branch && (
            <span className="inline-flex items-center gap-1 rounded border border-white/10 bg-[#121215] px-2 py-0.5">
              <GitBranch className="h-3 w-3 text-zinc-400" />
              {msg.branch}
            </span>
          )}
          {msg.gate_status && msg.gate_status !== "none" && (
            <span className="inline-flex items-center gap-1 rounded border border-white/10 bg-[#121215] px-2 py-0.5">
              <ShieldCheck className="h-3 w-3 text-emerald-400" />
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
  onStarterPrompt,
  onOpenSubscriptions,
}: ChatCanvasProps) {
  const endRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    endRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [chat?.messages.length, chat?.updated_at]);

  if (!chat || chat.messages.length === 0) {
    return (
      <div className="flex flex-1 flex-col items-center justify-center overflow-y-auto px-6 py-10">
        <div className="w-full max-w-[600px] text-center">
          <div className="mx-auto mb-5 flex h-11 w-11 items-center justify-center rounded-full border border-orange-500/60 bg-[#121215]">
            <span className="h-3.5 w-3.5 rounded-full bg-zinc-100" />
          </div>
          <h2 className="text-[20px] font-semibold tracking-tight text-zinc-100">
            Orbiter Harness
          </h2>
          <p className="mt-1.5 text-[13px] text-zinc-400">
            Multi-subscription Antigravity orchestrator with isolated git worktrees,
            deterministic gates, and live Chromium side-panel sync.
          </p>

          <div className="mt-7 grid grid-cols-1 gap-2.5 text-left sm:grid-cols-2">
            {[
              {
                title: "Analyze repository",
                desc: "Inspect architecture & suggest top 3 improvements",
                prompt:
                  "Analiza la arquitectura de este repositorio y propón 3 mejoras concretas de alto impacto.",
              },
              {
                title: "Verify Neon route",
                desc: "Quick ping with real latency & token telemetry",
                prompt:
                  "Responde brevemente confirmando el modelo activo y el estado del workspace.",
              },
              {
                title: "Audit test coverage",
                desc: "Identify missing edge cases in Rust modules",
                prompt:
                  "Revisa las pruebas unitarias del proyecto e identifica casos límite faltantes.",
              },
              {
                title: "Link multiple subscriptions",
                desc: "Combine Personal Ultra, Workspace Team & BYOK keys",
                action: onOpenSubscriptions,
              },
            ].map((item) => (
              <button
                key={item.title}
                type="button"
                onClick={() =>
                  item.action ? item.action() : onStarterPrompt(item.prompt!)
                }
                className="rounded-xl border border-white/10 bg-[#121215] p-3.5 text-left transition hover:border-white/20 hover:bg-[#17171C]"
              >
                <div className="text-[12.5px] font-medium text-zinc-100">
                  {item.title}
                </div>
                <div className="mt-1 text-[11.5px] text-zinc-500">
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
                className="mx-auto flex w-full max-w-[780px] justify-end"
              >
                <div className="max-w-[80%] rounded-2xl border border-white/10 bg-[#17171D] px-4 py-2.5 text-[13.5px] leading-relaxed whitespace-pre-wrap text-zinc-100">
                  {m.content}
                </div>
              </div>
            );
          }
          if (m.role === "system") {
            return (
              <div
                key={m.id}
                className="mx-auto w-full max-w-[780px] rounded-lg border border-dashed border-white/10 bg-[#121215] px-3.5 py-2 font-mono text-[11.5px] text-zinc-400"
              >
                {m.content}
              </div>
            );
          }
          return <AssistantMessage key={m.id} msg={m} />;
        })}
        <div ref={endRef} />
      </div>
    </div>
  );
}
