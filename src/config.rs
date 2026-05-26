use anyhow::{anyhow, Result};
use dirs::config_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub repositories: Vec<String>,
    pub last_repository: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            repositories: Vec::new(),
            last_repository: None,
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let config_path = Self::get_config_path()?;
        if !config_path.exists() {
            let config = Config::default();
            config.save()?;
            Ok(config)
        } else {
            let content = fs::read_to_string(&config_path)?;
            let config = toml::from_str(&content)
                .map_err(|e| anyhow!("Failed to parse config: {}", e))?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let config_path = Self::get_config_path()?;
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let content = toml::to_string(self)?;
        fs::write(&config_path, content)?;
        Ok(())
    }

    pub fn add_repository(&mut self, path: String) {
        if !self.repositories.contains(&path) {
            self.repositories.push(path);
        }
    }

    pub fn remove_repository(&mut self, path: &str) {
        self.repositories.retain(|repo| repo != path);
    }

    pub fn set_last_repository(&mut self, path: String) {
        self.last_repository = Some(path);
    }

    pub fn get_last_repository(&self) -> Option<&String> {
        self.last_repository.as_ref()
    }

    fn get_config_path() -> Result<PathBuf> {
        let mut path = config_dir().ok_or_else(|| anyhow!("Failed to get config directory"))?;
        path.push("gitfast");
        path.push("config.toml");
        Ok(path)
    }

    pub fn is_valid_git_repo(path: &str) -> bool {
        let path = Path::new(path);
        path.join(".git").exists()
    }
}
