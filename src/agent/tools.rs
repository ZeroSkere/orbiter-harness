//! Sandboxed coding tools for the Orbiter agent loop.
//!
//! All file tools are confined to the agent's working directory (lexical path
//! sandbox) and never touch `.git`. `run_command` has a deny-list for obviously
//! destructive commands and optional interactive approval. This is a safety
//! guard rail, not a security boundary — run risky goals inside a git worktree.

use serde_json::Value;
use std::path::{Component, Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;
use tokio::process::Command;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalPolicy {
    /// Every tool runs without asking.
    Auto,
    /// File tools run freely; `run_command` asks the user first.
    AskCommands,
    /// Only read-only tools (list_dir, read_file, search).
    ReadOnly,
}

impl ApprovalPolicy {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "auto" | "yes" | "yolo" => Some(Self::Auto),
            "ask" | "default" | "commands" => Some(Self::AskCommands),
            "ro" | "readonly" | "read-only" | "read_only" => Some(Self::ReadOnly),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::AskCommands => "ask-commands",
            Self::ReadOnly => "read-only",
        }
    }
}

/// Callback used to ask the human before a risky action. Returns `true` to allow.
pub type Approver = dyn Fn(&str) -> bool + Send + Sync;

#[derive(Debug, Clone)]
pub struct ToolOutcome {
    pub ok: bool,
    pub summary: String,
    pub output: String,
    /// Relative path of a file this call created or modified.
    pub touched: Option<String>,
    pub ran_command: bool,
}

impl ToolOutcome {
    fn success(summary: impl Into<String>, output: impl Into<String>) -> Self {
        Self {
            ok: true,
            summary: summary.into(),
            output: output.into(),
            touched: None,
            ran_command: false,
        }
    }

    fn failure(msg: impl Into<String>) -> Self {
        let m = msg.into();
        Self {
            ok: false,
            summary: m.clone(),
            output: m,
            touched: None,
            ran_command: false,
        }
    }
}

const BLOCKED_COMMANDS: &[&str] = &[
    "rm -rf /",
    "rm -rf ~",
    "rm -rf *",
    "format-volume",
    "format c:",
    "mkfs",
    ":(){",
    "shutdown",
    "restart-computer",
    "stop-computer",
    "reg delete",
    "git push",
    "remove-item -recurse -force c:\\",
    "remove-item -path c:\\ -recurse",
    "del /s /q c:\\",
    "rd /s /q c:\\",
    "rmdir /s /q c:\\",
    "diskpart",
    "cipher /w",
];

const SKIP_DIRS: &[&str] = &[
    ".git",
    "target",
    "node_modules",
    "dist",
    ".next",
    "__pycache__",
    ".venv",
    "build",
];

pub fn clip(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars).collect();
        format!("{head}\n…[truncated]")
    }
}

fn normalize(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn comps_lower(p: &Path) -> Vec<String> {
    p.components()
        .map(|c| c.as_os_str().to_string_lossy().to_lowercase())
        .collect()
}

fn is_inside(root: &Path, candidate: &Path) -> bool {
    if cfg!(windows) {
        let r = comps_lower(root);
        let c = comps_lower(candidate);
        c.len() >= r.len() && c[..r.len()] == r[..]
    } else {
        candidate.starts_with(root)
    }
}

/// Resolve a model-supplied path against the working directory, refusing escapes.
pub fn resolve(root: &Path, raw: &str) -> Result<PathBuf, String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return Err("missing 'path' argument".to_string());
    }
    let p = Path::new(raw);
    let joined = if p.is_absolute() {
        p.to_path_buf()
    } else {
        root.join(p)
    };
    let norm = normalize(&joined);
    let root_n = normalize(root);
    if !is_inside(&root_n, &norm) {
        return Err(format!("path '{raw}' is outside the working directory"));
    }
    Ok(norm)
}

fn rel(root: &Path, path: &Path) -> String {
    let root_n = normalize(root);
    path.strip_prefix(&root_n)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn touches_git_dir(root: &Path, path: &Path) -> bool {
    rel(root, path)
        .split('/')
        .any(|part| part.eq_ignore_ascii_case(".git"))
}

fn arg_str<'a>(call: &'a Value, key: &str) -> Option<&'a str> {
    call.get(key).and_then(Value::as_str)
}

fn arg_u64(call: &Value, key: &str) -> Option<u64> {
    call.get(key).and_then(Value::as_u64)
}

