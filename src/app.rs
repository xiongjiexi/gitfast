use crate::config::Config;
use crate::git::{BranchList, CommitList, RepoStatus};
use crate::utils::LogBuffer;
use anyhow::Result;
use ratatui::widgets::ListState;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppView {
    BranchPanel,
    PullPanel,
    PushPanel,
    LogPanel,
    StatusPanel,
    MultiRepo,
    ConfirmDialog,
    InputDialog,
}

impl Default for AppView {
    fn default() -> Self {
        AppView::BranchPanel
    }
}

pub struct App {
    pub current_view: AppView,
    pub current_repo_path: PathBuf,
    pub config: Config,
    pub repo_status: Option<RepoStatus>,
    pub branch_list: Option<BranchList>,
    pub commit_list: Option<CommitList>,
    pub log_buffer: LogBuffer,
    pub should_quit: bool,
    pub selected_branch_index: usize,
    pub selected_commit_index: usize,
    pub selected_repo_index: usize,
    pub confirm_dialog_message: Option<String>,
    pub confirm_callback: Option<Box<dyn Fn(&mut App) -> Result<()>>>,
    pub repo_statuses: Vec<RepoStatus>,
    pub show_remote_branches: bool,
    pub input_dialog_title: Option<String>,
    pub input_dialog_prompt: Option<String>,
    pub input_dialog_content: String,
    pub input_dialog_callback: Option<Box<dyn Fn(&mut App, &str) -> Result<()>>>,
    pub previous_view: AppView,

    pub status_filter_text: String,
    pub status_sort_by: StatusSort,
    pub status_show_hierarchy: bool,
    pub status_selected_index: usize,
    pub status_view_mode: StatusViewMode,

    pub pull_selected_local_index: usize,
    pub pull_selected_remote_index: usize,
    pub pull_selected_remote_branch_index: usize,
    pub pull_filter_text: String,
    pub pull_active_panel: PullActivePanel,
    pub pull_remote_list: Vec<String>,
    pub pull_remote_branches: Vec<String>,
    pub pull_is_loading: bool,

