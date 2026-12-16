use crate::config::{
    detect_orbiter_exe, ensure_profile_dir, save_config, ProviderKind, RoutingStrategy,
    SubscriptionProfile,
};
use crate::orchestrator::{worktree, Orchestrator, TaskSpec};
use crate::pool::keyring;
use anyhow::Result;
use axum::extract::{Path as AxPath, Query, State};
use axum::http::{header, StatusCode};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{Html, IntoResponse, Json};
use axum::routing::{delete, get, post};
use axum::Router;
use futures_util::stream::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::convert::Infallible;
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;

const INDEX_HTML: &str = include_str!("../../ui/index.html");
const STYLES_CSS: &str = include_str!("../../ui/styles.css");
const APP_JS: &str = include_str!("../../ui/app.js");

#[derive(Clone)]
pub struct AppState {
    pub orch: Orchestrator,
    pub repo_path: PathBuf,
}

pub fn build_router(state: AppState) -> Router {
    Router::new()
        .route("/", get(serve_index))
        .route("/styles.css", get(serve_css))
        .route("/app.js", get(serve_js))
        .route("/api/state", get(api_state))
        .route("/api/events", get(api_events))
        .route("/api/runs", post(api_create_run))
        .route("/api/runs/:id", get(api_get_run))
        .route("/api/runs/:id/abort", post(api_abort_run))
        .route("/api/abort-all", post(api_abort_all))
        .route("/api/subscriptions", post(api_add_sub))
        .route("/api/subscriptions/:name", delete(api_delete_sub))
        .route("/api/subscriptions/:name/toggle", post(api_toggle_sub))
        .route("/api/pool/test", post(api_pool_test))
        .route("/api/routing", post(api_set_routing))
        .route("/api/worktrees", get(api_list_worktrees))
        .route("/api/worktrees/diff", get(api_worktree_diff))
        .route("/api/worktrees/merge", post(api_worktree_merge))
        .route("/api/worktrees/remove", post(api_worktree_remove))
        .with_state(state)
}

pub async fn start_server(
    orch: Orchestrator,
    repo_path: PathBuf,
    port: u16,
) -> Result<(SocketAddr, tokio::task::JoinHandle<()>)> {
    let app = build_router(AppState { orch, repo_path });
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

async fn serve_css() -> impl IntoResponse {
    ([(header::CONTENT_TYPE, "text/css; charset=utf-8")], STYLES_CSS)
}

async fn serve_js() -> impl IntoResponse {
    (
        [(header::CONTENT_TYPE, "application/javascript; charset=utf-8")],
        APP_JS,
    )
}

async fn api_state(State(st): State<AppState>) -> Json<Value> {
    let runs = st.orch.store.list_runs(100).unwrap_or_default();
    let subs = st.orch.pool.snapshots();
    let (routing, recipes) = {
        let cfg = st.orch.config.lock().unwrap();
        (cfg.routing.clone(), cfg.recipes.clone())
    };
    let antigravity_ls = std::env::var("ANTIGRAVITY_LS_ADDRESS").is_ok();
    let orbiter_cua = detect_orbiter_exe().is_some();
    Json(json!({
        "repo_path": st.repo_path.to_string_lossy(),
        "routing": routing,
        "antigravity_ls": antigravity_ls,
        "orbiter_cua": orbiter_cua,
        "runs": runs,
        "subscriptions": subs,
        "recipes": recipes,
    }))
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
