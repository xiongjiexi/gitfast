use crate::app::AppState;
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
    Frame,
};

/// 多仓库面板状态
pub struct ReposPanel {
    /// 当前选中的仓库索引
    pub selected_index: usize,
    /// 是否正在编辑仓库名称
    pub editing_index: Option<usize>,
    /// 输入框内容
    pub input_buffer: String,
    /// 是否正在添加新仓库
    pub adding_repo: bool,
}

impl ReposPanel {
    /// 创建新的多仓库面板
    pub fn new() -> Self {
        Self {
            selected_index: 0,
            editing_index: None,
            input_buffer: String::new(),
            adding_repo: false,
        }
    }

    /// 渲染多仓库面板
    pub fn render(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        // 分割区域：上方仓库列表，下方操作提示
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

        // 渲染仓库列表
        self.render_repo_list(frame, chunks[0], app);

        // 渲染操作提示
        self.render_help(frame, chunks[1]);
    }

    /// 渲染仓库列表
    fn render_repo_list(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        let repo_names = app.config.repo_names();
        
        let items: Vec<ListItem> = repo_names
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let style = if i == app.current_repo_index {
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

                let prefix = if i == app.current_repo_index {
                    "● "
                } else if i == self.selected_index {
                    "► "
                } else {
                    "  "
                };

                // 如果有自定义名称，显示自定义名称
                let repo_entry = &app.config.repos[i];
                let display_name = if let Some(ref custom_name) = repo_entry.name {
                    format!("{} ({})", custom_name, name)
                } else {
                    name.clone()
                };

                // 如果正在编辑这个仓库，显示输入框
                let display_name_clone = display_name.clone();
                if self.editing_index == Some(i) {
                    ListItem::new(Line::from(vec![
                        Span::raw(prefix),
                        Span::styled(display_name, style),
                        Span::raw(": "),
                        Span::styled(&self.input_buffer, Style::default().fg(Color::Yellow)),
                        Span::styled("_", Style::default().fg(Color::Yellow).add_modifier(Modifier::SLOW_BLINK)),
                    ]))
                } else {
                    ListItem::new(Line::from(vec![
                        Span::raw(prefix),
                        Span::styled(display_name_clone, style),
                    ]))
                }
            })
            .collect();

        let list = List::new(items)
            .block(super::layout::create_block(" 仓库列表 ", Color::Cyan))
            .highlight_style(super::layout::highlight_style())
            .highlight_symbol("► ");

        let mut state = ListState::default();
        state.select(Some(self.selected_index));

        frame.render_stateful_widget(list, area, &mut state);

        // 如果正在添加新仓库，显示输入框
        if self.adding_repo {
            let input_area = Layout::default()
                .direction(Direction::Vertical)
                .constraints(
                    [
                        Constraint::Min(1),
                        Constraint::Length(3),
                    ]
                    .as_ref(),
                )
                .split(area)[1];

            let input_text = format!("输入仓库路径: {}_", self.input_buffer);
            let input_paragraph = Paragraph::new(input_text)
                .block(Block::default().borders(Borders::TOP).title(" 添加仓库 "));

            frame.render_widget(input_paragraph, input_area);
        }
    }

    /// 渲染操作提示
    fn render_help(&self, frame: &mut Frame, area: Rect) {
        let help_text = if self.editing_index.is_some() {
            "Enter: 保存 | Esc: 取消 | 输入: 编辑仓库名称"
        } else if self.adding_repo {
            "Enter: 添加 | Esc: 取消 | 输入: 仓库路径"
        } else {
            "a: 添加仓库 | d: 删除仓库 | e: 编辑名称 | Enter: 切换仓库 | r: 刷新 | Esc: 关闭"
        };

        let paragraph = Paragraph::new(help_text)
            .block(Block::default().borders(Borders::TOP))
            .style(Style::default().fg(Color::Gray));

        frame.render_widget(paragraph, area);
    }

    /// 处理输入
    pub fn handle_input(&mut self, key: crossterm::event::KeyEvent, app: &mut AppState) -> Result<bool> {
        // 正在编辑仓库名称
        if let Some(edit_idx) = self.editing_index {
            match key.code {
                crossterm::event::KeyCode::Enter => {
                    // 保存仓库名称
                    if !self.input_buffer.is_empty() {
                        app.config.repos[edit_idx].name = Some(self.input_buffer.clone());
                        app.config.save()?;
                    } else {
                        app.config.repos[edit_idx].name = None;
                        app.config.save()?;
                    }
                    self.editing_index = None;
                    self.input_buffer.clear();
                    return Ok(true);
                }
                crossterm::event::KeyCode::Esc => {
                    self.editing_index = None;
                    self.input_buffer.clear();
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
        }

        // 正在添加新仓库
        if self.adding_repo {
            match key.code {
                crossterm::event::KeyCode::Enter => {
                    // 添加新仓库
                    if !self.input_buffer.is_empty() {
                        let repo_path = crate::config::AppConfig::expand_path(&self.input_buffer);
                        
                        if repo_path.exists() {
                            let repo_entry = crate::config::RepoEntry {
                                path: self.input_buffer.clone(),
                                name: None,
                            };
                            app.config.repos.push(repo_entry);
                            app.config.save()?;
                            
                            // 如果这是第一个仓库，自动切换
                            if app.config.repos.len() == 1 {
                                app.switch_repo(0)?;
                            }
                        } else {
                            app.add_message(format!("路径不存在: {}", self.input_buffer));
                        }
                        
                        self.adding_repo = false;
                        self.input_buffer.clear();
                    }
                    return Ok(true);
                }
                crossterm::event::KeyCode::Esc => {
                    self.adding_repo = false;
                    self.input_buffer.clear();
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
        }

        // 正常模式
        match key.code {
            crossterm::event::KeyCode::Char('a') => {
                // 添加新仓库
                self.adding_repo = true;
                self.input_buffer.clear();
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('d') => {
                // 删除当前选中的仓库
                if !app.config.repos.is_empty() && self.selected_index < app.config.repos.len() {
                    app.config.repos.remove(self.selected_index);
                    app.config.save()?;
                    
                    // 调整选中索引
                    if self.selected_index >= app.config.repos.len() && !app.config.repos.is_empty() {
                        self.selected_index = app.config.repos.len() - 1;
                    }
                    
                    // 如果删除的是当前仓库，切换到其他仓库
                    if self.selected_index == app.current_repo_index {
                        if !app.config.repos.is_empty() {
                            app.switch_repo(0)?;
                        } else {
                            app.current_repo_index = 0;
                            app.current_repo_path = None;
                            app.repo = None;
                        }
                    }
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('e') => {
                // 编辑仓库名称
                if !app.config.repos.is_empty() && self.selected_index < app.config.repos.len() {
                    self.editing_index = Some(self.selected_index);
                    self.input_buffer = app.config.repos[self.selected_index]
                        .name
                        .clone()
                        .unwrap_or_default();
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Enter => {
                // 切换到选中的仓库
                if !app.config.repos.is_empty() && self.selected_index < app.config.repos.len() {
                    app.switch_repo(self.selected_index)?;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('r') => {
                // 刷新仓库列表
                // 重新加载配置
                app.config = crate::config::AppConfig::load()?;
                return Ok(true);
            }
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                if self.selected_index > 0 {
                    self.selected_index -= 1;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                if !app.config.repos.is_empty() && self.selected_index < app.config.repos.len() - 1 {
                    self.selected_index += 1;
                }
                return Ok(true);
            }
            _ => {}
        }

        Ok(false)
    }
}
