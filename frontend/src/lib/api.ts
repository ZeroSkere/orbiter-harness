import type {
  AgyConversation,
  ChatThread,
  HarnessState,
  RunRecord,
  WorktreeInfo,
} from "./types";

async function req<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(path, {
    headers: { "Content-Type": "application/json" },
    ...init,
  });
  if (!res.ok) {
    throw new Error((await res.text()) || `HTTP ${res.status}`);
  }
  return res.json() as Promise<T>;
}

export const api = {
  getState: () => req<HarnessState>("/api/state"),
  getAgyConversations: () =>
    req<{ conversations: AgyConversation[] }>("/api/antigravity/conversations"),
  getWorktrees: () => req<WorktreeInfo[]>("/api/worktrees"),
  getWorktreeDiff: (path: string) =>
    req<{ diff: string }>(`/api/worktrees/diff?path=${encodeURIComponent(path)}`),
  mergeWorktree: (branch: string) =>
    req<{ ok: boolean; output: string }>("/api/worktrees/merge", {
      method: "POST",
      body: JSON.stringify({ branch }),
    }),
  removeWorktree: (path: string, branch?: string) =>
    req<{ ok: boolean }>("/api/worktrees/remove", {
      method: "POST",
      body: JSON.stringify({ path, branch: branch || null }),
    }),
  createChat: (body: {
    title?: string;
    subscription?: string | null;
    model?: string;
    agent_role?: string;
  }) =>
    req<ChatThread>("/api/chats", {
      method: "POST",
      body: JSON.stringify(body),
    }),
  deleteChat: (id: string) =>
    req<{ ok: boolean }>(`/api/chats/${encodeURIComponent(id)}`, {
      method: "DELETE",
    }),
  sendChatMessage: (
    chatId: string,
    body: {
      content: string;
      subscription?: string | null;
      model?: string;
      role?: string;
      use_worktree?: boolean;
      recipe?: string | null;
      agent?: boolean;
      verify?: string[];
      max_iterations?: number;
    }
  ) =>
    req<ChatThread>(`/api/chats/${encodeURIComponent(chatId)}/messages`, {
      method: "POST",
      body: JSON.stringify(body),
    }),
  compactChat: (chatId: string) =>
    req<ChatThread>(`/api/chats/${encodeURIComponent(chatId)}/compact`, {
      method: "POST",
    }),
  createRun: (body: Record<string, unknown>) =>
    req<RunRecord>("/api/runs", { method: "POST", body: JSON.stringify(body) }),
  getRun: (id: string) => req<RunRecord>(`/api/runs/${encodeURIComponent(id)}`),
  abortRun: (id: string) =>
    req<{ aborted: boolean }>(`/api/runs/${encodeURIComponent(id)}/abort`, {
      method: "POST",
    }),
  abortAll: () => req<{ aborted: number }>("/api/abort-all", { method: "POST" }),
  addSubscription: (body: Record<string, unknown>) =>
    req<{ ok: boolean }>("/api/subscriptions", {
      method: "POST",
      body: JSON.stringify(body),
    }),
  toggleSubscription: (name: string) =>
    req<{ ok: boolean }>(`/api/subscriptions/${encodeURIComponent(name)}/toggle`, {
      method: "POST",
    }),
  deleteSubscription: (name: string) =>
    req<{ ok: boolean }>(`/api/subscriptions/${encodeURIComponent(name)}`, {
      method: "DELETE",
    }),
  loginSubscription: (name: string) =>
    req<{ ok: boolean; message: string }>(
      `/api/subscriptions/${encodeURIComponent(name)}/login`,
      { method: "POST" }
    ),
  testPool: () =>
    req<
      {
        profile: string;
        provider: string;
        healthy: boolean;
        latency_ms: number;
        detail: string;
      }[]
    >("/api/pool/test", { method: "POST" }),
  setRouting: (routing: string) =>
    req<{ ok: boolean }>("/api/routing", {
      method: "POST",
      body: JSON.stringify({ routing }),
    }),
  sendBrowserCommand: (body: {
    action: string;
    url?: string;
    selector?: string;
    text?: string;
    delta_y?: number;
  }) =>
    req<{ id: string }>("/api/browser/commands", {
      method: "POST",
      body: JSON.stringify(body),
    }),
  nativeBrowser: (body: {
    action: "navigate" | "bounds" | "hide" | "back" | "forward" | "reload";
    url?: string;
    x?: number;
    y?: number;
    width?: number;
    height?: number;
  }) =>
    req<{ ok: boolean; native: boolean }>("/api/browser/native", {
      method: "POST",
      body: JSON.stringify(body),
    }),
};
