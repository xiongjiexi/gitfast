use anyhow::{Context, Result};
use log::{Level, LevelFilter, Log, Metadata, Record};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::Mutex;

/// 自定义日志器
struct SimpleLogger {
    file: Mutex<Option<File>>,
    level: LevelFilter,
}

impl Log for SimpleLogger {
    fn enabled(&self, metadata: &Metadata) -> bool {
        metadata.level() <= self.level
    }

    fn log(&self, record: &Record) {
        if self.enabled(record.metadata()) {
            // 输出到标准错误
            eprintln!("[{}] {}", record.level(), record.args());

            // 输出到文件
            if let Ok(mut file) = self.file.lock() {
                if let Some(file) = file.as_mut() {
                    let _ = writeln!(
                        file,
                        "[{}] {}:{} - {}",
                        record.level(),
                        record.file().unwrap_or("unknown"),
                        record.line().unwrap_or(0),
                        record.args()
                    );
                }
            }
        }
    }

    fn flush(&self) {
        if let Ok(mut file) = self.file.lock() {
            if let Some(file) = file.as_mut() {
                let _ = file.flush();
            }
        }
    }
}

/// 初始化日志系统
pub fn init_logger(log_file: Option<&str>, level: LevelFilter) -> Result<()> {
    let file = if let Some(path) = log_file {
        let file_result = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path);
        
        Some(file_result.with_context(|| format!("无法打开日志文件: {}", path))?)
    } else {
        None
    };

    let logger = Box::new(SimpleLogger {
        file: Mutex::new(file),
        level,
    });

    log::set_boxed_logger(logger)
        .map_err(|e| anyhow::anyhow!("无法初始化日志系统: {}", e))?;
    
    log::set_max_level(level);

    Ok(())
}

/// 获取日志级别从字符串
pub fn level_from_str(s: &str) -> LevelFilter {
    match s.to_lowercase().as_str() {
        "error" => LevelFilter::Error,
        "warn" => LevelFilter::Warn,
        "info" => LevelFilter::Info,
        "debug" => LevelFilter::Debug,
        "trace" => LevelFilter::Trace,
        _ => LevelFilter::Info,
    }
}

/// 日志宏便捷函数
#[macro_export]
macro_rules! log_error {
    ($($arg:tt)*) => {
        log::error!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_warn {
    ($($arg:tt)*) => {
        log::warn!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_info {
    ($($arg:tt)*) => {
        log::info!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_debug {
    ($($arg:tt)*) => {
        log::debug!($($arg)*)
    };
}

#[macro_export]
macro_rules! log_trace {
    ($($arg:tt)*) => {
        log::trace!($($arg)*)
    };
}
