use anyhow::{Context, Result};
use git2::{IndexAddOption, Repository};
use std::path::Path;

/// Git 命令执行器
pub struct GitExecutor<'a> {
    repo: &'a Repository,
}

impl<'a> GitExecutor<'a> {
    /// 创建新的 Git 执行器
    pub fn new(repo: &'a Repository) -> Self {
        Self { repo }
    }

    /// 暂存文件 (git add)
    pub fn stage_file(&self, file_path: &str) -> Result<()> {
        let mut index = self.repo.index()
            .context("无法获取 Git 索引")?;

        // 添加指定文件到暂存区
        index.add_path(std::path::Path::new(file_path))
            .with_context(|| format!("无法添加文件到暂存区: {}", file_path))?;

        index.write()
            .context("无法写入 Git 索引")?;

        Ok(())
    }

    /// 暂存所有文件 (git add .)
    pub fn stage_all(&self) -> Result<()> {
        let mut index = self.repo.index()
            .context("无法获取 Git 索引")?;

        // 添加所有文件到暂存区
        index.add_all(["*"].iter(), IndexAddOption::DEFAULT, None)
            .context("无法添加所有文件到暂存区")?;

        index.write()
            .context("无法写入 Git 索引")?;

        Ok(())
    }

    /// 取消暂存文件 (git reset HEAD)
    pub fn unstage_file(&self, file_path: &str) -> Result<()> {
        let mut index = self.repo.index()
            .context("无法获取 Git 索引")?;

        // 从暂存区移除文件（但保留工作区的修改）
        index.remove_path(std::path::Path::new(file_path))
            .with_context(|| format!("无法从暂存区移除文件: {}", file_path))?;

        index.write()
            .context("无法写入 Git 索引")?;

        Ok(())
    }

    /// 提交更改 (git commit -m "message")
    pub fn commit(&self, message: &str) -> Result<()> {
        // 获取暂存区
        let mut index = self.repo.index()
            .context("无法获取 Git 索引")?;

        // 创建树对象
        let tree_id = index.write_tree()
            .context("无法写入树对象")?;
        let tree = self.repo.find_tree(tree_id)
            .context("无法找到树对象")?;

        // 获取 HEAD 作为父提交
        let parent_commit = if let Ok(head) = self.repo.head() {
            Some(head.target().unwrap())
        } else {
            None
        };

        // 获取签名
        let signature = self.repo.signature()
            .context("无法获取 Git 签名")?;

        // 创建提交
        let parent_commit_obj;
        let parent_commits: Vec<&git2::Commit> = if let Some(parent_oid) = parent_commit {
            parent_commit_obj = self.repo.find_commit(parent_oid)
                .context("无法找到父提交")?;
            vec![&parent_commit_obj]
        } else {
            vec![]
        };

        self.repo.commit(
            Some("HEAD"),
            &signature,
            &signature,
            message,
            &tree,
            &parent_commits,
        ).context("无法创建提交")?;

        Ok(())
    }

    /// 拉取远程更新 (git pull)
    pub fn pull(&self, remote_name: &str) -> Result<()> {
        // 获取远程
        let mut remote = self.repo.find_remote(remote_name)
            .with_context(|| format!("无法找到远程: {}", remote_name))?;

        // 拉取更新
        remote.fetch(&[remote_name], None, None)
            .with_context(|| format!("无法从远程 {} 拉取更新", remote_name))?;

        // 合并 FETCH_HEAD 到当前分支
        let fetch_head = self.repo.find_reference("FETCH_HEAD")
            .context("无法找到 FETCH_HEAD")?;

        if let Some(oid) = fetch_head.target() {
            // 验证 oid 是一个有效的 commit
            let _ = self.repo.find_commit(oid)
                .context("无法找到 FETCH_HEAD 指向的提交")?;

            // 创建 AnnotatedCommit
            let annotated_commit = self.repo.find_annotated_commit(oid)
                .context("无法创建 AnnotatedCommit")?;

            // 合并
            self.repo.merge(&[&annotated_commit], None, None)
                .context("无法合并 FETCH_HEAD")?;
        }

        Ok(())
    }

    /// 推送到远程 (git push)
    pub fn push(&self, remote_name: &str, branch_name: &str) -> Result<()> {
        // 获取远程
        let mut remote = self.repo.find_remote(remote_name)
            .with_context(|| format!("无法找到远程: {}", remote_name))?;

        // 构造推送引用规格
        let refspec = format!("refs/heads/{}:refs/heads/{}", branch_name, branch_name);

        // 推送
        remote.push(&[&refspec], None)
            .with_context(|| format!("无法推送到远程 {}", remote_name))?;

        Ok(())
    }

    /// 获取远程更新 (git fetch)
    pub fn fetch(&self, remote_name: &str) -> Result<()> {
        // 获取远程
        let mut remote = self.repo.find_remote(remote_name)
            .with_context(|| format!("无法找到远程: {}", remote_name))?;

        // 获取更新
        remote.fetch(&[remote_name], None, None)
            .with_context(|| format!("无法从远程 {} 获取更新", remote_name))?;

        Ok(())
    }

    /// 丢弃工作区修改 (git checkout -- <file>)
    pub fn discard_changes(&self, file_path: &str) -> Result<()> {
        // 获取 HEAD 树对象
        let head = self.repo.head()
            .context("无法获取 HEAD")?;
        
        let head_commit = self.repo.find_commit(head.target().unwrap())
            .context("无法找到 HEAD 提交")?;
        
        let tree = head_commit.tree()
            .context("无法获取 HEAD 树对象")?;

        // 获取文件在 HEAD 中的 blob
        if let Ok(tree_entry) = tree.get_path(std::path::Path::new(file_path)) {
            let blob = self.repo.find_blob(tree_entry.id())
                .context("无法找到文件的 blob 对象")?;
            
            // 写入文件到工作区
            std::fs::write(file_path, blob.content())
                .with_context(|| format!("无法写入文件: {}", file_path))?;
        } else {
            // 文件在 HEAD 中不存在，说明是新建的文件，直接删除
            if std::path::Path::new(file_path).exists() {
                std::fs::remove_file(file_path)
                    .with_context(|| format!("无法删除文件: {}", file_path))?;
            }
        }

        Ok(())
    }
}

/// 辅助函数：打开仓库并执行 Git 操作
pub fn with_repo<F, T>(repo_path: &Path, f: F) -> Result<T>
where
    F: FnOnce(&Repository) -> Result<T>,
{
    let repo = Repository::open(repo_path)
        .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;
    
    f(&repo)
}
