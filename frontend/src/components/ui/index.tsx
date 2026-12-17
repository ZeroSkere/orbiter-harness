import { useEffect, useRef, type ButtonHTMLAttributes, type ReactNode } from "react";
import { AlertTriangle, X } from "lucide-react";

type ButtonVariant = "primary" | "secondary" | "ghost" | "danger";
type ButtonSize = "xs" | "sm" | "md";

interface ButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: ButtonVariant;
  size?: ButtonSize;
}

const BTN_VARIANTS: Record<ButtonVariant, string> = {
  primary:
    "bg-[var(--accent)] text-[#0A0D14] border border-transparent font-medium hover:bg-[var(--accent-hover)] disabled:opacity-40",
  secondary:
    "bg-[var(--bg-elevated)] text-[var(--text-primary)] border border-[var(--border-subtle)] hover:bg-[var(--bg-hover)] hover:border-[var(--border-strong)] disabled:opacity-40",
  ghost:
    "bg-transparent text-[var(--text-secondary)] border border-transparent hover:bg-[var(--bg-hover)] hover:text-[var(--text-primary)] disabled:opacity-40",
  danger:
    "bg-[var(--status-error-bg)] text-[var(--status-error)] border border-[rgba(224,99,99,0.28)] hover:bg-[rgba(224,99,99,0.18)] disabled:opacity-40",
};

const BTN_SIZES: Record<ButtonSize, string> = {
  xs: "h-6 px-2 text-[11px] gap-1 rounded-[5px]",
  sm: "h-7 px-2.5 text-[12px] gap-1.5 rounded-[6px]",
  md: "h-8 px-3 text-[12.5px] gap-2 rounded-[7px]",
};

export function Button({
  variant = "secondary",
  size = "sm",
  className = "",
  type = "button",
  ...rest
}: ButtonProps) {
  return (
    <button
      type={type}
      className={`inline-flex shrink-0 items-center justify-center whitespace-nowrap transition duration-150 focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-[var(--accent)] ${BTN_VARIANTS[variant]} ${BTN_SIZES[size]} ${className}`}
      {...rest}
    />
  );
}

export type SemanticTone = "success" | "warning" | "error" | "info" | "neutral";

const DOT_COLORS: Record<SemanticTone, string> = {
  success: "bg-[var(--status-success)]",
  warning: "bg-[var(--status-warning)]",
  error: "bg-[var(--status-error)]",
  info: "bg-[var(--status-info)]",
  neutral: "bg-[var(--text-tertiary)]",
};

const BADGE_STYLES: Record<SemanticTone, string> = {
  success: "bg-[var(--status-success-bg)] text-[var(--status-success)] border-[rgba(63,185,121,0.24)]",
  warning: "bg-[var(--status-warning-bg)] text-[var(--status-warning)] border-[rgba(217,166,72,0.24)]",
  error: "bg-[var(--status-error-bg)] text-[var(--status-error)] border-[rgba(224,99,99,0.24)]",
  info: "bg-[var(--status-info-bg)] text-[var(--status-info)] border-[rgba(100,137,245,0.28)]",
  neutral: "bg-[var(--bg-elevated)] text-[var(--text-secondary)] border-[var(--border-subtle)]",
};

export function statusToTone(status: string): SemanticTone {
  switch (status.toLowerCase()) {
    case "ready":
    case "done":
    case "passed":
    case "connected":
    case "live":
    case "detected":
      return "success";
    case "running":
    case "busy":
      return "info";
    case "queued":
    case "cooldown":
    case "standby":
    case "reconnecting":
      return "warning";
    case "failed":
    case "error":
    case "aborted":
      return "error";
    default:
      return "neutral";
  }
}

export function StatusDot({
  tone,
  pulse = false,
}: {
  tone: SemanticTone;
  pulse?: boolean;
}) {
  return (
    <span
      className={`inline-block h-1.5 w-1.5 shrink-0 rounded-full ${DOT_COLORS[tone]} ${
        pulse ? "animate-pulse" : ""
      }`}
    />
  );
}

