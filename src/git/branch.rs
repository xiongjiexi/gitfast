use anyhow::{Context, Result};
use git2::{BranchType, Repository};
use std::path::Path;

/// 分支信息
#[derive(Debug, Clone)]
pub struct BranchInfo {
    /// 分支名称
    pub name: String,
    /// 是否是当前分支
    pub is_current: bool,
    /// 是否是远程分支
    pub is_remote: bool,
    /// 最新提交信息
    pub latest_commit: Option<String>,
    ///  ahead/behind 数量（相对于远程分支）
    pub ahead_behind: Option<(usize, usize)>,
}

/// 获取所有本地分支
pub fn list_local_branches(repo: &Repository) -> Result<Vec<BranchInfo>> {
    let mut branches = Vec::new();
    
    // 获取当前 HEAD 指向的分支
    let head_branch = match repo.head() {
        Ok(head) => head.shorthand().map(|s| s.to_string()),
        Err(_) => None,
    };

    // 遍历所有本地分支
    let branch_iter = repo.branches(Some(BranchType::Local))
        .context("无法获取分支列表")?;

    for branch_result in branch_iter {
        let (branch, _) = branch_result?;
        
        let name = match branch.name()? {
            Some(name) => name.to_string(),
            None => continue,
        };

        let is_current = head_branch.as_deref() == Some(&name);

        // 获取最新提交
        let latest_commit = if let Some(reference) = branch.get().target() {
            if let Ok(commit) = repo.find_commit(reference) {
                Some(format!("{}: {}", 
                    &commit.id().to_string()[..7],
                    commit.summary().unwrap_or("无提交信息")
                ))
            } else {
                None
            }
        } else {
            None
        };

        branches.push(BranchInfo {
            name,
            is_current,
            is_remote: false,
            latest_commit,
            ahead_behind: None,
        });
    }

    Ok(branches)
}

/// 获取所有远程分支
pub fn list_remote_branches(repo: &Repository) -> Result<Vec<BranchInfo>> {
    let mut branches = Vec::new();

    // 遍历所有远程分支
    let branch_iter = repo.branches(Some(BranchType::Remote))
        .context("无法获取远程分支列表")?;

    for branch_result in branch_iter {
        let (branch, _) = branch_result?;
        
        let name = match branch.name()? {
            Some(name) => name.to_string(),
            None => continue,
        };

        // 获取最新提交
        let latest_commit = if let Some(reference) = branch.get().target() {
            if let Ok(commit) = repo.find_commit(reference) {
                Some(format!("{}: {}", 
                    &commit.id().to_string()[..7],
                    commit.summary().unwrap_or("无提交信息")
                ))
            } else {
                None
            }
        } else {
            None
        };

        branches.push(BranchInfo {
            name,
            is_current: false,
            is_remote: true,
            latest_commit,
            ahead_behind: None,
        });
    }

    Ok(branches)
}

/// 创建新分支
pub fn create_branch(repo: &Repository, name: &str, checkout: bool) -> Result<()> {
    // 获取当前 HEAD 指向的提交
    let head = repo.head()
        .context("无法获取 HEAD")?;
    
    let target = head.target()
        .context("HEAD 没有指向有效的提交")?;
    
    let commit = repo.find_commit(target)
        .context("无法找到 HEAD 指向的提交")?;

    // 创建新分支
    repo.branch(name, &commit, false)
        .with_context(|| format!("无法创建分支: {}", name))?;

    // 如果需要，切换到新分支
    if checkout {
        checkout_branch(repo, name)?;
    }

    Ok(())
}

/// 切换分支
pub fn checkout_branch(repo: &Repository, name: &str) -> Result<()> {
    // 查找分支
    let branch = repo.find_branch(name, BranchType::Local)
        .with_context(|| format!("无法找到分支: {}", name))?;
    
    let reference = branch.into_reference();
    let object = repo.find_object(reference.target().unwrap(), None)
        .context("无法找到分支指向的对象")?;

    // 切换 HEAD
    repo.checkout_tree(&object, None)
        .context("无法检出分支")?;
    
    repo.set_head(&format!("refs/heads/{}", name))
        .context("无法设置 HEAD")?;

    Ok(())
}

/// 删除分支
pub fn delete_branch(repo: &Repository, name: &str) -> Result<()> {
    // 不允许删除当前分支
    if let Ok(head) = repo.head() {
        if let Some(head_name) = head.shorthand() {
            if head_name == name {
                anyhow::bail!("无法删除当前正在使用的分支: {}", name);
            }
        }
    }

    // 查找并删除分支
    let mut branch = repo.find_branch(name, BranchType::Local)
        .with_context(|| format!("无法找到分支: {}", name))?;
    
    branch.delete()
        .with_context(|| format!("无法删除分支: {}", name))?;

    Ok(())
}

/// 合并分支到当前分支
pub fn merge_branch(repo: &Repository, branch_name: &str) -> Result<()> {
    // 查找要合并的分支
    let branch = repo.find_branch(branch_name, BranchType::Local)
        .with_context(|| format!("无法找到分支: {}", branch_name))?;
    
    let target_oid = branch.get().target()
        .context("分支没有指向有效的提交")?;
    
    // 创建 AnnotatedCommit
    let annotated_commit = repo.find_annotated_commit(target_oid)
        .context("无法创建 AnnotatedCommit")?;

    // 执行合并
    let mut merge_options = git2::MergeOptions::new();
    repo.merge(&[&annotated_commit], Some(&mut merge_options), None)
        .context("合并失败")?;

    Ok(())
}

/// 获取当前分支名称
pub fn current_branch_name(repo: &Repository) -> Option<String> {
    repo.head().ok()
        .and_then(|head| head.shorthand().map(|s| s.to_string()))
}

/// 计算分支与远程分支的 ahead/behind 数量
pub fn calculate_ahead_behind(repo: &Repository, local_branch: &str, remote_branch: &str) -> Result<(usize, usize)> {
    // 获取本地分支的最新提交
    let local = repo.find_branch(local_branch, BranchType::Local)
        .with_context(|| format!("无法找到本地分支: {}", local_branch))?;
    
    let local_oid = local.get().target()
        .context("本地分支没有指向有效的提交")?;

    // 获取远程分支的最新提交
    let remote = repo.find_branch(remote_branch, BranchType::Remote)
        .with_context(|| format!("无法找到远程分支: {}", remote_branch))?;
    
    let remote_oid = remote.get().target()
        .context("远程分支没有指向有效的提交")?;

    // 计算 ahead/behind
    let (ahead, behind) = repo.graph_ahead_behind(local_oid, remote_oid)
        .context("无法计算 ahead/behind")?;

    Ok((ahead, behind))
}