/// One-line, human-readable description of a tool call (CLI + live events).
pub fn describe_call(call: &Value) -> String {
    let name = arg_str(call, "tool").unwrap_or("?");
    let detail = match name {
        "list_dir" => arg_str(call, "path").unwrap_or(".").to_string(),
        "read_file" | "write_file" | "edit_file" => arg_str(call, "path").unwrap_or("?").to_string(),
        "search" | "grep" => {
            let pat = arg_str(call, "pattern").unwrap_or("?");
            let scope = arg_str(call, "path").unwrap_or(".");
            format!("\"{}\" in {scope}", clip(pat, 40))
        }
        "run_command" | "shell" => clip(arg_str(call, "command").unwrap_or("?"), 120),
        _ => String::new(),
    };
    if detail.is_empty() {
        name.to_string()
    } else {
        format!("{name} {detail}")
    }
}

pub async fn execute_tool(
    call: &Value,
    root: &Path,
    policy: ApprovalPolicy,
    approver: Option<&Approver>,
) -> ToolOutcome {
    let name = arg_str(call, "tool").unwrap_or("");
    match name {
        "list_dir" => tool_list_dir(root, call),
        "read_file" => tool_read_file(root, call),
        "search" | "grep" => tool_search(root, call),
        "write_file" => {
            if policy == ApprovalPolicy::ReadOnly {
                return ToolOutcome::failure("read-only mode: file modifications are disabled");
            }
            tool_write_file(root, call)
        }
        "edit_file" => {
            if policy == ApprovalPolicy::ReadOnly {
                return ToolOutcome::failure("read-only mode: file modifications are disabled");
            }
            tool_edit_file(root, call)
        }
        "run_command" | "shell" => {
            if policy == ApprovalPolicy::ReadOnly {
                return ToolOutcome::failure("read-only mode: running commands is disabled");
            }
            tool_run_command(root, call, policy, approver).await
        }
        "" => ToolOutcome::failure("tool call is missing the \"tool\" field"),
        other => ToolOutcome::failure(format!(
            "unknown tool '{other}'. Available: list_dir, read_file, search, write_file, edit_file, run_command, done"
        )),
    }
}

fn tool_list_dir(root: &Path, call: &Value) -> ToolOutcome {
    let raw = arg_str(call, "path").unwrap_or(".");
    let dir = match resolve(root, raw) {
        Ok(d) => d,
        Err(e) => return ToolOutcome::failure(e),
    };
    let rd = match std::fs::read_dir(&dir) {
        Ok(rd) => rd,
        Err(e) => return ToolOutcome::failure(format!("cannot list '{raw}': {e}")),
    };
    let mut entries: Vec<(bool, String)> = rd
        .filter_map(|e| e.ok())
        .filter(|e| e.file_name().to_string_lossy() != ".git")
        .map(|e| (e.path().is_dir(), e.file_name().to_string_lossy().to_string()))
        .collect();
    entries.sort_by(|a, b| {
        b.0.cmp(&a.0)
            .then(a.1.to_lowercase().cmp(&b.1.to_lowercase()))
    });
    let total = entries.len();
    let mut lines: Vec<String> = entries
        .into_iter()
        .take(200)
        .map(|(is_dir, n)| if is_dir { format!("{n}/") } else { n })
        .collect();
    if total > 200 {
        lines.push(format!("… and {} more", total - 200));
    }
    ToolOutcome::success(
        format!("listed {total} entr{}", if total == 1 { "y" } else { "ies" }),
        if lines.is_empty() {
            "(empty directory)".to_string()
        } else {
            lines.join("\n")
        },
    )
}

fn tool_read_file(root: &Path, call: &Value) -> ToolOutcome {
    let raw = arg_str(call, "path").unwrap_or("");
    let path = match resolve(root, raw) {
        Ok(p) => p,
        Err(e) => return ToolOutcome::failure(e),
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) => return ToolOutcome::failure(format!("cannot read '{raw}' as UTF-8 text: {e}")),
    };
    let lines: Vec<&str> = text.lines().collect();
    let total = lines.len();
    if total == 0 {
        return ToolOutcome::success(format!("read {raw} (empty)"), "(empty file)");
    }
    let start = arg_u64(call, "start_line").unwrap_or(1).max(1) as usize;
    let end = (arg_u64(call, "end_line").map(|v| v as usize))
        .unwrap_or(start + 399)
        .min(total);
    if start > total {
        return ToolOutcome::failure(format!("start_line {start} is past the end of the file ({total} lines)"));
    }
    let mut out = String::new();
    for i in start..=end.max(start) {
        if i > total {
            break;
        }
        out.push_str(&format!("{i:>5}\t{}\n", lines[i - 1]));
        if out.len() > 40_000 {
            out.push_str("…[truncated: narrow with start_line/end_line]\n");
            break;
        }
    }
    ToolOutcome::success(
        format!("read {raw} lines {start}-{} of {total}", end.max(start).min(total)),
        out,
    )
}

