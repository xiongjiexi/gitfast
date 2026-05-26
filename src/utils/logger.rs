use chrono::Local;
use std::collections::VecDeque;

const MAX_LINES: usize = 500;

#[derive(Debug, Clone)]
pub enum LogLevel {
    Info,
    Error,
    Command,
}

#[derive(Debug, Clone)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: LogLevel,
    pub message: String,
}

impl LogEntry {
    pub fn info(message: String) -> Self {
        LogEntry {
            timestamp: Local::now().format("%H:%M:%S").to_string(),
            level: LogLevel::Info,
            message,
        }
    }

    pub fn error(message: String) -> Self {
        LogEntry {
            timestamp: Local::now().format("%H:%M:%S").to_string(),
            level: LogLevel::Error,
            message,
        }
    }

    pub fn command(command: &str) -> Self {
        LogEntry {
            timestamp: Local::now().format("%H:%M:%S").to_string(),
            level: LogLevel::Command,
            message: format!("> {}", command),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LogBuffer {
    entries: VecDeque<LogEntry>,
}

impl LogBuffer {
    pub fn new() -> Self {
        LogBuffer {
            entries: VecDeque::with_capacity(MAX_LINES),
        }
    }

    pub fn push_info(&mut self, message: String) {
        if self.entries.len() >= MAX_LINES {
            self.entries.pop_front();
        }
        self.entries.push_back(LogEntry::info(message));
    }

    pub fn push_error(&mut self, message: String) {
        if self.entries.len() >= MAX_LINES {
            self.entries.pop_front();
        }
        self.entries.push_back(LogEntry::error(message));
    }

    pub fn push_command(&mut self, command: &str) {
        if self.entries.len() >= MAX_LINES {
            self.entries.pop_front();
        }
        self.entries.push_back(LogEntry::command(command));
    }

    pub fn iter(&self) -> impl Iterator<Item = &LogEntry> {
        self.entries.iter()
    }
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::new()
    }
}
