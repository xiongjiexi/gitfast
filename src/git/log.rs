use anyhow::Result;
use git2::{Repository, Time};
use std::time::SystemTime;

#[derive(Debug, Clone)]
pub struct Commit {
    pub short_hash: String,
    pub full_hash: String,
    pub author: String,
    pub email: String,
    pub date: String,
    pub message: String,
    pub diff: Option<String>,
}

#[derive(Debug, Clone)]
pub struct CommitList {
    pub commits: Vec<Commit>,
}

impl CommitList {
    pub fn from_path(repo_path: &str, limit: usize) -> Result<Self> {
        let repo = Repository::open(repo_path)?;
        let mut revwalk = repo.revwalk()?;
        revwalk.push_head()?;
        revwalk.set_sorting(git2::Sort::TIME | git2::Sort::REVERSE)?;

        let mut commits = Vec::new();

        for (i, oid) in revwalk.enumerate() {
            if i >= limit {
                break;
            }
            let oid = oid?;
            let commit = repo.find_commit(oid)?;
            let author = commit.author();

            let short_hash = format!("{:.8}", oid);
            let full_hash = oid.to_string();
            let author_name = author.name().unwrap_or("unknown").to_string();
            let email = author.email().unwrap_or("unknown").to_string();
            let date = format_time(author.when());
            let message = commit.message().unwrap_or("").to_string();

            commits.push(Commit {
                short_hash,
                full_hash,
                author: author_name,
                email,
                date,
                message,
                diff: None,
            });
        }

        Ok(CommitList { commits })
    }
}

fn format_time(time: Time) -> String {
    let system_time = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(time.seconds() as u64);
    let datetime: chrono::DateTime<chrono::Local> = system_time.into();
    datetime.format("%Y-%m-%d %H:%M").to_string()
}