fn tool_write_file(root: &Path, call: &Value) -> ToolOutcome {
    let raw = arg_str(call, "path").unwrap_or("");
    let path = match resolve(root, raw) {
        Ok(p) => p,
        Err(e) => return ToolOutcome::failure(e),
    };
    if touches_git_dir(root, &path) {
        return ToolOutcome::failure("refusing to modify the .git directory");
    }
    let Some(content) = arg_str(call, "content") else {
        return ToolOutcome::failure("write_file requires a string 'content'");
    };
    if let Some(parent) = path.parent() {
        if let Err(e) = std::fs::create_dir_all(parent) {
            return ToolOutcome::failure(format!("cannot create directories for '{raw}': {e}"));
        }
    }
    let existed = path.exists();
    if let Err(e) = std::fs::write(&path, content) {
        return ToolOutcome::failure(format!("cannot write '{raw}': {e}"));
    }
    let n = content.lines().count();
    let mut out = ToolOutcome::success(
        format!("{} {raw} ({n} lines)", if existed { "overwrote" } else { "created" }),
        format!("ok: {} {raw}, {n} lines, {} bytes", if existed { "overwrote" } else { "created" }, content.len()),
    );
    out.touched = Some(rel(root, &path));
    out
}

fn tool_edit_file(root: &Path, call: &Value) -> ToolOutcome {
    let raw = arg_str(call, "path").unwrap_or("");
    let path = match resolve(root, raw) {
        Ok(p) => p,
        Err(e) => return ToolOutcome::failure(e),
    };
    if touches_git_dir(root, &path) {
        return ToolOutcome::failure("refusing to modify the .git directory");
    }
    let (Some(old), Some(new)) = (arg_str(call, "old"), arg_str(call, "new")) else {
        return ToolOutcome::failure("edit_file requires string 'old' and 'new'");
    };
    if old.is_empty() {
        return ToolOutcome::failure("'old' must not be empty (use write_file to create/overwrite a file)");
    }
    let content = match std::fs::read_to_string(&path) {
        Ok(c) => c,
        Err(e) => return ToolOutcome::failure(format!("cannot read '{raw}': {e}")),
    };

    // Windows files often use CRLF while the model writes LF.
    let crlf = content.contains("\r\n");
    let (old_s, new_s) = if crlf {
        (
            old.replace("\r\n", "\n").replace('\n', "\r\n"),
            new.replace("\r\n", "\n").replace('\n', "\r\n"),
        )
    } else {
        (old.to_string(), new.to_string())
    };

    let count = content.matches(old_s.as_str()).count();
    if count == 0 {
        return ToolOutcome::failure(format!(
            "'old' text not found in '{raw}'. Use read_file to copy the exact text (whitespace matters)."
        ));
    }
    let replace_all = call.get("replace_all").and_then(Value::as_bool).unwrap_or(false);
    if count > 1 && !replace_all {
        return ToolOutcome::failure(format!(
            "'old' matches {count} places in '{raw}'. Add more surrounding context to make it unique, or set \"replace_all\": true."
        ));
    }
    let updated = if replace_all {
        content.replace(old_s.as_str(), new_s.as_str())
    } else {
        content.replacen(old_s.as_str(), new_s.as_str(), 1)
    };
    if let Err(e) = std::fs::write(&path, &updated) {
        return ToolOutcome::failure(format!("cannot write '{raw}': {e}"));
    }
    let removed = old.lines().count();
    let added = new.lines().count();
    let mut out = ToolOutcome::success(
        format!("edited {raw} ({count} replacement{}, -{removed} +{added} lines)", if count == 1 { "" } else { "s" }),
        format!("ok: edited {raw}: {count} replacement(s), -{removed} +{added} lines"),
    );
    out.touched = Some(rel(root, &path));
    out
}

