use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// 仓库条目
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct RepoEntry {
    /// 仓库路径
    pub path: String,
    /// 友好名称（可选，从路径自动派生）
    pub name: Option<String>,
}

/// 应用配置
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct AppConfig {
    /// 仓库列表
    pub repos: Vec<RepoEntry>,
    /// 默认仓库索引
    pub default: Option<usize>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            repos: Vec::new(),
            default: None,
        }
    }
}

impl AppConfig {
    /// 从配置文件加载配置
    /// 优先级：当前目录的 .gitfast.toml > 用户目录的 .gitfast.toml
    pub fn load() -> Result<Self> {
        // 尝试从当前目录加载
        let local_config = Path::new(".gitfast.toml");
        if local_config.exists() {
            return Self::load_from_file(local_config);
        }

        // 尝试从用户目录加载
        if let Some(home_dir) = dirs::home_dir() {
            let home_config = home_dir.join(".gitfast.toml");
            if home_config.exists() {
                return Self::load_from_file(&home_config);
            }
        }

        // 没有配置文件，返回默认配置
        Ok(Self::default())
    }

    /// 从指定文件加载配置
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(&path)
            .with_context(|| format!("无法读取配置文件: {}", path.as_ref().display()))?;
        
        let config: AppConfig = toml::from_str(&content)
            .with_context(|| format!("无法解析配置文件: {}", path.as_ref().display()))?;
        
        Ok(config)
    }

    /// 保存配置到用户目录
    pub fn save(&self) -> Result<()> {
        let config_path = if let Some(home_dir) = dirs::home_dir() {
            home_dir.join(".gitfast.toml")
        } else {
            return Err(anyhow::anyhow!("无法确定用户目录"));
        };

        let content = toml::to_string_pretty(self)
            .context("无法序列化配置")?;
        
        fs::write(&config_path, content)
            .with_context(|| format!("无法写入配置文件: {}", config_path.display()))?;
        
        Ok(())
    }

    /// 展开路径中的 ~ 为用户目录
    pub fn expand_path(path: &str) -> PathBuf {
        if path.starts_with("~/") {
            if let Some(home_dir) = dirs::home_dir() {
                return home_dir.join(&path[2..]);
            }
        }
        PathBuf::from(path)
    }

    /// 获取所有仓库的友好名称列表
    pub fn repo_names(&self) -> Vec<String> {
        self.repos
            .iter()
            .map(|repo| {
                repo.name
                    .clone()
                    .unwrap_or_else(|| Self::path_to_name(&repo.path))
            })
            .collect()
    }

    /// 从路径提取友好名称
    pub fn path_to_name(path: &str) -> String {
        let expanded = Self::expand_path(path);
        expanded
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path)
            .to_string()
    }
}
