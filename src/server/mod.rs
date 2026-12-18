use crate::agent::tools::ApprovalPolicy;
use crate::agent::{AgentConfig, AgentEvent};
use crate::browser_bridge::{BrowserCommandResult, BrowserTabState};
use crate::config::{
    detect_orbiter_exe, ensure_profile_dir, save_config, GateConfig, ProviderKind, RoutingStrategy,
    SubscriptionProfile,
};
use crate::desktop::{DesktopBridge, NativeBrowserCmd};
use crate::orchestrator::{worktree, Orchestrator, TaskSpec};
use crate::pool::adapters::antigravity::list_ls_conversations;
use crate::pool::adapters::ToolCallTrace;
use crate::pool::keyring;
use crate::store::{ChatMessage, ChatThread};
use anyhow::Result;
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{header, HeaderValue, Method, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Json, Response};
use axum::routing::{delete, get, post};
use axum::Router;
use chrono::Utc;
use futures_util::stream::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use uuid::Uuid;

const INDEX_HTML: &str = include_str!("../../frontend/dist/index.html");

#[derive(Clone)]
pub struct AppState {
    pub orch: Orchestrator,
    pub repo_path: PathBuf,
    pub desktop: Option<DesktopBridge>,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(serve_index))
        .route("/api/state", get(api_state))
        .route("/api/events", get(api_events))
        .route("/api/antigravity/conversations", get(api_agy_conversations))
        .route("/api/chats", get(api_list_chats).post(api_create_chat))
        .route("/api/chats/:id", get(api_get_chat).delete(api_delete_chat))
        .route("/api/chats/:id/messages", post(api_send_chat_message))
        .route("/api/chats/:id/compact", post(api_compact_chat))
        .route("/api/runs", post(api_create_run))
        .route("/api/agent/runs", post(api_create_agent_run))
        .route("/api/runs/:id", get(api_get_run))
        .route("/api/runs/:id/abort", post(api_abort_run))
        .route("/api/abort-all", post(api_abort_all))
        .route("/api/subscriptions", post(api_add_sub))
        .route("/api/subscriptions/:name", delete(api_delete_sub))
        .route("/api/subscriptions/:name/toggle", post(api_toggle_sub))
        .route("/api/subscriptions/:name/login", post(api_login_sub))
        .route("/api/pool/test", post(api_pool_test))
        .route("/api/routing", post(api_set_routing))
        .route("/api/worktrees", get(api_list_worktrees))
        .route("/api/worktrees/diff", get(api_worktree_diff))
        .route("/api/worktrees/merge", post(api_worktree_merge))
        .route("/api/worktrees/remove", post(api_worktree_remove))
        .route("/api/browser/state", get(api_browser_state))
        .route("/api/browser/heartbeat", post(api_browser_heartbeat))
        .route("/api/browser/commands", get(api_browser_poll).post(api_browser_enqueue))
        .route("/api/browser/results", post(api_browser_result))
        .route("/api/browser/results/:id", get(api_browser_get_result))
        .route("/api/browser/native", post(api_browser_native))
        .layer(middleware::from_fn(cors_layer))
        .with_state(state)
}

async fn cors_layer(req: Request<axum::body::Body>, next: Next) -> Response {
    if req.method() == Method::OPTIONS {
        let mut resp = StatusCode::NO_CONTENT.into_response();
        apply_cors_headers(&mut resp);
        return resp;
    }
    let mut resp = next.run(req).await;
    apply_cors_headers(&mut resp);
    resp
}

fn apply_cors_headers(resp: &mut Response) {
    let h = resp.headers_mut();
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*"));
    h.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static("GET, POST, DELETE, OPTIONS"),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("Content-Type"),
    );
}

pub async fn start_server(
    orch: Orchestrator,
    repo_path: PathBuf,
    port: u16,
    desktop: Option<DesktopBridge>,
) -> Result<(SocketAddr, tokio::task::JoinHandle<()>)> {
    let app = build_router(AppState {
        orch,
        repo_path,
        desktop,
    });
    let listener = tokio::net::TcpListener::bind(("127.0.0.1", port)).await?;
    let addr = listener.local_addr()?;
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    Ok((addr, handle))
}

async fn serve_index() -> Html<&'static str> {
    Html(INDEX_HTML)
}

