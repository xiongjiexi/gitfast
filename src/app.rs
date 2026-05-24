use anyhow::{Context, Result};
use git2::Repository;
use std::path::PathBuf;

/// 输入模式枚举
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    /// 普通模式 - 浏览和操作
    Normal,
    /// 编辑模式 - 输入命令或文本
    Editing,
    /// 确认模式 - 确认操作
    Confirm,
}

/// 应用状态
pub struct AppState {
    /// 配置
    pub config: crate::config::AppConfig,
    /// 当前仓库索引
    pub current_repo_index: usize,
    /// 当前仓库路径
    pub current_repo_path: Option<PathBuf>,
    /// Git 仓库对象
    pub repo: Option<Repository>,
    /// 当前输入模式
    pub input_mode: InputMode,
    /// 当前分支名
    pub current_branch: Option<String>,
    /// 工作区状态
    pub workdir_status: Vec<git2::Status>,
    /// 是否显示帮助
    pub show_help: bool,
    /// 是否显示分支面板
    pub show_branch_panel: bool,
    /// 是否显示 Pull/Push 面板
    pub show_pull_push_panel: bool,
    /// 是否显示 Log 面板
    pub show_log_panel: bool,
    /// 是否显示多仓库面板
    pub show_repos_panel: bool,
    /// 输入框内容
    pub input_buffer: String,
    /// 确认对话框内容
    pub confirm_message: Option<String>,
    /// 消息日志
    pub messages: Vec<String>,
}

/// 手动实现 Debug，跳过 repo 字段（git2::Repository 不支持 Debug）
impl std::fmt::Debug for AppState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppState")
            .field("config", &self.config)
            .field("current_repo_index", &self.current_repo_index)
            .field("current_repo_path", &self.current_repo_path)
            .field("repo", &"<Repository>")
            .field("input_mode", &self.input_mode)
            .field("current_branch", &self.current_branch)
            .field("workdir_status", &self.workdir_status)
            .field("show_help", &self.show_help)
            .field("show_branch_panel", &self.show_branch_panel)
            .field("show_pull_push_panel", &self.show_pull_push_panel)
            .field("show_log_panel", &self.show_log_panel)
            .field("show_repos_panel", &self.show_repos_panel)
            .field("input_buffer", &self.input_buffer)
            .field("confirm_message", &self.confirm_message)
            .field("messages", &self.messages)
            .finish()
    }
}

impl AppState {
    /// 创建新的应用状态
    pub fn new() -> Result<Self> {
        // 加载配置
        let config = crate::config::AppConfig::load()
            .context("无法加载配置文件")?;

        let mut app = Self {
            config,
            current_repo_index: 0,
            current_repo_path: None,
            repo: None,
            input_mode: InputMode::Normal,
            current_branch: None,
            workdir_status: Vec::new(),
            show_help: false,
            show_branch_panel: false,
            show_pull_push_panel: false,
            show_log_panel: false,
            show_repos_panel: false,
            input_buffer: String::new(),
            confirm_message: None,
            messages: Vec::new(),
        };

        // 如果有仓库配置，尝试切换到第一个仓库
        if !app.config.repos.is_empty() {
            app.switch_repo(0)?;
        }

        Ok(app)
    }

    /// 切换到指定索引的仓库
    pub fn switch_repo(&mut self, index: usize) -> Result<()> {
        if index >= self.config.repos.len() {
            anyhow::bail!("仓库索引超出范围: {}", index);
        }

        self.current_repo_index = index;
        let repo_entry = &self.config.repos[index];
        let path = crate::config::AppConfig::expand_path(&repo_entry.path);
        
        self.current_repo_path = Some(path.clone());
        
        // 打开 Git 仓库
        match Repository::open(&path) {
            Ok(repo) => {
                self.repo = Some(repo);
                self.add_message(format!("已切换到仓库: {}", repo_entry.path));
            }
            Err(e) => {
                self.repo = None;
                self.add_message(format!("无法打开仓库 {}: {}", repo_entry.path, e));
            }
        }

        // 刷新状态
        self.refresh_status()?;

        Ok(())
    }

    /// 刷新 Git 状态
    pub fn refresh_status(&mut self) -> Result<()> {
        // 在单独的作用域中借用 repo，确保借用在使用后立即释放
        let (branch_name, status_list, error_msg) = {
            if let Some(ref repo) = self.repo {
                // 获取当前分支
                let branch = match repo.head() {
                    Ok(head) => head.shorthand().map(|s| s.to_string()),
                    Err(_) => None,
                };

                // 获取工作区状态
                let mut status_options = git2::StatusOptions::new();
                status_options.include_untracked(true);
                status_options.include_ignored(false);
                
                match repo.statuses(Some(&mut status_options)) {
                    Ok(statuses) => {
                        // 立即提取所有需要的数据，然后释放 borrow
                        let status_list: Vec<git2::Status> = statuses.iter()
                            .map(|entry| entry.status())
                            .collect();
                        (branch, status_list, None)
                    }
                    Err(e) => {
                        (branch, Vec::new(), Some(format!("无法获取仓库状态: {}", e)))
                    }
                }
            } else {
                (None, Vec::new(), None)
            }
        };

        // 现在 borrow 已经释放，可以安全地修改 self
        self.current_branch = branch_name;
        self.workdir_status = status_list;
        
        // 如果有错误消息，现在可以添加
        if let Some(msg) = error_msg {
            self.add_message(msg);
        }

        Ok(())
    }

    /// 添加消息到日志
    pub fn add_message(&mut self, msg: String) {
        self.messages.push(msg);
        // 只保留最近 100 条消息
        if self.messages.len() > 100 {
            self.messages.remove(0);
        }
    }

    /// 获取当前仓库的友好名称
    pub fn current_repo_name(&self) -> String {
        if let Some(repo_entry) = self.config.repos.get(self.current_repo_index) {
            repo_entry
                .name
                .clone()
                .unwrap_or_else(|| crate::config::AppConfig::path_to_name(&repo_entry.path))
        } else {
            "无仓库".to_string()
        }
    }

    /// 切换到下一个仓库
    pub fn next_repo(&mut self) -> Result<()> {
        if self.config.repos.is_empty() {
            return Ok(());
        }
        let next_index = (self.current_repo_index + 1) % self.config.repos.len();
        self.switch_repo(next_index)
    }

    /// 切换到上一个仓库
    pub fn prev_repo(&mut self) -> Result<()> {
        if self.config.repos.is_empty() {
            return Ok(());
        }
        let prev_index = if self.current_repo_index == 0 {
            self.config.repos.len() - 1
        } else {
            self.current_repo_index - 1
        };
        self.switch_repo(prev_index)
    }
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            config: crate::config::AppConfig::default(),
            current_repo_index: 0,
            current_repo_path: None,
            repo: None,
            input_mode: InputMode::Normal,
            current_branch: None,
            workdir_status: Vec::new(),
            show_help: false,
            show_branch_panel: false,
            show_pull_push_panel: false,
            show_log_panel: false,
            show_repos_panel: false,
            input_buffer: String::new(),
            confirm_message: None,
            messages: Vec::new(),
        }
    }
}
