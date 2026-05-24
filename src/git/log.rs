use anyhow::{Context, Result};
use git2::{Commit, Repository};
use std::path::Path;

/// 提交信息
#[derive(Debug, Clone)]
pub struct CommitInfo {
    /// 提交哈希（短格式）
    pub short_id: String,
    /// 提交哈希（完整）
    pub full_id: String,
    /// 作者名称
    pub author: String,
    /// 作者邮箱
    pub author_email: String,
    /// 提交时间（时间戳）
    pub time: i64,
    /// 提交时间（格式化字符串）
    pub time_formatted: String,
    /// 提交主题（第一行）
    pub summary: String,
    /// 提交正文
    pub message: String,
    /// 是否是合并提交
    pub is_merge: bool,
}

/// 获取提交历史
pub fn get_commit_history(repo_path: &Path, max_count: usize) -> Result<Vec<CommitInfo>> {
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;

    // 获取 HEAD
    let head = repo.head()
        .context("无法获取 HEAD")?;
    
    let head_oid = head.target()
        .context("HEAD 没有指向有效的提交")?;
    
    let head_commit = repo.find_commit(head_oid)
        .context("无法找到 HEAD 提交")?;

    // 遍历提交历史
    let mut revwalk = repo.revwalk()
        .context("无法创建 revwalk")?;
    
    revwalk.push(head_oid)?;
    revwalk.set_sorting(git2::Sort::TIME)?;

    let mut commits = Vec::new();
    
    for (count, oid_result) in revwalk.enumerate() {
        if count >= max_count {
            break;
        }

        let oid = oid_result?;
        let commit = repo.find_commit(oid)
            .with_context(|| format!("无法找到提交: {}", oid))?;

        let commit_info = commit_to_info(&commit);
        commits.push(commit_info);
    }

    Ok(commits)
}

/// 获取指定分支的提交历史
pub fn get_branch_commits(repo_path: &Path, branch_name: &str, max_count: usize) -> Result<Vec<CommitInfo>> {
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;

    // 查找分支
    let branch = repo.find_branch(branch_name, git2::BranchType::Local)
        .with_context(|| format!("无法找到分支: {}", branch_name))?;
    
    let branch_oid = branch.get().target()
        .context("分支没有指向有效的提交")?;

    // 遍历提交历史
    let mut revwalk = repo.revwalk()
        .context("无法创建 revwalk")?;
    
    revwalk.push(branch_oid)?;
    revwalk.set_sorting(git2::Sort::TIME)?;

    let mut commits = Vec::new();
    
    for (count, oid_result) in revwalk.enumerate() {
        if count >= max_count {
            break;
        }

        let oid = oid_result?;
        let commit = repo.find_commit(oid)
            .with_context(|| format!("无法找到提交: {}", oid))?;

        let commit_info = commit_to_info(&commit);
        commits.push(commit_info);
    }

    Ok(commits)
}

/// 获取文件的提交历史（git log -- <file>）
pub fn get_file_commits(repo_path: &Path, file_path: &str, max_count: usize) -> Result<Vec<CommitInfo>> {
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;

    // 获取 HEAD
    let head = repo.head()
        .context("无法获取 HEAD")?;
    
    let head_oid = head.target()
        .context("HEAD 没有指向有效的提交")?;

    // 遍历提交历史，过滤出修改了指定文件的提交
    let mut revwalk = repo.revwalk()
        .context("无法创建 revwalk")?;
    
    revwalk.push(head_oid)?;
    revwalk.set_sorting(git2::Sort::TIME)?;

    let mut commits = Vec::new();
    
    for (count, oid_result) in revwalk.enumerate() {
        if count >= max_count {
            break;
        }

        let oid = oid_result?;
        let commit = repo.find_commit(oid)
            .with_context(|| format!("无法找到提交: {}", oid))?;

        // 检查提交是否修改了指定文件
        if commit_modifies_file(&repo, &commit, file_path)? {
            let commit_info = commit_to_info(&commit);
            commits.push(commit_info);
        }
    }

    Ok(commits)
}

/// 将 Commit 对象转换为 CommitInfo
fn commit_to_info(commit: &Commit) -> CommitInfo {
    let short_id = commit.id().to_string()[..7].to_string();
    let full_id = commit.id().to_string();
    
    let author = commit.author();
    let author_name = author.name().unwrap_or("未知").to_string();
    let author_email = author.email().unwrap_or("").to_string();
    
    let time = commit.time().seconds();
    let time_formatted = format_time(time);
    
    let summary = commit.summary().unwrap_or("无提交信息").to_string();
    let message = commit.message().unwrap_or("").to_string();
    
    let is_merge = commit.parent_count() > 1;

    CommitInfo {
        short_id,
        full_id,
        author: author_name,
        author_email,
        time,
        time_formatted,
        summary,
        message,
        is_merge,
    }
}

