use anyhow::Result;
use git2::{Repository, StatusOptions};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct RepoStatus {
    pub path: String,
    pub name: String,
    pub current_branch: String,
    pub is_clean: bool,
    pub ahead: usize,
    pub behind: usize,
    pub changed_files: Vec<FileStatus>,
    pub staged_files: Vec<FileStatus>,
    pub unstaged_files: Vec<FileStatus>,
    pub untracked_files: Vec<FileStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FileStatus {
    Added(String),
    Modified(String),
    Deleted(String),
    Untracked(String),
    Renamed(String),
    TypeChanged(String),
}

impl FileStatus {
    pub fn path(&self) -> &str {
        match self {
            FileStatus::Added(p) => p,
            FileStatus::Modified(p) => p,
            FileStatus::Deleted(p) => p,
            FileStatus::Untracked(p) => p,
            FileStatus::Renamed(p) => p,
            FileStatus::TypeChanged(p) => p,
        }
    }

    pub fn kind_str(&self) -> &'static str {
        match self {
            FileStatus::Added(_) => "Added",
            FileStatus::Modified(_) => "Modified",
            FileStatus::Deleted(_) => "Deleted",
            FileStatus::Untracked(_) => "Untracked",
            FileStatus::Renamed(_) => "Renamed",
            FileStatus::TypeChanged(_) => "TypeChanged",
        }
    }

    pub fn status_code(&self) -> &'static str {
        match self {
            FileStatus::Added(_) => "A",
            FileStatus::Modified(_) => "M",
            FileStatus::Deleted(_) => "D",
            FileStatus::Untracked(_) => "?",
            FileStatus::Renamed(_) => "R",
            FileStatus::TypeChanged(_) => "T",
        }
    }
}

impl RepoStatus {
    pub fn from_path(repo_path: &str) -> Result<Self> {
        let repo = Repository::open(repo_path)?;
        let path = repo_path.to_string();
        let name = Path::new(repo_path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown")
            .to_string();

        let head = repo.head()?;
        let current_branch = head
            .shorthand()
            .unwrap_or("HEAD detached")
            .to_string();

        let mut status_opts = StatusOptions::new();
        status_opts.include_untracked(true).include_ignored(false);
        status_opts.renames_head_to_index(true).renames_index_to_workdir(true);

        let index_statuses = repo.statuses(Some(&mut status_opts))?;
        let is_clean = index_statuses.is_empty();

        let mut staged_files = Vec::new();
        let mut unstaged_files = Vec::new();
        let mut untracked_files = Vec::new();

        for entry in index_statuses.iter() {
            let file_path = entry.path().unwrap_or("unknown").to_string();
            let status = entry.status();

            if status.is_index_new() {
                staged_files.push(FileStatus::Added(file_path.clone()));
            } else if status.is_index_modified() {
                staged_files.push(FileStatus::Modified(file_path.clone()));
            } else if status.is_index_deleted() {
                staged_files.push(FileStatus::Deleted(file_path.clone()));
            } else if status.is_index_renamed() {
                staged_files.push(FileStatus::Renamed(file_path.clone()));
            } else if status.is_index_typechange() {
                staged_files.push(FileStatus::TypeChanged(file_path.clone()));
            }

            if status.is_wt_new() {
                if !status.is_index_new() {
                    untracked_files.push(FileStatus::Untracked(file_path.clone()));
                }
            } else if status.is_wt_modified() {
                unstaged_files.push(FileStatus::Modified(file_path.clone()));
            } else if status.is_wt_deleted() {
                unstaged_files.push(FileStatus::Deleted(file_path.clone()));
            } else if status.is_wt_renamed() {
                unstaged_files.push(FileStatus::Renamed(file_path.clone()));
            } else if status.is_wt_typechange() {
                unstaged_files.push(FileStatus::TypeChanged(file_path.clone()));
            }

            if status.is_wt_modified() && status.is_index_modified() {
                staged_files.push(FileStatus::Modified(file_path.clone()));
                unstaged_files.push(FileStatus::Modified(file_path));
            }
        }

        let mut changed_files = Vec::new();
        changed_files.extend(staged_files.clone());
        changed_files.extend(unstaged_files.clone());
        changed_files.extend(untracked_files.clone());

        let (ahead, behind) = Self::get_ahead_behind(&repo, &current_branch)?;

        Ok(RepoStatus {
            path,
            name,
            current_branch,
            is_clean,
            ahead,
            behind,
            changed_files,
            staged_files,
            unstaged_files,
            untracked_files,
        })
    }

    fn get_ahead_behind(repo: &Repository, branch: &str) -> Result<(usize, usize)> {
        let local_ref = match repo.find_branch(branch, git2::BranchType::Local) {
            Ok(b) => b,
            Err(_) => return Ok((0, 0)),
        };

        let local_oid = local_ref.get().target().unwrap();

        let upstream = match local_ref.upstream() {
            Ok(u) => u,
            Err(_) => return Ok((0, 0)),
        };

        let upstream_oid = upstream.get().target().unwrap();

        let (ahead, behind) = repo.graph_ahead_behind(local_oid, upstream_oid)?;
        Ok((ahead, behind))
    }
}