async fn api_state(State(st): State<AppState>) -> Json<Value> {
    let runs = st.orch.store.list_runs(100).unwrap_or_default();
    let chats = st.orch.store.list_chats(60).unwrap_or_default();
    let events = st.orch.store.list_recent_events(50).unwrap_or_default();
    let subs = st.orch.pool.snapshots();
    let (routing, recipes, compact_threshold) = {
        let cfg = st.orch.config.lock().unwrap();
        (
            cfg.routing.clone(),
            cfg.recipes.clone(),
            cfg.compact_threshold_pct,
        )
    };
    let antigravity_ls = std::env::var("ANTIGRAVITY_LS_ADDRESS").is_ok();
    let orbiter_cua = detect_orbiter_exe().is_some();
    let total_tokens_in: u64 = runs.iter().map(|r| r.tokens_in).sum();
    let total_tokens_out: u64 = runs.iter().map(|r| r.tokens_out).sum();

    Json(json!({
        "repo_path": st.repo_path.to_string_lossy(),
        "routing": routing,
        "compact_threshold_pct": compact_threshold,
        "antigravity_ls": antigravity_ls,
        "orbiter_cua": orbiter_cua,
        "session_quota": {
            "total_runs": runs.len(),
            "active_runs": runs.iter().filter(|r| r.status == "running" || r.status == "queued").count(),
            "total_tokens_in": total_tokens_in,
            "total_tokens_out": total_tokens_out,
            "active_subscriptions": subs.iter().filter(|s| s.enabled).count(),
            "healthy_subscriptions": subs.iter().filter(|s| s.enabled && s.cooldown_remaining_secs == 0).count(),
        },
        "chats": chats,
        "runs": runs,
        "events": events,
        "subscriptions": subs,
        "recipes": recipes,
        "browser": st.orch.browser.get_state(),
    }))
}

async fn api_agy_conversations() -> Json<Value> {
    let convs = list_ls_conversations(20).await;
    Json(json!({ "conversations": convs }))
}

async fn api_events(
    State(st): State<AppState>,
) -> Sse<impl Stream<Item = std::result::Result<Event, Infallible>>> {
    let rx = st.orch.subscribe();
    let stream = BroadcastStream::new(rx).filter_map(|item| match item {
        Ok(ev) => {
            let payload = serde_json::to_string(&ev).unwrap_or_else(|_| "{}".into());
            Some(Ok(Event::default().data(payload)))
        }
        Err(_) => None,
    });
    Sse::new(stream).keep_alive(KeepAlive::default())
}

// --- Chat APIs ---

async fn api_list_chats(State(st): State<AppState>) -> Json<Value> {
    let chats = st.orch.store.list_chats(60).unwrap_or_default();
    Json(json!(chats))
}

#[derive(Deserialize)]
struct CreateChatPayload {
    title: Option<String>,
    subscription: Option<String>,
    model: Option<String>,
    agent_role: Option<String>,
}

async fn api_create_chat(
    State(st): State<AppState>,
    Json(body): Json<CreateChatPayload>,
) -> impl IntoResponse {
    let now = Utc::now().to_rfc3339();
    let chat = ChatThread {
        id: Uuid::new_v4().to_string(),
        title: body
            .title
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "New Conversation".to_string()),
        repo_path: st.repo_path.to_string_lossy().to_string(),
        subscription: body.subscription.filter(|s| !s.trim().is_empty()),
        model: body
            .model
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "pro".to_string()),
        agent_role: body
            .agent_role
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "coder".to_string()),
        messages: vec![],
        total_tokens_in: 0,
        total_tokens_out: 0,
        context_pct: 0,
        created_at: now.clone(),
        updated_at: now,
    };
    if let Err(e) = st.orch.store.upsert_chat(&chat) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    (StatusCode::CREATED, Json(json!(chat))).into_response()
}

