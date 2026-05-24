use crate::git::branch;
use crate::app::AppState;
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

/// 分支面板状态
pub struct BranchPanel {
    /// 本地分支列表
    pub local_branches: Vec<branch::BranchInfo>,
    /// 远程分支列表
    pub remote_branches: Vec<branch::BranchInfo>,
    /// 当前选中的分支索引
    pub selected_index: usize,
    /// 是否显示远程分支
    pub show_remote: bool,
    /// 输入框内容（用于创建分支）
    pub input_buffer: String,
    /// 是否正在创建分支
    pub creating_branch: bool,
}

impl BranchPanel {
    /// 创建新的分支面板
    pub fn new() -> Self {
        Self {
            local_branches: Vec::new(),
            remote_branches: Vec::new(),
            selected_index: 0,
            show_remote: false,
            input_buffer: String::new(),
            creating_branch: false,
        }
    }

    /// 刷新分支列表
    pub fn refresh(&mut self, repo: &git2::Repository) -> Result<()> {
        self.local_branches = branch::list_local_branches(repo)
            .context("无法获取本地分支列表")?;
        
        self.remote_branches = branch::list_remote_branches(repo)
            .context("无法获取远程分支列表")?;

        // 计算 ahead/behind
        for local_branch in &mut self.local_branches {
            if let Ok((ahead, behind)) = branch::calculate_ahead_behind(
                repo,
                &local_branch.name,
                &format!("origin/{}", local_branch.name),
            ) {
                local_branch.ahead_behind = Some((ahead, behind));
            }
        }

        Ok(())
    }

    /// 渲染分支面板
    pub fn render(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        // 分割区域：上方分支列表，下方操作提示
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Min(1),
                    Constraint::Length(3),
                ]
                .as_ref(),
            )
            .split(area);

        // 渲染分支列表
        self.render_branch_list(frame, chunks[0], app);

        // 渲染操作提示
        self.render_help(frame, chunks[1]);
    }

    /// 渲染分支列表
    fn render_branch_list(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        let branches = if self.show_remote {
            &self.remote_branches
        } else {
            &self.local_branches
        };

        let items: Vec<ListItem> = branches
            .iter()
            .enumerate()
            .map(|(i, branch_info)| {
                let style = if branch_info.is_current {
                    Style::default()
                        .fg(Color::Green)
                        .add_modifier(Modifier::BOLD)
                } else if i == self.selected_index {
                    Style::default()
                        .bg(Color::DarkGray)
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                let prefix = if branch_info.is_current {
                    "● "
                } else if i == self.selected_index {
                    "► "
                } else {
                    "  "
                };

                let branch_display = if branch_info.is_remote {
                    format!("  remotes/{}", branch_info.name)
                } else {
                    branch_info.name.clone()
                };

                let mut spans = vec![
                    Span::styled(format!("{}{}", prefix, branch_display), style),
                ];

                if let Some(ref commit) = branch_info.latest_commit {
                    spans.push(Span::styled(
                        format!(" ({})", commit),
                        Style::default().fg(Color::Gray),
                    ));
                }

                if let Some((ahead, behind)) = branch_info.ahead_behind {
                    if ahead > 0 {
                        spans.push(Span::styled(
                            format!(" ↑{}", ahead),
                            Style::default().fg(Color::Green),
                        ));
                    }
                    if behind > 0 {
                        spans.push(Span::styled(
                            format!(" ↓{}", behind),
                            Style::default().fg(Color::Red),
                        ));
                    }
                }

                ListItem::new(Line::from(spans))
            })
            .collect();

        let title = if self.show_remote {
            " 分支列表 (远程) "
        } else {
            " 分支列表 (本地) "
        };

        let list = List::new(items)
            .block(super::layout::create_block(title, Color::Magenta))
            .highlight_style(super::layout::highlight_style())
            .highlight_symbol("► ");

        let mut state = ListState::default();
        state.select(Some(self.selected_index));

        frame.render_stateful_widget(list, area, &mut state);
    }

    /// 渲染操作提示
    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help_text = if self.creating_branch {
            format!("创建新分支: {} (Enter 确认, Esc 取消)", self.input_buffer)
        } else {
            "b: 创建分支 | d: 删除分支 | Enter: 切换分支 | r: 刷新 | Tab: 切换本地/远程"
                .to_string()
        };

        let paragraph = Paragraph::new(help_text)
            .block(Block::default().borders(Borders::TOP))
            .style(Style::default().fg(Color::Gray));

        frame.render_widget(paragraph, area);
    }

    /// 处理输入
    pub fn handle_input(&mut self, key: crossterm::event::KeyEvent, app: &mut AppState) -> Result<bool> {
        if self.creating_branch {
            match key.code {
                crossterm::event::KeyCode::Enter => {
                    // 创建分支
                    if !self.input_buffer.is_empty() {
                        if let Some(ref repo) = app.repo {
                            branch::create_branch(repo, &self.input_buffer, true)?;
                            self.input_buffer.clear();
                            self.creating_branch = false;
                            self.refresh(repo)?;
                            app.refresh_status()?;
                        }
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Esc => {
                    self.input_buffer.clear();
                    self.creating_branch = false;
                    return Ok(true);
                }
                crossterm::event::KeyCode::Char(c) => {
                    self.input_buffer.push(c);
                    return Ok(true);
                }
                crossterm::event::KeyCode::Backspace => {
                    self.input_buffer.pop();
                    return Ok(true);
                }
                _ => {}
            }
        } else {
            match key.code {
                crossterm::event::KeyCode::Char('b') => {
                    self.creating_branch = true;
                    self.input_buffer.clear();
                    return Ok(true);
                }
                crossterm::event::KeyCode::Char('d') => {
                    // 删除当前选中的分支
                    let branches = if self.show_remote {
                        &self.local_branches
                    } else {
                        &self.local_branches
                    };

                    if let Some(branch_info) = branches.get(self.selected_index) {
                        if let Some(ref repo) = app.repo {
                            if !branch_info.is_current {
                                branch::delete_branch(repo, &branch_info.name)?;
                                self.refresh(repo)?;
                            }
                        }
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Enter => {
                    // 切换分支
                    let branches = if self.show_remote {
                        &self.remote_branches
                    } else {
                        &self.local_branches
                    };

                    if let Some(branch_info) = branches.get(self.selected_index) {
                        if let Some(ref repo) = app.repo {
                            let branch_name = if self.show_remote {
                                branch_info.name.replace("origin/", "")
                            } else {
                                branch_info.name.clone()
                            };

                            if !branch_info.is_current {
                                branch::checkout_branch(repo, &branch_name)?;
                                app.refresh_status()?;
                            }
                        }
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Char('r') => {
                    // 刷新分支列表
                    if let Some(ref repo) = app.repo {
                        self.refresh(repo)?;
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Tab => {
                    // 切换本地/远程分支显示
                    self.show_remote = !self.show_remote;
                    self.selected_index = 0;
                    return Ok(true);
                }
                crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                    if self.selected_index > 0 {
                        self.selected_index -= 1;
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                    let max_index = if self.show_remote {
                        self.remote_branches.len()
                    } else {
                        self.local_branches.len()
                    };

                    if self.selected_index < max_index - 1 {
                        self.selected_index += 1;
                    }
                    return Ok(true);
                }
                _ => {}
            }
        }

        Ok(false)
    }
}
