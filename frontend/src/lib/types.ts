export interface ToolCallTrace {
  name: string;
  summary: string;
}

export interface ChatMessage {
  id: string;
  role: "user" | "assistant" | "system";
  content: string;
  subscription?: string | null;
  model?: string | null;
  tokens_in: number;
  tokens_out: number;
  latency_ms: number;
  status: string;
  run_id?: string | null;
  branch?: string | null;
  gate_status?: string | null;
  thinking?: string[];
  tool_calls?: ToolCallTrace[];
  created_at: string;
}

export interface ChatThread {
  id: string;
  title: string;
  repo_path: string;
  subscription?: string | null;
  model: string;
  agent_role: string;
  messages: ChatMessage[];
  total_tokens_in: number;
  total_tokens_out: number;
  context_pct: number;
  created_at: string;
  updated_at: string;
}

export interface RunRecord {
  id: string;
  title: string;
  prompt: string;
  role: string;
  status: string;
  subscription?: string | null;
  model?: string | null;
  repo_path: string;
  worktree_path?: string | null;
  branch?: string | null;
  output: string;
  error?: string | null;
  tokens_in: number;
  tokens_out: number;
  latency_ms: number;
  context_pct: number;
  gate_status: string;
  thinking?: string[];
  tool_calls?: ToolCallTrace[];
  created_at: string;
  updated_at: string;
}

export interface ProfileSnapshot {
  name: string;
  label: string;
  provider: string;
  model: string;
  enabled: boolean;
  roles: string[];
  priority: number;
  max_concurrency: number;
  active_tasks: number;
  total_requests: number;
  total_failures: number;
  total_tokens_in: number;
  total_tokens_out: number;
  estimated_cost_usd: number;
  cooldown_remaining_secs: number;
  status: string;
  last_error?: string | null;
}

export interface RecipeConfig {
  name: string;
  description: string;
  default_role: string;
  use_worktrees: boolean;
  max_gate_retries: number;
  gates: { name: string; command: string; timeout_secs: number }[];
}

export interface LiveEvent {
  id?: number;
  run_id?: string;
  kind: string;
  message: string;
  status?: string | null;
  timestamp?: string;
  created_at?: string;
}

export interface WorktreeInfo {
  path: string;
  branch: string;
  head: string;
  is_orbiter: boolean;
  diff_stat: string;
}

export interface DomElement {
  id: number;
  tag: string;
  role: string;
  label: string;
  selector: string;
  redacted?: boolean;
}

export interface BrowserTabState {
  connected: boolean;
  extension_version?: string | null;
  browser_name?: string | null;
  tab_id?: number | null;
  title: string;
  url: string;
  selection: string;
  text_preview: string;
  screenshot_data_url?: string | null;
  dom_elements?: DomElement[];
  last_seen?: string | null;
}

export interface SessionQuota {
  total_runs: number;
  active_runs: number;
  total_tokens_in: number;
  total_tokens_out: number;
  active_subscriptions: number;
  healthy_subscriptions: number;
}

export interface HarnessState {
  repo_path: string;
  routing: string;
  compact_threshold_pct: number;
  antigravity_ls: boolean;
  orbiter_cua: boolean;
  session_quota: SessionQuota;
  chats: ChatThread[];
  runs: RunRecord[];
  events: LiveEvent[];
  subscriptions: ProfileSnapshot[];
  recipes: RecipeConfig[];
  browser?: BrowserTabState | null;
}

export interface AgyConversation {
  id?: string;
  annotations?: { title?: string };
  state?: { summary?: string; runState?: string };
}

export type MainView = "chat" | "subscriptions" | "swarms" | "worktrees";
export type AuxTab = "quota" | "browser" | "steps" | "diff";
