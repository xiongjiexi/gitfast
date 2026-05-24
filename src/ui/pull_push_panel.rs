use crate::git::exec;
use crate::app::AppState;
use anyhow::{Context, Result};
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

/// Pull/Push 面板状态
pub struct PullPushPanel {
    /// 当前选中的操作
    pub selected_action: usize,
    /// 是否正在执行操作
    pub is_executing: bool,
    /// 执行结果消息
    pub result_message: Option<String>,
}

impl PullPushPanel {
    /// 创建新的 Pull/Push 面板
    pub fn new() -> Self {
        Self {
            selected_action: 0,
            is_executing: false,
            result_message: None,
        }
    }

    /// 渲染 Pull/Push 面板
    pub fn render(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        // 分割区域：上方操作列表，下方结果消息
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Length(6),
                    Constraint::Min(1),
                ]
                .as_ref(),
            )
            .split(area);

        // 渲染操作列表
        self.render_actions(frame, chunks[0], app);

        // 渲染结果消息
        self.render_result(frame, chunks[1]);
    }

    /// 渲染操作列表
    fn render_actions(&self, frame: &mut Frame, area: Rect, app: &AppState) {
        let repo_name = app.current_repo_name();
        let branch_name = app.current_branch.as_deref().unwrap_or("无");

        let items = vec![
            ListItem::new(Line::from(vec![
                Span::styled("p", Style::default().fg(Color::Yellow)),
                Span::raw(" - "),
                Span::styled("拉取 (Pull)", Style::default().fg(Color::White)),
                Span::raw(" - 从远程获取并合并更改"),
            ])),
            ListItem::new(Line::from(vec![
                Span::styled("P", Style::default().fg(Color::Yellow)),
                Span::raw(" - "),
                Span::styled("推送 (Push)", Style::default().fg(Color::White)),
                Span::raw(" - 将本地提交推送到远程"),
            ])),
            ListItem::new(Line::from(vec![
                Span::styled("f", Style::default().fg(Color::Yellow)),
                Span::raw(" - "),
                Span::styled("获取 (Fetch)", Style::default().fg(Color::White)),
                Span::raw(" - 仅获取远程更新，不合并"),
            ])),
        ];

        let info_text = vec![
            Line::from(vec![
                Span::styled("仓库: ", Style::default().fg(Color::Gray)),
                Span::styled(&repo_name, Style::default().fg(Color::Cyan)),
            ]),
            Line::from(vec![
                Span::styled("分支: ", Style::default().fg(Color::Gray)),
                Span::styled(branch_name, Style::default().fg(Color::Magenta)),
            ]),
            Line::from(""),
        ];

        // 分割区域：上方信息，下方操作列表
        let inner_chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Length(3),
                    Constraint::Min(1),
                ]
                .as_ref(),
            )
            .split(area);

        // 渲染信息
        let info_paragraph = Paragraph::new(Text::from(info_text))
            .block(Block::default());
        frame.render_widget(info_paragraph, inner_chunks[0]);

        // 渲染操作列表
        let list = List::new(items)
            .block(super::layout::create_block(" Pull/Push 操作 ", Color::Green))
            .highlight_style(super::layout::highlight_style())
            .highlight_symbol("► ");

        let mut state = ListState::default();
        state.select(Some(self.selected_action));

        frame.render_stateful_widget(list, inner_chunks[1], &mut state);
    }

    /// 渲染结果消息
    fn render_result(&self, frame: &mut Frame, area: Rect) {
        let text = if let Some(ref msg) = self.result_message {
            vec![Line::from(vec![
                Span::styled("结果: ", Style::default().fg(Color::Gray)),
                Span::styled(msg, Style::default().fg(Color::White)),
            ])]
        } else if self.is_executing {
            vec![Line::from(vec![
                Span::styled("正在执行...", Style::default().fg(Color::Yellow)),
            ])]
        } else {
            vec![Line::from(vec![
                Span::styled("提示: ", Style::default().fg(Color::Gray)),
                Span::raw("选择操作并按 Enter 执行，或按 Esc 关闭面板"),
            ])]
        };

        let paragraph = Paragraph::new(Text::from(text))
            .block(Block::default().borders(Borders::TOP))
            .wrap(Wrap { trim: true });

        frame.render_widget(paragraph, area);
    }

    /// 处理输入
    pub fn handle_input(&mut self, key: crossterm::event::KeyEvent, app: &mut AppState) -> Result<bool> {
        if self.is_executing {
            return Ok(false);
        }

        match key.code {
            crossterm::event::KeyCode::Up | crossterm::event::KeyCode::Char('k') => {
                if self.selected_action > 0 {
                    self.selected_action -= 1;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Down | crossterm::event::KeyCode::Char('j') => {
                if self.selected_action < 2 {
                    self.selected_action += 1;
                }
                return Ok(true);
            }
            crossterm::event::KeyCode::Enter => {
                // 执行选中的操作
                self.execute_action(app)?;
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('p') => {
                self.selected_action = 0;
                self.execute_action(app)?;
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('P') => {
                self.selected_action = 1;
                self.execute_action(app)?;
                return Ok(true);
            }
            crossterm::event::KeyCode::Char('f') => {
                self.selected_action = 2;
                self.execute_action(app)?;
                return Ok(true);
            }
            _ => {}
        }

        Ok(false)
    }

    /// 执行选中的操作
    fn execute_action(&mut self, app: &mut AppState) -> Result<()> {
        if let Some(ref repo) = app.repo {
            self.is_executing = true;
            self.result_message = None;

            // 获取远程名称（默认 origin）
            let remote_name = "origin";
            let branch_name = app.current_branch.as_deref().unwrap_or("main");

            let result = match self.selected_action {
                0 => {
                    // Pull
                    exec::GitExecutor::new(repo).pull(remote_name)
                }
                1 => {
                    // Push
                    exec::GitExecutor::new(repo).push(remote_name, branch_name)
                }
                2 => {
                    // Fetch
                    exec::GitExecutor::new(repo).fetch(remote_name)
                }
                _ => Ok(()),
            };

            self.is_executing = false;

            match result {
                Ok(_) => {
                    let action_name = match self.selected_action {
                        0 => "拉取",
                        1 => "推送",
                        2 => "获取",
                        _ => "未知",
                    };
                    self.result_message = Some(format!("{}成功", action_name));
                    
                    // 刷新状态
                    app.refresh_status()?;
                }
                Err(e) => {
                    self.result_message = Some(format!("操作失败: {}", e));
                }
            }
        } else {
            self.result_message = Some("未打开仓库".to_string());
        }

        Ok(())
    }
}