async fn api_get_chat(
    State(st): State<AppState>,
    AxPath(id): AxPath<String>,
) -> impl IntoResponse {
    match st.orch.store.get_chat(&id) {
        Ok(Some(chat)) => Json(json!(chat)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "chat not found").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn api_delete_chat(
    State(st): State<AppState>,
    AxPath(id): AxPath<String>,
) -> Json<Value> {
    let _ = st.orch.store.delete_chat(&id);
    Json(json!({ "ok": true }))
}

#[derive(Deserialize)]
struct SendMessagePayload {
    content: String,
    subscription: Option<String>,
    model: Option<String>,
    role: Option<String>,
    use_worktree: Option<bool>,
    recipe: Option<String>,
    /// Run as an autonomous coding agent (loop until done) instead of a single chat turn.
    agent: Option<bool>,
    /// Commands that must pass before the agent may finish.
    verify: Option<Vec<String>>,
    max_iterations: Option<u32>,
}

async fn api_send_chat_message(
    State(st): State<AppState>,
    AxPath(chat_id): AxPath<String>,
    Json(body): Json<SendMessagePayload>,
) -> impl IntoResponse {
    let mut chat = match st.orch.store.get_chat(&chat_id) {
        Ok(Some(c)) => c,
        Ok(None) => return (StatusCode::NOT_FOUND, "chat not found").into_response(),
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };

    let now = Utc::now().to_rfc3339();
    if chat.messages.is_empty() || chat.title == "New Conversation" {
        let trimmed: String = body.content.trim().chars().take(54).collect();
        if !trimmed.is_empty() {
            chat.title = trimmed;
        }
    }

    let sub_override = body.subscription.filter(|s| !s.trim().is_empty());
    let model_override = body
        .model
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| chat.model.clone());
    let role = body
        .role
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| chat.agent_role.clone());

    chat.subscription = sub_override.clone();
    chat.model = model_override.clone();
    chat.agent_role = role.clone();

    let mut context_prompt = String::new();
    // If the Chrome extension bridge is connected, give the agent live tab context + browser control protocol
    let browser_state = st.orch.browser.get_state();
    if browser_state.connected {
        context_prompt.push_str(
            "You are connected to the user's live Chromium browser via the Orbiter Harness Chrome Extension.\n",
        );
        context_prompt.push_str(&format!(
            "Active Tab: \"{}\" ({})\n",
            browser_state.title, browser_state.url
        ));
        if !browser_state.dom_elements.is_empty() {
            context_prompt.push_str("Visible DOM controls [id]:\n");
            for el in browser_state.dom_elements.iter().take(25) {
                context_prompt.push_str(&format!(
                    "  [{}] {} ({}): {}\n",
                    el.id, el.tag, el.role, el.label
                ));
            }
        }
        context_prompt.push_str(
            "When the user asks you to navigate, open a website, click, type, scroll, inspect DOM, or take a screenshot in their browser, emit one or more action blocks in your response:\n\
[BROWSER_ACTION]{\"action\":\"navigate\",\"url\":\"https://example.com\"}[/BROWSER_ACTION]\n\
[BROWSER_ACTION]{\"action\":\"dom_map\"}[/BROWSER_ACTION]\n\
[BROWSER_ACTION]{\"action\":\"dom_click\",\"element_id\":3}[/BROWSER_ACTION]\n\
[BROWSER_ACTION]{\"action\":\"dom_type\",\"element_id\":5,\"text\":\"hello\"}[/BROWSER_ACTION]\n\
[BROWSER_ACTION]{\"action\":\"scroll\",\"delta_y\":500}[/BROWSER_ACTION]\n\
[BROWSER_ACTION]{\"action\":\"screenshot\"}[/BROWSER_ACTION]\n\
Orbiter Harness will execute those blocks immediately on the user's active browser tab.\n\n",
        );
    }

    let history_start = context_prompt.len();
    // Build conversational context from recent turns (last 6 messages)
    let history_slice = if chat.messages.len() > 6 {
        &chat.messages[chat.messages.len() - 6..]
    } else {
        &chat.messages[..]
    };
    if !history_slice.is_empty() {
        context_prompt.push_str("Previous conversation context:\n");
        for m in history_slice {
            let preview: String = m.content.chars().take(800).collect();
            context_prompt.push_str(&format!("[{}]: {}\n", m.role, preview));
        }
        context_prompt.push_str("\nCurrent user request:\n");
    }
    context_prompt.push_str(&body.content);
    let agent_goal = context_prompt[history_start..].to_string();

    let user_msg = ChatMessage {
        id: Uuid::new_v4().to_string(),
        role: "user".to_string(),
        content: body.content.clone(),
        subscription: sub_override.clone(),
        model: Some(model_override.clone()),
        tokens_in: 0,
        tokens_out: 0,
        latency_ms: 0,
        status: "done".to_string(),
        run_id: None,
        branch: None,
        gate_status: None,
        thinking: vec![],
        tool_calls: vec![],
        created_at: now.clone(),
    };

    let assistant_msg_id = Uuid::new_v4().to_string();
    let pending_msg = ChatMessage {
        id: assistant_msg_id.clone(),
        role: "assistant".to_string(),
        content: String::new(),
        subscription: sub_override.clone(),
        model: Some(model_override.clone()),
        tokens_in: 0,
        tokens_out: 0,
        latency_ms: 0,
        status: "running".to_string(),
        run_id: None,
        branch: None,
        gate_status: None,
        thinking: vec![],
        tool_calls: vec![],
        created_at: now.clone(),
    };

    chat.messages.push(user_msg);
    chat.messages.push(pending_msg);
    chat.updated_at = now;
    if let Err(e) = st.orch.store.upsert_chat(&chat) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }

    let spec = TaskSpec {
        title: chat.title.clone(),
        prompt: context_prompt,
        role,
        subscription: sub_override,
        model: Some(model_override),
        repo_path: Some(chat.repo_path.clone()),
        use_worktree: body.use_worktree.unwrap_or(false),
        recipe: body.recipe.filter(|s| !s.trim().is_empty()),
        gates: vec![],
        max_gate_retries: None,
    };

    let agent_cfg = if body.agent.unwrap_or(false) {
        Some(make_agent_cfg(
            agent_goal,
            PathBuf::from(&chat.repo_path),
            Some(chat.title.clone()),
            spec.subscription.clone(),
            spec.model.clone(),
            spec.role.clone(),
            spec.use_worktree,
            body.verify.clone().unwrap_or_default(),
            body.max_iterations,
        ))
    } else {
        None
    };

    let orch = st.orch.clone();
    let browser = st.orch.browser.clone();
    let cid = chat.id.clone();
    let mid = assistant_msg_id.clone();
    tokio::spawn(async move {
        let res = if let Some(cfg) = agent_cfg {
            let orch_live = orch.clone();
            let cid_live = cid.clone();
            let mid_live = mid.clone();
            let mut live_calls: Vec<ToolCallTrace> = Vec::new();
            let mut last_call = String::new();
            let mut on_event = move |ev: AgentEvent| {
                update_chat_progress(&orch_live, &cid_live, &mid_live, &mut live_calls, &mut last_call, &ev);
            };
            orch.run_agent(cfg, &mut on_event, None).await
        } else {
            orch.run_task_sync(spec).await
        };
        if let Ok(Some(mut latest)) = orch.store.get_chat(&cid) {
            match res {
                Ok(rec) => {
                    let mut final_output = if !rec.output.is_empty() {
                        rec.output.clone()
                    } else if let Some(err) = &rec.error {
                        format!("**Error:** {err}")
                    } else {
                        "(empty response)".to_string()
                    };
                    let mut all_tool_calls = rec.tool_calls.clone();

                    // Execute any [BROWSER_ACTION]{...}[/BROWSER_ACTION] blocks emitted by the agent
                    let actions = parse_browser_actions(&final_output);
                    if !actions.is_empty() {
                        let mut exec_notes = Vec::new();
                        for act in actions {
                            let cmd = browser.enqueue_command(
                                act.action.clone(),
                                act.url.clone(),
                                act.selector.clone(),
                                act.element_id,
                                act.text.clone(),
                                act.delta_y,
                            );
                            let mut cmd_result = None;
                            for _ in 0..32 {
                                tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                                if let Some(r) = browser.get_result(&cmd.id) {
                                    cmd_result = Some(r);
                                    break;
                                }
                            }
                            let summary = match cmd_result {
                                Some(r) if r.ok => format!(
                                    "Browser `{}` -> OK ({})",
                                    act.action,
                                    r.url.unwrap_or(r.message)
                                ),
                                Some(r) => {
                                    format!("Browser `{}` -> Error: {}", act.action, r.message)
                                }
                                None => format!(
                                    "Browser `{}` queued (extension polling)",
                                    act.action
                                ),
                            };
                            all_tool_calls.push(crate::pool::adapters::ToolCallTrace {
                                name: format!("browser.{}", act.action),
                                summary: summary.clone(),
                            });
                            exec_notes.push(summary);
                        }
                        final_output = strip_browser_action_tags(&final_output);
                        if !exec_notes.is_empty() {
                            if !final_output.is_empty() {
                                final_output.push_str("\n\n");
                            }
                            final_output.push_str(&exec_notes.join("\n"));
                        }
                    }

                    if let Some(m) = latest.messages.iter_mut().find(|m| m.id == mid) {
                        m.content = final_output;
                        m.subscription = rec.subscription.clone();
                        m.model = rec.model.clone();
                        m.tokens_in = rec.tokens_in;
                        m.tokens_out = rec.tokens_out;
                        m.latency_ms = rec.latency_ms;
                        m.status = rec.status.clone();
                        m.run_id = Some(rec.id.clone());
                        m.branch = rec.branch.clone();
                        m.gate_status = Some(rec.gate_status.clone());
                        m.thinking = rec.thinking.clone();
                        m.tool_calls = all_tool_calls;
                    }
                    latest.total_tokens_in += rec.tokens_in;
                    latest.total_tokens_out += rec.tokens_out;
                    let total = latest.total_tokens_in + latest.total_tokens_out;
                    latest.context_pct = ((total as f64 / 128_000.0) * 100.0).min(100.0) as u8;
                    latest.updated_at = Utc::now().to_rfc3339();
                    let _ = orch.store.upsert_chat(&latest);
                }
                Err(e) => {
                    if let Some(m) = latest.messages.iter_mut().find(|m| m.id == mid) {
                        m.content = format!("**Error:** {e}");
                        m.status = "error".to_string();
                    }
                    latest.updated_at = Utc::now().to_rfc3339();
                    let _ = orch.store.upsert_chat(&latest);
                }
            }
        }
    });

    (StatusCode::ACCEPTED, Json(json!(chat))).into_response()
}

