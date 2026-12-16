use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRecord {
    pub id: String,
    pub title: String,
    pub prompt: String,
    pub role: String,
    pub status: String,
    pub subscription: Option<String>,
    pub model: Option<String>,
    pub repo_path: String,
    pub worktree_path: Option<String>,
    pub branch: Option<String>,
    pub output: String,
    pub error: Option<String>,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub latency_ms: u64,
    pub context_pct: u8,
    pub gate_status: String,
    #[serde(default)]
    pub thinking: Vec<String>,
    #[serde(default)]
    pub tool_calls: Vec<crate::pool::adapters::ToolCallTrace>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunEvent {
    pub id: i64,
    pub run_id: String,
    pub kind: String,
    pub message: String,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub id: String,
    pub role: String, // "user" | "assistant" | "system"
    pub content: String,
    pub subscription: Option<String>,
    pub model: Option<String>,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub latency_ms: u64,
    pub status: String, // "done" | "running" | "error"
    pub run_id: Option<String>,
    pub branch: Option<String>,
    pub gate_status: Option<String>,
    #[serde(default)]
    pub thinking: Vec<String>,
    #[serde(default)]
    pub tool_calls: Vec<crate::pool::adapters::ToolCallTrace>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatThread {
    pub id: String,
    pub title: String,
    pub repo_path: String,
    pub subscription: Option<String>,
    pub model: String,
    pub agent_role: String,
    pub messages: Vec<ChatMessage>,
    pub total_tokens_in: u64,
    pub total_tokens_out: u64,
    pub context_pct: u8,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct PersistedState {
    next_event_id: i64,
    runs: Vec<RunRecord>,
    events: Vec<RunEvent>,
    #[serde(default)]
    chats: Vec<ChatThread>,
}

/// 100% pure-Rust atomic JSON persistence (zero C/SQLite build dependencies).
#[derive(Clone)]
pub struct Store {
    path: PathBuf,
    state: Arc<Mutex<PersistedState>>,
}

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let state = if path.exists() {
            let raw = fs::read_to_string(path)
                .with_context(|| format!("failed to read state file {}", path.display()))?;
            serde_json::from_str(&raw).unwrap_or_default()
        } else {
            PersistedState::default()
        };
        Ok(Self {
            path: path.to_path_buf(),
            state: Arc::new(Mutex::new(state)),
        })
    }

    fn flush_locked(&self, st: &PersistedState) -> Result<()> {
        let tmp = self.path.with_extension("json.tmp");
        let data = serde_json::to_string_pretty(st)?;
        fs::write(&tmp, data)?;
        fs::rename(&tmp, &self.path)?;
        Ok(())
    }

    pub fn insert_run(&self, run: &RunRecord) -> Result<()> {
        let mut st = self.state.lock().unwrap();
        st.runs.retain(|r| r.id != run.id);
        st.runs.insert(0, run.clone());
        if st.runs.len() > 500 {
            st.runs.truncate(500);
        }
        self.flush_locked(&st)
    }

    pub fn update_run(&self, run: &RunRecord) -> Result<()> {
        let mut st = self.state.lock().unwrap();
        let mut updated = run.clone();
        updated.updated_at = Utc::now().to_rfc3339();
        if let Some(existing) = st.runs.iter_mut().find(|r| r.id == run.id) {
            *existing = updated;
        } else {
            st.runs.insert(0, updated);
        }
        self.flush_locked(&st)
    }

    pub fn get_run(&self, id: &str) -> Result<Option<RunRecord>> {
        let st = self.state.lock().unwrap();
        Ok(st.runs.iter().find(|r| r.id == id).cloned())
    }

    pub fn list_runs(&self, limit: usize) -> Result<Vec<RunRecord>> {
        let st = self.state.lock().unwrap();
        Ok(st.runs.iter().take(limit).cloned().collect())
    }

    pub fn append_event(&self, run_id: &str, kind: &str, message: &str) -> Result<RunEvent> {
        let mut st = self.state.lock().unwrap();
        st.next_event_id += 1;
        let ev = RunEvent {
            id: st.next_event_id,
            run_id: run_id.to_string(),
            kind: kind.to_string(),
            message: message.to_string(),
            created_at: Utc::now().to_rfc3339(),
        };
        st.events.push(ev.clone());
        if st.events.len() > 2000 {
            let drain_n = st.events.len() - 2000;
            st.events.drain(0..drain_n);
        }
        self.flush_locked(&st)?;
        Ok(ev)
    }

    pub fn list_events(&self, run_id: &str, limit: usize) -> Result<Vec<RunEvent>> {
        let st = self.state.lock().unwrap();
        let mut matched: Vec<RunEvent> = st
            .events
            .iter()
            .filter(|e| e.run_id == run_id)
            .cloned()
            .collect();
        if matched.len() > limit {
            matched = matched.split_off(matched.len() - limit);
        }
        Ok(matched)
    }

    pub fn list_recent_events(&self, limit: usize) -> Result<Vec<RunEvent>> {
        let st = self.state.lock().unwrap();
        let mut all = st.events.clone();
        if all.len() > limit {
            all = all.split_off(all.len() - limit);
        }
        all.reverse();
        Ok(all)
    }

    // --- Multi-turn Chat Threads ---

    pub fn upsert_chat(&self, chat: &ChatThread) -> Result<()> {
        let mut st = self.state.lock().unwrap();
        st.chats.retain(|c| c.id != chat.id);
        st.chats.insert(0, chat.clone());
        if st.chats.len() > 200 {
            st.chats.truncate(200);
        }
        self.flush_locked(&st)
    }

    pub fn get_chat(&self, id: &str) -> Result<Option<ChatThread>> {
        let st = self.state.lock().unwrap();
        Ok(st.chats.iter().find(|c| c.id == id).cloned())
    }

    pub fn list_chats(&self, limit: usize) -> Result<Vec<ChatThread>> {
        let st = self.state.lock().unwrap();
        Ok(st.chats.iter().take(limit).cloned().collect())
    }

    pub fn delete_chat(&self, id: &str) -> Result<()> {
        let mut st = self.state.lock().unwrap();
        st.chats.retain(|c| c.id != id);
        self.flush_locked(&st)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn store_roundtrip_run_and_events() {
        let dir =
            std::env::temp_dir().join(format!("orbiter-harness-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&dir.join("state.json")).unwrap();
        let now = Utc::now().to_rfc3339();
        let run = RunRecord {
            id: "run-1".into(),
            title: "Test task".into(),
            prompt: "hello".into(),
            role: "coder".into(),
            status: "queued".into(),
            subscription: Some("sub-a".into()),
            model: Some("flash".into()),
            repo_path: ".".into(),
            worktree_path: None,
            branch: None,
            output: String::new(),
            error: None,
            tokens_in: 0,
            tokens_out: 0,
            latency_ms: 0,
            context_pct: 0,
            gate_status: "none".into(),
            thinking: vec![],
            tool_calls: vec![],
            created_at: now.clone(),
            updated_at: now,
        };
        store.insert_run(&run).unwrap();
        store.append_event("run-1", "info", "started").unwrap();

        let fetched = store.get_run("run-1").unwrap().unwrap();
        assert_eq!(fetched.title, "Test task");
        let events = store.list_events("run-1", 10).unwrap();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].message, "started");

        let _ = std::fs::remove_dir_all(dir);
    }
}
