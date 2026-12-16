use crate::config::sanitize_slug;
use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};
use tokio::process::Command;

#[derive(Debug, Clone, Serialize)]
pub struct WorktreeInfo {
    pub path: String,
    pub branch: String,
    pub head: String,
    pub is_orbiter: bool,
    pub diff_stat: String,
}

pub async fn is_git_repo(repo_root: &Path) -> bool {
    Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(repo_root)
        .output()
        .await
        .map(|o| o.status.success())
        .unwrap_or(false)
}

pub async fn create_worktree(
    repo_root: &Path,
    worktree_base: &str,
    run_id: &str,
    title: &str,
) -> Result<(PathBuf, String)> {
    if !is_git_repo(repo_root).await {
        return Err(anyhow!(
            "{} is not a git repository (required for isolated worktrees)",
            repo_root.display()
        ));
    }
    let slug = sanitize_slug(title);
    let short_id = &run_id[..run_id.len().min(8)];
    let branch = format!("orbiter/{short_id}-{slug}");
    let wt_dir = repo_root
        .join(worktree_base)
        .join(format!("{short_id}-{slug}"));
    if let Some(parent) = wt_dir.parent() {
        std::fs::create_dir_all(parent)?;
    }

    let out = Command::new("git")
        .args(["worktree", "add", "-b", &branch])
        .arg(&wt_dir)
        .current_dir(repo_root)
        .output()
        .await
        .context("failed to execute `git worktree add`")?;

    if !out.status.success() {
        return Err(anyhow!(
            "git worktree add failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }

    Ok((wt_dir, branch))
}

pub async fn list_worktrees(repo_root: &Path) -> Result<Vec<WorktreeInfo>> {
    if !is_git_repo(repo_root).await {
        return Ok(vec![]);
    }
    let out = Command::new("git")
        .args(["worktree", "list", "--porcelain"])
        .current_dir(repo_root)
        .output()
        .await
        .context("failed to run `git worktree list`")?;

    if !out.status.success() {
        return Ok(vec![]);
    }

    let raw = String::from_utf8_lossy(&out.stdout);
    let mut items = Vec::new();
    let mut cur_path = String::new();
    let mut cur_head = String::new();
    let mut cur_branch = String::new();

    for line in raw.lines().chain(std::iter::once("")) {
        if line.is_empty() {
            if !cur_path.is_empty() {
                let is_orbiter = cur_branch.starts_with("orbiter/")
                    || cur_path.contains(".orbiter-worktrees");
                let diff_stat = if is_orbiter {
                    worktree_diff_stat(Path::new(&cur_path)).await.unwrap_or_default()
                } else {
                    String::new()
                };
                items.push(WorktreeInfo {
                    path: cur_path.clone(),
                    branch: cur_branch.clone(),
                    head: cur_head.clone(),
                    is_orbiter,
                    diff_stat,
                });
                cur_path.clear();
                cur_head.clear();
                cur_branch.clear();
            }
            continue;
        }
        if let Some(p) = line.strip_prefix("worktree ") {
            cur_path = p.to_string();
        } else if let Some(h) = line.strip_prefix("HEAD ") {
            cur_head = h.chars().take(8).collect();
        } else if let Some(b) = line.strip_prefix("branch refs/heads/") {
            cur_branch = b.to_string();
        }
    }

    Ok(items)
}

pub async fn worktree_diff_stat(wt_path: &Path) -> Result<String> {
    let out = Command::new("git")
        .args(["status", "--short"])
        .current_dir(wt_path)
        .output()
        .await?;
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub async fn worktree_diff(wt_path: &Path) -> Result<String> {
    let out = Command::new("git")
        .args(["diff"])
        .current_dir(wt_path)
        .output()
        .await?;
    let unstaged = String::from_utf8_lossy(&out.stdout).to_string();
    if !unstaged.trim().is_empty() {
        return Ok(unstaged);
    }
    let staged = Command::new("git")
        .args(["diff", "--cached"])
        .current_dir(wt_path)
        .output()
        .await?;
    Ok(String::from_utf8_lossy(&staged.stdout).to_string())
}

pub async fn merge_branch(repo_root: &Path, branch: &str) -> Result<String> {
    let out = Command::new("git")
        .args(["merge", "--no-ff", branch, "-m", &format!("Merge {branch} via Orbiter Harness")])
        .current_dir(repo_root)
        .output()
        .await
        .context("failed to run git merge")?;
    if !out.status.success() {
        return Err(anyhow!(
            "git merge failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub async fn remove_worktree(repo_root: &Path, wt_path: &Path, branch: Option<&str>) -> Result<()> {
    let _ = Command::new("git")
        .args(["worktree", "remove", "--force"])
        .arg(wt_path)
        .current_dir(repo_root)
        .output()
        .await;
    if let Some(b) = branch {
        let _ = Command::new("git")
            .args(["branch", "-D", b])
            .current_dir(repo_root)
            .output()
            .await;
    }
    let _ = Command::new("git")
        .args(["worktree", "prune"])
        .current_dir(repo_root)
        .output()
        .await;
    Ok(())
}
