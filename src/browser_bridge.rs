use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DomElement {
    pub id: u32,
    pub tag: String,
    pub role: String,
    pub label: String,
    pub selector: String,
    #[serde(default)]
    pub redacted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BrowserTabState {
    pub connected: bool,
    pub extension_version: Option<String>,
    pub browser_name: Option<String>,
    pub tab_id: Option<i64>,
    pub title: String,
    pub url: String,
    pub selection: String,
    pub text_preview: String,
    pub screenshot_data_url: Option<String>,
    #[serde(default)]
    pub dom_elements: Vec<DomElement>,
    pub last_seen: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserCommand {
    pub id: String,
    pub action: String, // "navigate" | "read_page" | "dom_map" | "dom_click" | "dom_type" | "clear_marks" | "click" | "type" | "scroll" | "screenshot"
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub selector: Option<String>,
    #[serde(default)]
    pub element_id: Option<u32>,
    #[serde(default)]
    pub text: Option<String>,
    #[serde(default)]
    pub delta_y: Option<i32>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrowserCommandResult {
    pub command_id: String,
    pub ok: bool,
    pub message: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub text_preview: Option<String>,
    #[serde(default)]
    pub screenshot_data_url: Option<String>,
    #[serde(default)]
    pub dom_elements: Option<Vec<DomElement>>,
    pub finished_at: String,
}

#[derive(Clone, Default)]
pub struct BrowserBridge {
    inner: Arc<Mutex<BridgeInner>>,
}

#[derive(Default)]
struct BridgeInner {
    state: BrowserTabState,
    pending: VecDeque<BrowserCommand>,
    results: HashMap<String, BrowserCommandResult>,
}

impl BrowserBridge {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn update_heartbeat(&self, mut next: BrowserTabState) -> BrowserTabState {
        let mut inner = self.inner.lock().unwrap();
        next.connected = true;
        next.last_seen = Some(Utc::now().to_rfc3339());
        if next.screenshot_data_url.is_none() {
            next.screenshot_data_url = inner.state.screenshot_data_url.clone();
        }
        if next.dom_elements.is_empty() && !inner.state.dom_elements.is_empty() && next.url == inner.state.url {
            next.dom_elements = inner.state.dom_elements.clone();
        }
        inner.state = next.clone();
        next
    }

    pub fn get_state(&self) -> BrowserTabState {
        let inner = self.inner.lock().unwrap();
        inner.state.clone()
    }

    pub fn enqueue_command(
        &self,
        action: String,
        url: Option<String>,
        selector: Option<String>,
        element_id: Option<u32>,
        text: Option<String>,
        delta_y: Option<i32>,
    ) -> BrowserCommand {
        let cmd = BrowserCommand {
            id: Uuid::new_v4().to_string(),
            action,
            url,
            selector,
            element_id,
            text,
            delta_y,
            created_at: Utc::now().to_rfc3339(),
        };
        let mut inner = self.inner.lock().unwrap();
        inner.pending.push_back(cmd.clone());
        if inner.pending.len() > 50 {
            inner.pending.pop_front();
        }
        cmd
    }

    pub fn poll_commands(&self) -> Vec<BrowserCommand> {
        let mut inner = self.inner.lock().unwrap();
        inner.pending.drain(..).collect()
    }

    pub fn record_result(&self, mut res: BrowserCommandResult) {
        res.finished_at = Utc::now().to_rfc3339();
        let mut inner = self.inner.lock().unwrap();
        if let Some(t) = &res.title {
            inner.state.title = t.clone();
        }
        if let Some(u) = &res.url {
            inner.state.url = u.clone();
        }
        if let Some(txt) = &res.text_preview {
            inner.state.text_preview = txt.clone();
        }
        if let Some(shot) = &res.screenshot_data_url {
            inner.state.screenshot_data_url = Some(shot.clone());
        }
        if let Some(els) = &res.dom_elements {
            inner.state.dom_elements = els.clone();
        }
        inner.state.connected = true;
        inner.state.last_seen = Some(res.finished_at.clone());
        inner.results.insert(res.command_id.clone(), res);
        if inner.results.len() > 100 {
            inner.results.clear();
        }
    }

    pub fn get_result(&self, command_id: &str) -> Option<BrowserCommandResult> {
        let inner = self.inner.lock().unwrap();
        inner.results.get(command_id).cloned()
    }
}