async fn api_compact_chat(
    State(st): State<AppState>,
    AxPath(chat_id): AxPath<String>,
) -> impl IntoResponse {
    let mut chat = match st.orch.store.get_chat(&chat_id) {
        Ok(Some(c)) => c,
        Ok(None) => return (StatusCode::NOT_FOUND, "chat not found").into_response(),
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let count = chat.messages.len();
    if count > 2 {
        let mut summary = format!("Compacted {count} earlier messages. Recent highlights:\n");
        for m in chat.messages.iter().rev().take(3).rev() {
            let snippet: String = m.content.chars().take(160).collect();
            summary.push_str(&format!("- [{}]: {}\n", m.role, snippet.replace('\n', " ")));
        }
        chat.messages = vec![ChatMessage {
            id: Uuid::new_v4().to_string(),
            role: "system".to_string(),
            content: summary,
            subscription: None,
            model: None,
            tokens_in: 0,
            tokens_out: 0,
            latency_ms: 0,
            status: "done".to_string(),
            run_id: None,
            branch: None,
            gate_status: None,
            thinking: vec![],
            tool_calls: vec![],
            created_at: Utc::now().to_rfc3339(),
        }];
        chat.context_pct = 5;
        chat.updated_at = Utc::now().to_rfc3339();
        let _ = st.orch.store.upsert_chat(&chat);
    }
    Json(json!(chat)).into_response()
}

// --- Runs & Subscriptions APIs ---

async fn api_create_run(
    State(st): State<AppState>,
    Json(mut spec): Json<TaskSpec>,
) -> impl IntoResponse {
    if spec.repo_path.is_none() {
        spec.repo_path = Some(st.repo_path.to_string_lossy().to_string());
    }
    match st.orch.spawn_task(spec) {
        Ok(rec) => (StatusCode::CREATED, Json(json!(rec))).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

async fn api_get_run(
    State(st): State<AppState>,
    AxPath(id): AxPath<String>,
) -> impl IntoResponse {
    match st.orch.store.get_run(&id) {
        Ok(Some(rec)) => Json(json!(rec)).into_response(),
        Ok(None) => (StatusCode::NOT_FOUND, "run not found").into_response(),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    }
}

async fn api_abort_run(
    State(st): State<AppState>,
    AxPath(id): AxPath<String>,
) -> Json<Value> {
    let aborted = st.orch.abort_run(&id);
    Json(json!({ "aborted": aborted }))
}

async fn api_abort_all(State(st): State<AppState>) -> Json<Value> {
    let aborted = st.orch.abort_all();
    Json(json!({ "aborted": aborted }))
}

#[derive(Deserialize)]
struct AddSubPayload {
    name: String,
    label: Option<String>,
    provider: String,
    model: String,
    roles: Option<Vec<String>>,
    priority: Option<u32>,
    api_key: Option<String>,
    base_url: Option<String>,
    command: Option<String>,
}

async fn api_add_sub(
    State(st): State<AppState>,
    Json(body): Json<AddSubPayload>,
) -> impl IntoResponse {
    let provider = match ProviderKind::parse(&body.provider) {
        Ok(p) => p,
        Err(e) => return (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    };
    if let Some(key) = body.api_key.as_deref() {
        if !key.trim().is_empty() {
            if let Err(e) = keyring::set_secret(&body.name, key) {
                return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
            }
        }
    }
    let profile_dir = if provider == ProviderKind::AgyProfile {
        ensure_profile_dir(&body.name)
            .ok()
            .map(|p| p.to_string_lossy().to_string())
    } else {
        None
    };

    let profile = SubscriptionProfile {
        name: body.name.clone(),
        provider,
        enabled: true,
        label: body.label.unwrap_or_else(|| body.name.clone()),
        model: body.model,
        roles: body.roles.unwrap_or_else(|| vec!["any".into()]),
        priority: body.priority.unwrap_or(10),
        max_concurrency: 3,
        cooldown_secs: 90,
        base_url: body.base_url,
        api_key_env: None,
        profile_dir,
        command: body.command,
        args: vec![],
        extra_env: HashMap::new(),
        cost_per_m_in: 0.0,
        cost_per_m_out: 0.0,
    };

    let updated_cfg = {
        let mut cfg = st.orch.config.lock().unwrap();
        cfg.subscriptions.retain(|s| s.name != profile.name);
        cfg.subscriptions.push(profile);
        cfg.clone()
    };
    if let Err(e) = save_config(&updated_cfg) {
        return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response();
    }
    st.orch.reload_config(updated_cfg);
    Json(json!({ "ok": true })).into_response()
}

/// Launch an isolated terminal with official CLI auth for multi-account linking (`agy`, `codex`, `claude`).
async fn api_login_sub(
    State(st): State<AppState>,
    AxPath(name): AxPath<String>,
) -> impl IntoResponse {
    let profile = {
        let cfg = st.orch.config.lock().unwrap();
        cfg.subscriptions.iter().find(|s| s.name == name).cloned()
    };
    let Some(p) = profile else {
        return (StatusCode::NOT_FOUND, "subscription not found").into_response();
    };
    let dir = match &p.profile_dir {
        Some(d) if !d.trim().is_empty() => PathBuf::from(d),
        _ => match ensure_profile_dir(&p.name) {
            Ok(d) => d,
            Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
        },
    };
    let bin = match p.provider {
        ProviderKind::AgyProfile => p.command.as_deref().unwrap_or("agy"),
        ProviderKind::CliAgent => p.command.as_deref().unwrap_or("codex"),
        _ => {
            return Json(json!({
                "ok": true,
                "message": "API-based subscription uses Windows Credential Manager (no CLI login needed)."
            }))
            .into_response();
        }
    };

    #[cfg(windows)]
    {
        let script = format!(
            "$env:HOME='{}'; $env:USERPROFILE='{}'; Write-Host 'Orbiter Harness — Official login for profile {}' -ForegroundColor DarkYellow; {}",
            dir.display(),
            dir.display(),
            p.name,
            bin
        );
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "powershell", "-NoExit", "-Command", &script])
            .spawn();
    }

    Json(json!({
        "ok": true,
        "message": format!("Opened isolated terminal for '{}' in {}", p.name, dir.display())
    }))
    .into_response()
}

async fn api_delete_sub(
    State(st): State<AppState>,
    AxPath(name): AxPath<String>,
) -> impl IntoResponse {
    let _ = keyring::delete_secret(&name);
    let updated_cfg = {
        let mut cfg = st.orch.config.lock().unwrap();
        cfg.subscriptions.retain(|s| s.name != name);
        cfg.clone()
    };
    let _ = save_config(&updated_cfg);
    st.orch.reload_config(updated_cfg);
    Json(json!({ "ok": true }))
}

async fn api_toggle_sub(
    State(st): State<AppState>,
    AxPath(name): AxPath<String>,
) -> impl IntoResponse {
    let updated_cfg = {
        let mut cfg = st.orch.config.lock().unwrap();
        if let Some(s) = cfg.subscriptions.iter_mut().find(|s| s.name == name) {
            s.enabled = !s.enabled;
        }
        cfg.clone()
    };
    let _ = save_config(&updated_cfg);
    st.orch.reload_config(updated_cfg);
    Json(json!({ "ok": true }))
}

async fn api_pool_test(State(st): State<AppState>) -> Json<Value> {
    let results = st.orch.pool.health_check_all(&st.repo_path).await;
    Json(json!(results))
}

#[derive(Deserialize)]
struct RoutingPayload {
    routing: RoutingStrategy,
}

async fn api_set_routing(
    State(st): State<AppState>,
    Json(body): Json<RoutingPayload>,
) -> Json<Value> {
    let updated_cfg = {
        let mut cfg = st.orch.config.lock().unwrap();
        cfg.routing = body.routing;
        cfg.clone()
    };
    let _ = save_config(&updated_cfg);
    st.orch.reload_config(updated_cfg);
    Json(json!({ "ok": true }))
}

async fn api_list_worktrees(State(st): State<AppState>) -> Json<Value> {
    let list = worktree::list_worktrees(&st.repo_path)
        .await
        .unwrap_or_default();
    Json(json!(list))
}

#[derive(Deserialize)]
struct DiffQuery {
    path: String,
}

async fn api_worktree_diff(Query(q): Query<DiffQuery>) -> Json<Value> {
    let diff = worktree::worktree_diff(std::path::Path::new(&q.path))
        .await
        .unwrap_or_default();
    Json(json!({ "diff": diff }))
}

#[derive(Deserialize)]
struct MergePayload {
    branch: String,
}

async fn api_worktree_merge(
    State(st): State<AppState>,
    Json(body): Json<MergePayload>,
) -> impl IntoResponse {
    match worktree::merge_branch(&st.repo_path, &body.branch).await {
        Ok(output) => Json(json!({ "ok": true, "output": output })).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, e.to_string()).into_response(),
    }
}

#[derive(Deserialize)]
struct RemoveWtPayload {
    path: String,
    branch: Option<String>,
}

async fn api_worktree_remove(
    State(st): State<AppState>,
    Json(body): Json<RemoveWtPayload>,
) -> Json<Value> {
    let _ = worktree::remove_worktree(
        &st.repo_path,
        std::path::Path::new(&body.path),
        body.branch.as_deref(),
    )
    .await;
    Json(json!({ "ok": true }))
}

// --- Chromium Extension Browser Bridge APIs ---

async fn api_browser_state(State(st): State<AppState>) -> Json<Value> {
    Json(json!(st.orch.browser.get_state()))
}

async fn api_browser_heartbeat(
    State(st): State<AppState>,
    Json(body): Json<BrowserTabState>,
) -> Json<Value> {
    let updated = st.orch.browser.update_heartbeat(body);
    Json(json!(updated))
}

async fn api_browser_poll(State(st): State<AppState>) -> Json<Value> {
    let cmds = st.orch.browser.poll_commands();
    Json(json!({ "commands": cmds }))
}

#[derive(Deserialize)]
struct EnqueueBrowserCmd {
    action: String,
    url: Option<String>,
    selector: Option<String>,
    element_id: Option<u32>,
    text: Option<String>,
    delta_y: Option<i32>,
}

async fn api_browser_enqueue(
    State(st): State<AppState>,
    Json(body): Json<EnqueueBrowserCmd>,
) -> Json<Value> {
    let cmd = st.orch.browser.enqueue_command(
        body.action,
        body.url,
        body.selector,
        body.element_id,
        body.text,
        body.delta_y,
    );
    Json(json!(cmd))
}

async fn api_browser_result(
    State(st): State<AppState>,
    Json(body): Json<BrowserCommandResult>,
) -> Json<Value> {
    st.orch.browser.record_result(body);
    Json(json!({ "ok": true }))
}

async fn api_browser_get_result(
    State(st): State<AppState>,
    AxPath(id): AxPath<String>,
) -> impl IntoResponse {
    match st.orch.browser.get_result(&id) {
        Some(res) => Json(json!(res)).into_response(),
        None => (StatusCode::NOT_FOUND, "result pending").into_response(),
    }
}

async fn api_browser_native(
    State(st): State<AppState>,
    Json(cmd): Json<NativeBrowserCmd>,
) -> Json<Value> {
    if let Some(ref bridge) = st.desktop {
        bridge.send(cmd);
        Json(json!({ "ok": true, "native": true }))
    } else {
        Json(json!({ "ok": false, "native": false }))
    }
}

#[derive(Debug, Deserialize)]
struct ParsedBrowserAction {
    action: String,
    #[serde(default)]
    url: Option<String>,
    #[serde(default)]
    selector: Option<String>,
    #[serde(default)]
    element_id: Option<u32>,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    delta_y: Option<i32>,
}

fn parse_browser_actions(text: &str) -> Vec<ParsedBrowserAction> {
    const START: &str = "[BROWSER_ACTION]";
    const END: &str = "[/BROWSER_ACTION]";
    let mut out = Vec::new();
    let mut rest = text;
    while let Some(s) = rest.find(START) {
        let after_start = &rest[s + START.len()..];
        let Some(e) = after_start.find(END) else {
            break;
        };
        let raw_json = after_start[..e].trim();
        if let Ok(parsed) = serde_json::from_str::<ParsedBrowserAction>(raw_json) {
            out.push(parsed);
        }
        rest = &after_start[e + END.len()..];
    }
    out
}

fn strip_browser_action_tags(text: &str) -> String {
    const START: &str = "[BROWSER_ACTION]";
    const END: &str = "[/BROWSER_ACTION]";
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(s) = rest.find(START) {
        result.push_str(&rest[..s]);
        let after_start = &rest[s + START.len()..];
        if let Some(e) = after_start.find(END) {
            rest = &after_start[e + END.len()..];
        } else {
            rest = "";
            break;
        }
    }
    result.push_str(rest);
    result.trim().to_string()
}

// --- Coding agent (autonomous loop) ---

#[allow(clippy::too_many_arguments)]
fn make_agent_cfg(
    goal: String,
    repo: PathBuf,
    title: Option<String>,
    subscription: Option<String>,
    model: Option<String>,
    role: String,
    use_worktree: bool,
    verify: Vec<String>,
    max_iterations: Option<u32>,
) -> AgentConfig {
    let mut cfg = AgentConfig::new(goal, repo);
    cfg.title = title;
    cfg.subscription = subscription;
    cfg.model = model;
    cfg.role = role;
    cfg.use_worktree = use_worktree;
    cfg.max_iterations = max_iterations.unwrap_or(40).clamp(1, 200);
    cfg.verify = verify
        .into_iter()
        .filter(|c| !c.trim().is_empty())
        .enumerate()
        .map(|(i, command)| GateConfig {
            name: format!("verify-{}", i + 1),
            command,
            timeout_secs: 900,
        })
        .collect();
    // The harness runs unattended: file tools are sandboxed to the working dir and
    // dangerous commands are denied; use a worktree for stronger isolation.
    cfg.policy = ApprovalPolicy::Auto;
    cfg
}

/// Mirror live agent progress into the pending assistant message so the UI shows tool calls as they happen.
fn update_chat_progress(
    orch: &Orchestrator,
    chat_id: &str,
    msg_id: &str,
    calls: &mut Vec<ToolCallTrace>,
    last_call: &mut String,
    ev: &AgentEvent,
) {
    let mut line: Option<String> = None;
    let mut calls_changed = false;
    match ev {
        AgentEvent::Iteration { n, max } => line = Some(format!("Iteration {n}/{max}…")),
        AgentEvent::ToolCall { name, summary } => {
            *last_call = summary.clone();
            calls.push(ToolCallTrace {
                name: name.clone(),
                summary: summary.clone(),
            });
            if calls.len() > 80 {
                calls.remove(0);
            }
            calls_changed = true;
            line = Some(format!("Running {summary}"));
        }
        AgentEvent::ToolResult { ok, summary, .. } => {
            if let Some(c) = calls.last_mut() {
                c.summary = format!("{last_call} · {}{summary}", if *ok { "" } else { "✗ " });
            }
            calls_changed = true;
        }
        AgentEvent::VerifyStart { name, command } => line = Some(format!("Verifying {name}: {command}")),
        AgentEvent::VerifyResult { name, passed, .. } => {
            line = Some(format!(
                "Verification {name} {}",
                if *passed { "passed" } else { "failed — agent is fixing it" }
            ))
        }
        AgentEvent::Nudge(m) => line = Some(format!("↻ {m}")),
        _ => return,
    }

    if let Ok(Some(mut chat)) = orch.store.get_chat(chat_id) {
        if let Some(m) = chat.messages.iter_mut().find(|m| m.id == msg_id) {
            if let Some(l) = line {
                m.content = l;
            }
            if calls_changed {
                m.tool_calls = calls.clone();
            }
        }
        let _ = orch.store.upsert_chat(&chat);
    }
}

#[derive(Deserialize)]
struct AgentRunPayload {
    goal: String,
    title: Option<String>,
    subscription: Option<String>,
    model: Option<String>,
    role: Option<String>,
    repo_path: Option<String>,
    use_worktree: Option<bool>,
    verify: Option<Vec<String>>,
    max_iterations: Option<u32>,
}

async fn api_create_agent_run(
    State(st): State<AppState>,
    Json(body): Json<AgentRunPayload>,
) -> impl IntoResponse {
    if body.goal.trim().is_empty() {
        return (StatusCode::BAD_REQUEST, "goal must not be empty").into_response();
    }
    let repo = body
        .repo_path
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| st.repo_path.clone());
    let cfg = make_agent_cfg(
        body.goal,
        repo,
        body.title.filter(|s| !s.trim().is_empty()),
        body.subscription.filter(|s| !s.trim().is_empty()),
        body.model.filter(|s| !s.trim().is_empty()),
        body.role
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "coder".to_string()),
        body.use_worktree.unwrap_or(false),
        body.verify.unwrap_or_default(),
        body.max_iterations,
    );
    let rec = match st.orch.new_agent_record(&cfg) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()).into_response(),
    };
    let orch = st.orch.clone();
    let rec_for_task = rec.clone();
    tokio::spawn(async move {
        let mut noop = |_ev: AgentEvent| {};
        orch.execute_agent(rec_for_task, cfg, &mut noop, None).await;
    });
    (StatusCode::ACCEPTED, Json(json!(rec))).into_response()
}