fn tool_search(root: &Path, call: &Value) -> ToolOutcome {
    let Some(pattern) = arg_str(call, "pattern").filter(|p| !p.is_empty()) else {
        return ToolOutcome::failure("search requires a non-empty 'pattern'");
    };
    let scope = arg_str(call, "path").unwrap_or(".");
    let start = match resolve(root, scope) {
        Ok(p) => p,
        Err(e) => return ToolOutcome::failure(e),
    };
    let needle = pattern.to_lowercase();
    let mut results: Vec<String> = Vec::new();
    let mut stack = vec![start];
    let mut files_scanned = 0usize;

    'walk: while let Some(dir) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&dir) else {
            // `start` may be a single file.
            if dir.is_file() {
                scan_file(root, &dir, &needle, &mut results);
            }
            continue;
        };
        let mut subdirs = Vec::new();
        for entry in rd.filter_map(|e| e.ok()) {
            let path = entry.path();
            let fname = entry.file_name().to_string_lossy().to_string();
            if path.is_dir() {
                if !SKIP_DIRS.contains(&fname.as_str()) {
                    subdirs.push(path);
                }
            } else {
                files_scanned += 1;
                scan_file(root, &path, &needle, &mut results);
                if results.len() >= 80 {
                    break 'walk;
                }
            }
        }
        subdirs.sort();
        stack.extend(subdirs.into_iter().rev());
    }

    let truncated = results.len() >= 80;
    let n = results.len();
    let mut out = if results.is_empty() {
        format!("no matches for \"{pattern}\" ({files_scanned} files scanned)")
    } else {
        results.join("\n")
    };
    if truncated {
        out.push_str("\n…[more matches omitted: refine the pattern or path]");
    }
    ToolOutcome::success(format!("{n} match(es) for \"{}\"", clip(pattern, 30)), out)
}

fn scan_file(root: &Path, path: &Path, needle: &str, results: &mut Vec<String>) {
    let Ok(meta) = std::fs::metadata(path) else {
        return;
    };
    if meta.len() > 1_000_000 {
        return;
    }
    let Ok(bytes) = std::fs::read(path) else {
        return;
    };
    if bytes.iter().take(1024).any(|b| *b == 0) {
        return;
    }
    let text = String::from_utf8_lossy(&bytes);
    let rp = rel(root, path);
    for (i, line) in text.lines().enumerate() {
        if line.to_lowercase().contains(needle) {
            results.push(format!("{rp}:{}: {}", i + 1, clip(line.trim(), 200)));
            if results.len() >= 80 {
                return;
            }
        }
    }
}

async fn tool_run_command(
    root: &Path,
    call: &Value,
    policy: ApprovalPolicy,
    approver: Option<&Approver>,
) -> ToolOutcome {
    let Some(command) = arg_str(call, "command").map(str::trim).filter(|c| !c.is_empty()) else {
        return ToolOutcome::failure("run_command requires a non-empty 'command'");
    };
    let lowered = command.to_lowercase();
    if let Some(bad) = BLOCKED_COMMANDS.iter().find(|b| lowered.contains(*b)) {
        return ToolOutcome::failure(format!(
            "command blocked by Orbiter safety policy (matches '{bad}'). Choose a safer approach."
        ));
    }

    if policy == ApprovalPolicy::AskCommands {
        let allowed = match approver {
            Some(ask) => ask(&format!("run_command: {}", clip(command, 160))),
            None => false,
        };
        if !allowed {
            return ToolOutcome::failure("the user denied this command; try a different approach or ask via `done`");
        }
    }

    let timeout_secs = arg_u64(call, "timeout_secs").unwrap_or(120).clamp(5, 900);
    let mut cmd = if cfg!(windows) {
        let mut c = Command::new("powershell");
        c.args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("$ProgressPreference='SilentlyContinue'; {command}"),
        ]);
        c
    } else {
        let mut c = Command::new("sh");
        c.args(["-c", command]);
        c
    };
    cmd.current_dir(root)
        .stdin(Stdio::null())
        .kill_on_drop(true);

    let started = std::time::Instant::now();
    match tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output()).await {
        Ok(Ok(out)) => {
            let code = out.status.code().unwrap_or(-1);
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let mut body = format!("exit code: {code}\n");
            if !stdout.is_empty() {
                body.push_str(&format!("--- stdout ---\n{}\n", tail_head(&stdout, 6000)));
            }
            if !stderr.is_empty() {
                body.push_str(&format!("--- stderr ---\n{}\n", tail_head(&stderr, 4000)));
            }
            let mut res = ToolOutcome {
                ok: out.status.success(),
                summary: format!(
                    "exit {code} in {:.1}s",
                    started.elapsed().as_secs_f64()
                ),
                output: body,
                touched: None,
                ran_command: true,
            };
            if !res.ok {
                res.summary = format!("FAILED {}", res.summary);
            }
            res
        }
        Ok(Err(e)) => ToolOutcome::failure(format!("failed to start command: {e}")),
        Err(_) => ToolOutcome::failure(format!(
            "command timed out after {timeout_secs}s and was killed (use a longer timeout_secs or a faster command)"
        )),
    }
}

