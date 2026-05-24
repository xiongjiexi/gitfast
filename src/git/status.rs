use anyhow::{Context, Result};
use git2::Status;
use std::path::Path;

/// Git 状态信息
#[derive(Debug, Default, Clone)]
pub struct GitStatus {
    /// 已暂存的文件（staged）
    pub staged: Vec<FileStatus>,
    /// 未暂存的修改（unstaged）
    pub unstaged: Vec<FileStatus>,
    /// 未跟踪的文件（untracked）
    pub untracked: Vec<FileStatus>,
    /// 冲突文件
    pub conflicted: Vec<FileStatus>,
}

/// 文件状态信息
#[derive(Debug, Clone)]
pub struct FileStatus {
    /// 文件路径
    pub path: String,
    /// 状态标记
    pub status: Status,
}

impl GitStatus {
    /// 获取指定仓库的状态信息
    pub fn get_status(repo_path: &Path) -> Result<Self> {
        let repo = git2::Repository::open(repo_path)
            .with_context(|| format!("无法打开仓库: {}", repo_path.display()))?;

        let mut status = Self::default();

        // 配置状态选项
        let mut status_options = git2::StatusOptions::new();
        status_options.include_untracked(true);
        status_options.include_unmodified(false);
        status_options.recurse_untracked_dirs(true);

        // 获取状态
        let statuses = repo.statuses(Some(&mut status_options))
            .context("无法获取仓库状态")?;

        // 分类文件状态
        for entry in statuses.iter() {
            let path = entry.path().unwrap_or("").to_string();
            let status_flags = entry.status();
            
            let file_status = FileStatus {
                path: path.clone(),
                status: status_flags,
            };

            // 根据状态标志分类
            if status_flags.is_index_new() 
                || status_flags.is_index_modified() 
                || status_flags.is_index_deleted() 
                || status_flags.is_index_renamed() 
                || status_flags.is_index_typechange() {
                status.staged.push(file_status.clone());
            }

            if status_flags.is_wt_new() {
                status.untracked.push(file_status.clone());
            } else if status_flags.is_wt_modified() 
                || status_flags.is_wt_deleted() 
                || status_flags.is_wt_renamed() 
                || status_flags.is_wt_typechange() {
                status.unstaged.push(file_status.clone());
            }

            if status_flags.is_conflicted() {
                status.conflicted.push(file_status);
            }
        }

        Ok(status)
    }

    /// 获取所有文件的总数
    pub fn total_count(&self) -> usize {
        self.staged.len() + self.unstaged.len() + self.untracked.len() + self.conflicted.len()
    }

    /// 是否有未提交的更改
    pub fn has_changes(&self) -> bool {
        !self.staged.is_empty() || !self.unstaged.is_empty() || !self.untracked.is_empty()
    }
}

/// 格式化文件状态为可渲染的标记
pub fn format_status(status: &Status) -> String {
    let mut markers = Vec::new();

    // 暂存区状态
    if status.is_index_new() {
        markers.push("[A]".to_string());
    }
    if status.is_index_modified() {
        markers.push("[M]".to_string());
    }
    if status.is_index_deleted() {
        markers.push("[D]".to_string());
    }
    if status.is_index_renamed() {
        markers.push("[R]".to_string());
    }
    if status.is_index_typechange() {
        markers.push("[T]".to_string());
    }

    // 工作区状态
    if status.is_wt_new() {
        markers.push("[?]".to_string());
    }
    if status.is_wt_modified() {
        markers.push("[M]".to_string());
    }
    if status.is_wt_deleted() {
        markers.push("[D]".to_string());
    }
    if status.is_wt_renamed() {
        markers.push("[R]".to_string());
    }
    if status.is_wt_typechange() {
        markers.push("[T]".to_string());
    }

    // 冲突状态
    if status.is_conflicted() {
        markers.push("[C]".to_string());
    }

    if markers.is_empty() {
        "[-]".to_string()
    } else {
        markers.join(" ")
    }
}

/// 获取文件状态的简短描述
pub fn status_description(status: &Status) -> String {
    let mut desc = Vec::new();

    if status.is_index_new() {
        desc.push("已添加");
    }
    if status.is_index_modified() {
        desc.push("已修改(暂存)");
    }
    if status.is_index_deleted() {
        desc.push("已删除(暂存)");
    }
    if status.is_wt_new() {
        desc.push("未跟踪");
    }
    if status.is_wt_modified() {
        desc.push("已修改");
    }
    if status.is_wt_deleted() {
        desc.push("已删除");
    }
    if status.is_conflicted() {
        desc.push("冲突");
    }

    if desc.is_empty() {
        "无变化".to_string()
    } else {
        desc.join(", ")
    }
}