/// 检查提交是否修改了指定文件
fn commit_modifies_file(repo: &Repository, commit: &Commit, file_path: &str) -> Result<bool> {
    // 如果是首次提交，直接检查树对象
    if commit.parent_count() == 0 {
        let tree = commit.tree()
            .context("无法获取提交树对象")?;
        
        return Ok(tree.get_path(std::path::Path::new(file_path)).is_ok());
    }

    // 获取父提交
    let parent = commit.parent(0)
        .context("无法获取父提交")?;
    
    let parent_tree = parent.tree()
        .context("无法获取父提交树对象")?;
    
    let current_tree = commit.tree()
        .context("无法获取提交树对象")?;

    // 比较两个树对象，找出差异
    let diff = repo.diff_tree_to_tree(Some(&parent_tree), Some(&current_tree), None)
        .context("无法比较提交差异")?;

    // 检查差异中是否包含指定文件
    for delta in diff.deltas() {
        if let Some(old_path) = delta.old_file().path() {
            if old_path == std::path::Path::new(file_path) {
                return Ok(true);
            }
        }
        if let Some(new_path) = delta.new_file().path() {
            if new_path == std::path::Path::new(file_path) {
                return Ok(true);
            }
        }
    }

    Ok(false)
}

/// 格式化时间戳为可读字符串
fn format_time(time: i64) -> String {
    use chrono::{DateTime, Local};

    // 使用 DateTime::from_timestamp 替代已弃用的 NaiveDateTime::from_timestamp_opt
    let datetime_utc = DateTime::from_timestamp(time, 0)
        .unwrap_or_default();

    // 转换为本地时区
    let datetime_local = datetime_utc.with_timezone(&Local);

    datetime_local.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// 获取提交详情（包括修改的文件列表）
pub fn get_commit_details(repo_path: &Path, commit_id: &str) -> Result<CommitDetails> {
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;

    let oid = git2::Oid::from_str(commit_id)
        .with_context(|| format!("无效的提交 ID: {}", commit_id))?;
    
    let commit = repo.find_commit(oid)
        .with_context(|| format!("无法找到提交: {}", commit_id))?;

    let mut details = CommitDetails {
        commit_info: commit_to_info(&commit),
        modified_files: Vec::new(),
    };

    // 如果是首次提交，列出所有文件
    if commit.parent_count() == 0 {
        let tree = commit.tree()
            .context("无法获取提交树对象")?;
        
        tree.walk(git2::TreeWalkMode::PreOrder, |_, entry| {
            if let Some(path) = entry.name() {
                details.modified_files.push(FileChange {
                    path: path.to_string(),
                    status: "added".to_string(),
                });
            }
            0
        })?;
    } else {
        // 获取父提交并比较差异
        let parent = commit.parent(0)
            .context("无法获取父提交")?;
        
        let parent_tree = parent.tree()
            .context("无法获取父提交树对象")?;
        
        let current_tree = commit.tree()
            .context("无法获取提交树对象")?;

        let diff = repo.diff_tree_to_tree(Some(&parent_tree), Some(&current_tree), None)
            .context("无法比较提交差异")?;

        for delta in diff.deltas() {
            let status = match delta.status() {
                git2::Delta::Added => "added",
                git2::Delta::Deleted => "deleted",
                git2::Delta::Modified => "modified",
                git2::Delta::Renamed => "renamed",
                git2::Delta::Copied => "copied",
                _ => "unknown",
            };

            if let Some(path) = delta.new_file().path() {
                details.modified_files.push(FileChange {
                    path: path.to_string_lossy().to_string(),
                    status: status.to_string(),
                });
            }
        }
    }

    Ok(details)
}

/// 提交详情（包括修改的文件列表）
#[derive(Debug, Clone)]
pub struct CommitDetails {
    /// 提交信息
    pub commit_info: CommitInfo,
    /// 修改的文件列表
    pub modified_files: Vec<FileChange>,
}

/// 文件变更信息
#[derive(Debug, Clone)]
pub struct FileChange {
    /// 文件路径
    pub path: String,
    /// 变更状态（added/deleted/modified/renamed/copied）
    pub status: String,
}
