use crate::git::log;
use crate::app::AppState;
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

/// Log 面板状态
pub struct LogPanel {
    /// 提交历史列表
    pub commits: Vec<log::CommitInfo>,
    /// 当前选中的提交索引
    pub selected_index: usize,
    /// 是否显示提交详情
    pub show_details: bool,
    /// 提交详情
    pub commit_details: Option<log::CommitDetails>,
    /// 是否正在加载
    pub is_loading: bool,
}

impl LogPanel {
    /// 创建新的 Log 面板
    pub fn new() -> Self {
        Self {
            commits: Vec::new(),
            selected_index: 0,
            show_details: false,
            commit_details: None,
            is_loading: false,
        }
    }

    /// 刷新提交历史
    pub fn refresh(&mut self, repo_path: &std::path::Path) -> Result<()> {
        self.is_loading = true;
        
        // 获取提交历史（最多 200 条）
        match log::get_commit_history(repo_path, 200) {
            Ok(commits) => {
                self.commits = commits;
                self.is_loading = false;
                
                // 如果有提交，自动选中第一条并加载详情
                if !self.commits.is_empty() {
                    self.selected_index = 0;
                    self.load_commit_details(repo_path)?;
                }
                
                Ok(())
            }
            Err(e) => {
                self.is_loading = false;
                Err(e)
            }
        }
    }

    /// 加载提交详情
    fn load_commit_details(&mut self, repo_path: &std::path::Path) -> Result<()> {
        if let Some(commit) = self.commits.get(self.selected_index) {
            match log::get_commit_details(repo_path, &commit.full_id) {
                Ok(details) => {
                    self.commit_details = Some(details);
                    Ok(())
                }
                Err(e) => {
                    self.commit_details = None;
                    Err(e)
                }
            }
        } else {
            self.commit_details = None;
            Ok(())
        }
    }

    /// 渲染 Log 面板
    pub fn render(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        // 根据是否显示详情来分割区域
        if self.show_details && self.commit_details.is_some() {
            // 分割区域：左侧提交列表，右侧提交详情
            let chunks = Layout::default()
                .direction(Direction::Horizontal)
                .constraints(
                    [
                        Constraint::Percentage(50),
                        Constraint::Percentage(50),
                    ]
                    .as_ref(),
                )
                .split(area);

            // 渲染提交列表
            self.render_commit_list(frame, chunks[0]);

            // 渲染提交详情
            if let Some(ref details) = self.commit_details {
                super::menus::render_commit_details(frame, chunks[1], details);
            }
        } else {
            // 只显示提交列表
            self.render_commit_list(frame, area);
        }

        // 渲染底部操作提示
        self.render_help(frame, area);
    }

    /// 渲染提交列表
    fn render_commit_list(&self, frame: &mut Frame, area: Rect) {
        let items: Vec<ListItem> = self
            .commits
            .iter()
            .enumerate()
            .map(|(i, commit)| {
                let style = if i == self.selected_index {
                    Style::default()
                        .bg(Color::DarkGray)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                let merge_mark = if commit.is_merge { "⚡ " } else { "" };

                let line = Line::from(vec![
                    Span::styled(&commit.short_id, Style::default().fg(Color::Cyan)),
                    Span::raw(" "),
                    Span::styled(&commit.author, Style::default().fg(Color::Green)),
                    Span::raw(" "),
                    Span::styled(
                        format!("({})", commit.time_formatted),
                        Style::default().fg(Color::Gray),
                    ),
                    Span::raw(" "),
                    Span::styled(format!("{}{}", merge_mark, commit.summary), style),
                ]);

                ListItem::new(line)
            })
            .collect();

        let title = if self.is_loading {
            " 提交历史 (加载中...) "
        } else {
            " 提交历史 "
        };

        let list = List::new(items)
            .block(super::layout::create_block(title, Color::Blue))
            .highlight_style(super::layout::highlight_style())
            .highlight_symbol("► ");

        let mut state = ListState::default();
        state.select(Some(self.selected_index));

        frame.render_stateful_widget(list, area, &mut state);
    }

    /// 渲染操作提示
    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help_text = if self.show_details {
            "↑/↓: 选择 | Enter: 关闭详情 | d: 详情/关闭 | r: 刷新 | Esc: 关闭面板"
        } else {
            "↑/↓: 选择 | Enter: 查看详情 | d: 查看详情 | r: 刷新 | Esc: 关闭面板"
        };

        let paragraph = Paragraph::new(help_text).block(
            Block::default()
                .borders(Borders::TOP)
                .style(Style::default().fg(Color::Gray)),
        );

        // 在底部渲染提示
        let help_area = Rect {
            y: area.y + area.height - 1,
            height: 1,
            ..area
        };

        frame.render_widget(paragraph, help_area);
    }

    /// 处理输入
    pub fn handle_input(&mut self, key: crossterm::event::KeyEvent, app: &mut AppState) -> Result<bool> {
        if self.is_loading {
            return Ok(false);
        }

        match key.code {
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                    if let Some(ref repo_path) = app.current_repo_path {
                        self.load_commit_details(repo_path)?;
                    }
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                if self.selected_index < self.commits.len() - 1 {
                    self.selected_index += 1;
                    if let Some(ref repo_path) = app.current_repo_path {
                        self.load_commit_details(repo_path)?;
                    }
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::PageUp => {
                // 上翻页
                if self.selected_index >= 10 {
                    self.selected_index -= 10;
                } else {
                    self.selected_index = 0;
                }
                if let Some(ref repo_path) = app.current_repo_path {
                    self.load_commit_details(repo_path)?;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::PageDown => {
                // 下翻页
                if self.selected_index + 10 < self.commits.len() {
                    self.selected_index += 10;
                } else {
                    self.selected_index = self.commits.len() - 1;
                }
                if let Some(ref repo_path) = app.current_repo_path {
                    self.load_commit_details(repo_path)?;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Home => {
                // 跳到开头
                self.selected_index = 0;
                if let Some(ref repo_path) = app.current_repo_path {
                    self.load_commit_details(repo_path)?;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::End => {
                // 跳到结尾
                if !self.commits.is_empty() {
                    self.selected_index = self.commits.len() - 1;
                    if let Some(ref repo_path) = app.current_repo_path {
                        self.load_commit_details(repo_path)?;
                    }
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Enter | crossterm::event::KeyCode::Char('d') => {
                // 切换详情显示
                self.show_details = !self.show_details;
                if self.show_details {
                    if let Some(ref repo_path) = app.current_repo_path {
                        self.load_commit_details(repo_path)?;
                    }
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('r') => {
                // 刷新提交历史
                if let Some(ref repo_path) = app.current_repo_path {
                    self.refresh(repo_path)?;
                }
                return Ok(true);
            }
            _ => {}
        }

        Ok(false)
    }
}