/// Keep the beginning and the end of long output (errors are usually at the end).
fn tail_head(s: &str, max_chars: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max_chars {
        return s.to_string();
    }
    let head_n = max_chars / 3;
    let tail_n = max_chars - head_n;
    let head: String = chars[..head_n].iter().collect();
    let tail: String = chars[chars.len() - tail_n..].iter().collect();
    format!("{head}\n…[{} chars omitted]…\n{tail}", chars.len() - max_chars)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn temp_root(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("orbiter-agent-test-{tag}-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn resolve_blocks_escape_and_allows_inside() {
        let root = temp_root("resolve");
        assert!(resolve(&root, "src/main.rs").is_ok());
        assert!(resolve(&root, "./a/../b.txt").is_ok());
        assert!(resolve(&root, "../outside.txt").is_err());
        assert!(resolve(&root, "a/../../outside.txt").is_err());
        assert!(resolve(&root, "").is_err());
    }

    #[tokio::test]
    async fn write_edit_read_roundtrip_with_crlf() {
        let root = temp_root("edit");
        let w = execute_tool(
            &json!({"tool":"write_file","path":"notes/a.txt","content":"one\r\ntwo\r\nthree\r\n"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(w.ok, "{}", w.output);
        assert_eq!(w.touched.as_deref(), Some("notes/a.txt"));

        // Model sends LF; file is CRLF — edit must still match.
        let e = execute_tool(
            &json!({"tool":"edit_file","path":"notes/a.txt","old":"two\nthree","new":"2\n3"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(e.ok, "{}", e.output);

        let r = execute_tool(
            &json!({"tool":"read_file","path":"notes/a.txt"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(r.ok);
        assert!(r.output.contains("one") && r.output.contains("2") && r.output.contains("3"));

        // Ambiguous match is rejected, unique context is accepted.
        let _ = std::fs::write(root.join("dup.txt"), "x\nx\n");
        let amb = execute_tool(
            &json!({"tool":"edit_file","path":"dup.txt","old":"x","new":"y"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(!amb.ok && amb.output.contains("matches 2"));
    }

    #[tokio::test]
    async fn read_only_policy_blocks_mutations_and_commands() {
        let root = temp_root("ro");
        for call in [
            json!({"tool":"write_file","path":"a.txt","content":"x"}),
            json!({"tool":"edit_file","path":"a.txt","old":"x","new":"y"}),
            json!({"tool":"run_command","command":"echo hi"}),
        ] {
            let r = execute_tool(&call, &root, ApprovalPolicy::ReadOnly, None).await;
            assert!(!r.ok, "should be blocked: {call}");
        }
        assert!(!root.join("a.txt").exists());
    }

    #[tokio::test]
    async fn dangerous_commands_are_blocked_and_ask_denies_without_approver() {
        let root = temp_root("cmd");
        let blocked = execute_tool(
            &json!({"tool":"run_command","command":"git push origin main"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(!blocked.ok && blocked.output.contains("blocked"));

        let denied = execute_tool(
            &json!({"tool":"run_command","command":"echo hi"}),
            &root,
            ApprovalPolicy::AskCommands,
            None,
        )
        .await;
        assert!(!denied.ok);

        let allow: &Approver = &|_| true;
        let ok = execute_tool(
            &json!({"tool":"run_command","command":"echo orbiter-ok"}),
            &root,
            ApprovalPolicy::AskCommands,
            Some(allow),
        )
        .await;
        assert!(ok.ok, "{}", ok.output);
        assert!(ok.ran_command && ok.output.contains("orbiter-ok"));
    }

    #[tokio::test]
    async fn search_finds_text_and_skips_ignored_dirs() {
        let root = temp_root("search");
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::create_dir_all(root.join("node_modules/pkg")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "fn Needle() {}\n").unwrap();
        std::fs::write(root.join("node_modules/pkg/x.js"), "needle\n").unwrap();
        let r = execute_tool(
            &json!({"tool":"search","pattern":"needle"}),
            &root,
            ApprovalPolicy::Auto,
            None,
        )
        .await;
        assert!(r.ok);
        assert!(r.output.contains("src/lib.rs:1"));
        assert!(!r.output.contains("node_modules"));
    }
}
