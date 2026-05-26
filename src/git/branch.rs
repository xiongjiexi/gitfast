use anyhow::Result;
use git2::{BranchType, Repository};

#[derive(Debug, Clone)]
pub struct Branch {
    pub name: String,
    pub is_local: bool,
    pub is_current: bool,
}

#[derive(Debug, Clone)]
pub struct BranchList {
    pub local: Vec<Branch>,
    pub remote: Vec<Branch>,
    pub current: String,
}

impl BranchList {
    pub fn from_path(repo_path: &str) -> Result<Self> {
        let repo = Repository::open(repo_path)?;
        let head = repo.head()?;
        let current = head.shorthand().unwrap_or("HEAD").to_string();

        let mut local = Vec::new();
        let mut remote = Vec::new();

        for branch in repo.branches(Some(BranchType::Local))? {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("").to_string();
            if !name.is_empty() {
                let is_current = name == current;
                local.push(Branch {
                    name,
                    is_local: true,
                    is_current,
                });
            }
        }

        for branch in repo.branches(Some(BranchType::Remote))? {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("").to_string();
            if !name.is_empty() {
                remote.push(Branch {
                    name,
                    is_local: false,
                    is_current: false,
                });
            }
        }

        Ok(BranchList {
            local,
            remote,
            current,
        })
    }

    pub fn all_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        names.extend(self.local.iter().map(|b| b.name.clone()));
        names.extend(self.remote.iter().map(|b| b.name.clone()));
        names
    }
}