    pub log_list_state: ListState,
    pub commit_list_state: ListState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusSort {
    Name,
    Type,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusViewMode {
    All,
    Staged,
    Unstaged,
    Untracked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PullActivePanel {
    Local,
    RemoteRepo,
    RemoteBranch,
}

impl App {
    pub fn new() -> Result<Self> {
        let mut config = Config::load()?;
        let current_repo_path = if let Some(last) = config.get_last_repository() {
            if Config::is_valid_git_repo(last) {
                PathBuf::from(last)
            } else {
                std::env::current_dir()?
            }
        } else {
            std::env::current_dir()?
        };

        if Config::is_valid_git_repo(current_repo_path.to_str().unwrap()) {
            config.add_repository(current_repo_path.to_str().unwrap().to_string());
            config.set_last_repository(current_repo_path.to_str().unwrap().to_string());
            config.save()?;
        }

        let mut invalid_repos: Vec<(String, String)> = Vec::new();
        let repo_statuses: Vec<RepoStatus> = config
            .repositories
            .iter()
            .filter(|path| Config::is_valid_git_repo(path))
            .filter_map(|path| match RepoStatus::from_path(path) {
                Ok(status) => Some(status),
                Err(e) => {
                    invalid_repos.push((path.clone(), e.to_string()));
                    None
                }
            })
            .collect();

        if !invalid_repos.is_empty() {
            eprintln!("警告: 以下仓库无法加载:");
            for (path, error) in &invalid_repos {
                eprintln!("  - {}: {}", path, error);
            }
        }

        Ok(App {
            current_view: AppView::BranchPanel,
            current_repo_path,
            config,
            repo_status: None,
            branch_list: None,
            commit_list: None,
            log_buffer: LogBuffer::new(),
            should_quit: false,
            selected_branch_index: 0,
            selected_commit_index: 0,
            selected_repo_index: 0,
            confirm_dialog_message: None,
            confirm_callback: None,
            repo_statuses,
            show_remote_branches: false,
            input_dialog_title: None,
            input_dialog_prompt: None,
            input_dialog_content: String::new(),
            input_dialog_callback: None,
            previous_view: AppView::BranchPanel,
            status_filter_text: String::new(),
            status_sort_by: StatusSort::Name,
            status_show_hierarchy: true,
            status_selected_index: 0,
            status_view_mode: StatusViewMode::All,
            pull_selected_local_index: 0,
            pull_selected_remote_index: 0,
            pull_selected_remote_branch_index: 0,
            pull_filter_text: String::new(),
            pull_active_panel: PullActivePanel::Local,
            pull_remote_list: Vec::new(),
            pull_remote_branches: Vec::new(),
            pull_is_loading: false,
            log_list_state: ListState::default(),
            commit_list_state: ListState::default(),
        })
    }

    pub fn switch_repository(&mut self, path: &str) -> Result<()> {
        if Config::is_valid_git_repo(path) {
            self.current_repo_path = PathBuf::from(path);
            self.config.set_last_repository(path.to_string());
            self.config.save()?;
            self.refresh_current_repo()?;
        }
        Ok(())
    }

    pub fn refresh_current_repo(&mut self) -> Result<()> {
        let path_str = self.current_repo_path.to_str().unwrap();
        self.repo_status = Some(RepoStatus::from_path(path_str)?);
        self.branch_list = Some(BranchList::from_path(path_str)?);
        self.commit_list = Some(CommitList::from_path(path_str, 100)?);
        Ok(())
    }

    pub fn refresh_repo_statuses(&mut self) {
        self.repo_statuses = self
            .config
            .repositories
            .iter()
            .filter(|path| Config::is_valid_git_repo(path))
            .filter_map(|path| RepoStatus::from_path(path).ok())
            .collect();
    }

    pub fn show_confirm(&mut self, message: String, callback: Box<dyn Fn(&mut App) -> Result<()>>) {
        self.confirm_dialog_message = Some(message);
        self.confirm_callback = Some(callback);
        self.current_view = AppView::ConfirmDialog;
    }

    pub fn confirm(&mut self) -> Result<()> {
        if let Some(callback) = self.confirm_callback.take() {
            callback(self)?;
        }
        self.confirm_dialog_message = None;
        self.current_view = AppView::BranchPanel;
        Ok(())
    }

    pub fn cancel_confirm(&mut self) {
        self.confirm_dialog_message = None;
        self.confirm_callback = None;
        self.current_view = AppView::BranchPanel;
    }

    pub fn show_input_dialog(
        &mut self,
        title: String,
        prompt: String,
        callback: Box<dyn Fn(&mut App, &str) -> Result<()>>,
    ) {
        self.input_dialog_title = Some(title);
        self.input_dialog_prompt = Some(prompt);
        self.input_dialog_content = String::new();
        self.input_dialog_callback = Some(callback);
        self.previous_view = self.current_view;
        self.current_view = AppView::InputDialog;
    }

    pub fn submit_input(&mut self) -> Result<()> {
        let content = self.input_dialog_content.clone();
        if let Some(callback) = self.input_dialog_callback.take() {
            callback(self, &content)?;
        }
        self.cancel_input();
        Ok(())
    }

    pub fn cancel_input(&mut self) {
        self.input_dialog_title = None;
        self.input_dialog_prompt = None;
        self.input_dialog_content = String::new();
        self.input_dialog_callback = None;
        self.current_view = self.previous_view;
    }

    pub fn push_input_char(&mut self, c: char) {
        self.input_dialog_content.push(c);
    }

    pub fn pop_input_char(&mut self) {
        self.input_dialog_content.pop();
    }

    pub fn add_repository(&mut self, path: &str) -> Result<()> {
        if Config::is_valid_git_repo(path) {
            self.config.add_repository(path.to_string());
            self.config.save()?;
            self.refresh_repo_statuses();
            self.log_buffer.push_info(format!("Added repository: {}", path));
        } else {
            self.log_buffer.push_error(format!("Invalid git repository: {}", path));
        }
        Ok(())
    }

    pub fn remove_repository(&mut self, path: &str) -> Result<()> {
        self.config.remove_repository(path);
        self.config.save()?;
        self.refresh_repo_statuses();
        self.log_buffer.push_info(format!("Removed repository: {}", path));
        Ok(())
    }

    pub fn quit(&mut self) {
        self.should_quit = true;
    }

    pub fn get_branch_count(&self) -> usize {
        match &self.branch_list {
            Some(bl) => {
                if self.show_remote_branches {
                    bl.remote.len()
                } else {
                    bl.local.len()
                }
            }
            None => 0,
        }
    }

    pub fn get_selected_branch(&self) -> Option<String> {
        match &self.branch_list {
            Some(bl) => {
                let branches = if self.show_remote_branches {
                    &bl.remote
                } else {
                    &bl.local
                };
                branches
                    .get(self.selected_branch_index)
                    .map(|b| b.name.clone())
            }
            None => None,
        }
    }

    pub fn refresh_pull_remotes(&mut self) {
        self.pull_remote_list.clear();
        self.pull_remote_branches.clear();

        if let Some(branch_list) = &self.branch_list {
            let mut remotes = std::collections::BTreeSet::new();
            for branch in &branch_list.remote {
                if let Some(pos) = branch.name.find('/') {
                    let remote_name = &branch.name[..pos];
                    remotes.insert(remote_name.to_string());
                }
            }
            self.pull_remote_list = remotes.into_iter().collect();
        }

        self.refresh_pull_remote_branches();
    }

    pub fn refresh_pull_remote_branches(&mut self) {
        self.pull_remote_branches.clear();

        if let Some(remote) = self.pull_remote_list.get(self.pull_selected_remote_index) {
            let prefix = format!("{}/", remote);
            if let Some(branch_list) = &self.branch_list {
                for branch in &branch_list.remote {
                    if branch.name.starts_with(&prefix) {
                        let name = branch.name[prefix.len()..].to_string();
                        if name != "HEAD" {
                            self.pull_remote_branches.push(name);
                        }
                    }
                }
            }
        }
    }

    pub fn get_selected_local_branch_name(&self) -> Option<String> {
        self.branch_list.as_ref().and_then(|bl| {
            bl.local
                .get(self.pull_selected_local_index)
                .map(|b| b.name.clone())
        })
    }

    pub fn get_selected_remote_branch_name(&self) -> Option<(String, String)> {
        let remote = self.pull_remote_list.get(self.pull_selected_remote_index)?;
        let branch = self.pull_remote_branches.get(self.pull_selected_remote_branch_index)?;
        Some((remote.clone(), branch.clone()))
    }

    pub fn get_status_files(&self) -> Vec<&crate::git::status::FileStatus> {
        let status = match &self.repo_status {
            Some(s) => s,
            None => return Vec::new(),
        };

        let files: Vec<&crate::git::status::FileStatus> = match self.status_view_mode {
            StatusViewMode::All => status.changed_files.iter().collect(),
            StatusViewMode::Staged => status.staged_files.iter().collect(),
            StatusViewMode::Unstaged => status.unstaged_files.iter().collect(),
            StatusViewMode::Untracked => status.untracked_files.iter().collect(),
        };

        if self.status_filter_text.is_empty() {
            return files;
        }

        let filter = self.status_filter_text.to_lowercase();
        files
            .into_iter()
            .filter(|f| f.path().to_lowercase().contains(&filter))
            .collect()
    }

    pub fn get_selected_status_file(&self) -> Option<&crate::git::status::FileStatus> {
        let files = self.get_status_files();
        files.get(self.status_selected_index).copied()
    }
}
