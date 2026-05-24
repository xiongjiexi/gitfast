use anyhow::{Context, Result};
use better_panic::Settings;
use clap::Parser;
use ratatui::Terminal;

/// GitFast - 多仓库 Git 管理 TUI 工具
#[derive(Parser, Debug)]
#[command(version, about = "多仓库 Git 管理 TUI 工具", long_about = None)]
struct Cli {
    /// 配置文件路径
    #[arg(short, long)]
    config: Option<String>,

    /// 仓库根目录
    #[arg(short, long)]
    root: Option<String>,
}

mod config;
mod app;
mod git;
mod ui;
mod utils;
mod event;

fn main() -> Result<()> {
    // 初始化更好的 panic 信息
    let _ = Settings::auto().most_recent_first(true).create_panic_handler();

    // 初始化日志
    utils::logger::init_logger(None, utils::logger::level_from_str("info"))
        .context("无法初始化日志系统")?;

    // 解析命令行参数
    let cli = Cli::parse();

    log::info!("GitFast starting...");

    // 初始化应用状态
    let mut app = app::AppState::new()
        .context("无法初始化应用状态")?;

    // 如果命令行指定了配置文件，使用指定的配置
    if let Some(config_path) = cli.config {
        app.config = config::AppConfig::load_from_file(&config_path)
            .context("无法加载指定的配置文件")?;
    }

    // 如果命令行指定了仓库根目录，扫描并添加仓库
    if let Some(root) = cli.root {
        let root_path = config::AppConfig::expand_path(&root);
        if root_path.exists() && root_path.is_dir() {
            // 扫描目录下的所有 Git 仓库
            for entry in walkdir::WalkDir::new(&root_path)
                .max_depth(3)
                .into_iter()
                .filter_map(|e| e.ok())
            {
                if entry.file_type().is_dir() && entry.file_name() == ".git" {
                    if let Some(parent) = entry.path().parent() {
                        let repo_entry = config::RepoEntry {
                            path: parent.to_string_lossy().to_string(),
                            name: None,
                        };
                        app.config.repos.push(repo_entry);
                    }
                }
            }
        }
    }

    // 初始化终端（自动启用 raw 模式、进入备用屏幕、启用鼠标捕获）
    let mut terminal = ratatui::init();

    // 运行事件循环
    let result = event::run_event_loop(&mut terminal, &mut app);

    // 恢复终端（自动禁用 raw 模式、离开备用屏幕、禁用鼠标捕获、显示光标）
    ratatui::restore();

    // 处理事件循环结果
    match result {
        Ok(_) => {
            log::info!("GitFast 正常退出");
            Ok(())
        }
        Err(e) => {
            log::error!("GitFast 异常退出: {}", e);
            Err(e)
        }
    }
}