export function Badge({
  tone = "neutral",
  pulse = false,
  children,
  className = "",
}: {
  tone?: SemanticTone;
  pulse?: boolean;
  children: ReactNode;
  className?: string;
}) {
  return (
    <span
      className={`inline-flex items-center gap-1.5 rounded-[5px] border px-1.5 py-0.5 font-mono text-[10.5px] leading-none tabular-nums ${BADGE_STYLES[tone]} ${className}`}
    >
      <StatusDot tone={tone} pulse={pulse} />
      {children}
    </span>
  );
}

export function SectionHeader({
  title,
  count,
  action,
  className = "",
}: {
  title: string;
  count?: number | string;
  action?: ReactNode;
  className?: string;
}) {
  return (
    <div className={`flex items-center justify-between gap-2 ${className}`}>
      <div className="flex items-center gap-1.5 text-[10px] font-semibold tracking-[0.08em] text-[var(--text-tertiary)] uppercase">
        <span>{title}</span>
        {count !== undefined && (
          <span className="font-mono text-[10px] font-normal tabular-nums text-[var(--text-tertiary)]">
            {count}
          </span>
        )}
      </div>
      {action}
    </div>
  );
}

export function KeyValueRow({
  label,
  value,
  tone,
  pulse,
}: {
  label: string;
  value: ReactNode;
  tone?: SemanticTone;
  pulse?: boolean;
}) {
  return (
    <div className="flex items-center justify-between gap-3 border-b border-[var(--border-muted)] py-2 text-[12px] last:border-b-0">
      <span className="text-[var(--text-secondary)]">{label}</span>
      <span className="inline-flex items-center gap-1.5 font-mono text-[11.5px] tabular-nums text-[var(--text-primary)]">
        {tone && <StatusDot tone={tone} pulse={pulse} />}
        {value}
      </span>
    </div>
  );
}

export function EmptyState({
  icon,
  title,
  description,
  action,
}: {
  icon?: ReactNode;
  title: string;
  description: string;
  action?: ReactNode;
}) {
  return (
    <div className="flex flex-col items-center justify-center rounded-[var(--radius-md)] border border-dashed border-[var(--border-subtle)] bg-[var(--bg-subtle)] px-6 py-10 text-center">
      {icon && (
        <div className="mb-3 flex h-9 w-9 items-center justify-center rounded-[var(--radius-md)] border border-[var(--border-subtle)] bg-[var(--bg-elevated)] text-[var(--text-secondary)]">
          {icon}
        </div>
      )}
      <div className="text-[13px] font-medium text-[var(--text-primary)]">{title}</div>
      <p className="mt-1 max-w-sm text-[12px] text-[var(--text-secondary)]">{description}</p>
      {action && <div className="mt-4">{action}</div>}
    </div>
  );
}

export function Skeleton({ className = "h-4 w-full" }: { className?: string }) {
  return (
    <div
      className={`animate-pulse rounded-[var(--radius-sm)] bg-[var(--bg-elevated)] ${className}`}
    />
  );
}

export function ConfirmDialog({
  open,
  title,
  message,
  confirmLabel = "Confirm",
  onConfirm,
  onClose,
}: {
  open: boolean;
  title: string;
  message: string;
  confirmLabel?: string;
  onConfirm: () => void;
  onClose: () => void;
}) {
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
      className="m-auto w-[min(420px,92vw)] rounded-[var(--radius-lg)] border border-[var(--border-subtle)] bg-[var(--bg-subtle)] p-0 text-[var(--text-primary)]"
    >
      <div className="flex items-center justify-between border-b border-[var(--border-subtle)] px-4 py-3">
        <div className="flex items-center gap-2 text-[13px] font-semibold">
          <AlertTriangle className="h-4 w-4 text-[var(--status-error)]" />
          <span>{title}</span>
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
      <div className="px-4 py-4 text-[12.5px] leading-relaxed text-[var(--text-secondary)]">
        {message}
      </div>
      <div className="flex justify-end gap-2 border-t border-[var(--border-subtle)] bg-[var(--bg-canvas)] px-4 py-2.5">
        <Button variant="secondary" size="sm" onClick={onClose}>
          Cancel
        </Button>
        <Button
          variant="danger"
          size="sm"
          onClick={() => {
            onConfirm();
            onClose();
          }}
        >
          {confirmLabel}
        </Button>
      </div>
    </dialog>
  );
}
