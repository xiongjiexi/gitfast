use crate::app::AppState;
use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Clear, Paragraph, Wrap},
    Frame,
};

/// 确认对话框类型
pub enum ConfirmAction {
    /// 退出应用
    Quit,
    /// 丢弃文件修改
    DiscardChanges(String),
    /// 删除分支
    DeleteBranch(String),
    /// 删除仓库
    DeleteRepo(usize),
    /// 重置暂存区
    ResetStaging,
    /// 清理未跟踪文件
    CleanUntracked,
}

/// 确认对话框状态
pub struct ConfirmDialog {
    /// 是否显示对话框
    pub visible: bool,
    /// 对话框标题
    pub title: String,
    /// 对话框内容
    pub message: String,
    /// 确认操作
    pub action: Option<ConfirmAction>,
    /// 是否选中确认按钮
    pub confirm_selected: bool,
}

impl ConfirmDialog {
    /// 创建新的确认对话框
    pub fn new() -> Self {
        Self {
            visible: false,
            title: " 确认 ".to_string(),
            message: String::new(),
            action: None,
            confirm_selected: true,
        }
    }

    /// 显示确认对话框
    pub fn show(&mut self, title: &str, message: &str, action: ConfirmAction) {
        self.visible = true;
        self.title = title.to_string();
        self.message = message.to_string();
        self.action = Some(action);
        self.confirm_selected = true;
    }

    /// 隐藏确认对话框
    pub fn hide(&mut self) {
        self.visible = false;
        self.action = None;
    }

    /// 渲染确认对话框
    pub fn render(&self, frame: &mut Frame, area: Rect) {
        if !self.visible {
            return;
        }

        // 创建居中对话框
        let dialog_area = centered_rect(60, 40, area);

        // 清空背景
        frame.render_widget(Clear, dialog_area);

        // 分割区域：上方消息，下方按钮
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .constraints(
                [
                    Constraint::Min(3),
                    Constraint::Length(3),
                ]
                .as_ref(),
            )
            .split(dialog_area);

        // 渲染消息
        let message_line = Line::from(vec![
            Span::styled(&self.message, Style::default().fg(Color::White))
        ]);
        
        let message_paragraph = Paragraph::new(Text::from(message_line))
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .border_type(BorderType::Rounded)
                    .border_style(Style::default().fg(Color::Yellow))
                    .title(self.title.as_str()),
            )
            .wrap(Wrap { trim: true })
            .alignment(Alignment::Center);

        frame.render_widget(message_paragraph, chunks[0]);

        // 渲染按钮
        let button_style = if self.confirm_selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::White)
                .bg(Color::DarkGray)
        };

        let cancel_style = if !self.confirm_selected {
            Style::default()
                .fg(Color::Black)
                .bg(Color::White)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::default()
                .fg(Color::White)
                .bg(Color::DarkGray)
        };

        let buttons = Line::from(vec![
            Span::styled(" 确认 ", button_style),
            Span::raw("  "),
            Span::styled(" 取消 ", cancel_style),
            Span::raw(" | "),
            Span::styled("←/→: 选择 | Enter: 确认 | Esc: 取消", Style::default().fg(Color::Gray)),
        ]);

        let button_paragraph = Paragraph::new(buttons)
            .alignment(Alignment::Center);

        frame.render_widget(button_paragraph, chunks[1]);
    }

    /// 处理输入
    pub fn handle_input(&mut self, key: crossterm::event::KeyEvent, app: &mut AppState) -> bool {
        if !self.visible {
            return false;
        }

        match key.code {
            crossterm::event::KeyCode::Left | crossterm::event::KeyCode::Right => {
                // 切换选中按钮
                self.confirm_selected = !self.confirm_selected;
                return true;
            }
            crossterm::event::KeyCode::Enter => {
                // 执行确认操作
                if self.confirm_selected {
                    self.execute_action(app);
                }
                self.hide();
                return true;
            }
            crossterm::event::KeyCode::Esc => {
                // 取消操作
                self.hide();
                return true;
            }
            _ => {}
        }

        true
    }

    /// 执行确认操作
    fn execute_action(&self, app: &mut AppState) {
        if let Some(ref action) = self.action {
            match action {
                ConfirmAction::Quit => {
                    // 退出应用
                    // 这个会在事件循环中处理
                }
                ConfirmAction::DiscardChanges(file_path) => {
                    // 丢弃文件修改
                    if let Some(ref repo) = app.repo {
                        if let Err(e) = crate::git::exec::GitExecutor::new(repo).discard_changes(file_path) {
                            app.add_message(format!("丢弃修改失败: {}", e));
                        } else {
                            app.add_message(format!("已丢弃文件修改: {}", file_path));
                            let _ = app.refresh_status();
                        }
                    }
                }
                ConfirmAction::DeleteBranch(branch_name) => {
                    // 删除分支
                    if let Some(ref repo) = app.repo {
                        if let Err(e) = crate::git::branch::delete_branch(repo, branch_name) {
                            app.add_message(format!("删除分支失败: {}", e));
                        } else {
                            app.add_message(format!("已删除分支: {}", branch_name));
                        }
                    }
                }
                ConfirmAction::DeleteRepo(index) => {
                    // 删除仓库
                    if *index < app.config.repos.len() {
                        app.config.repos.remove(*index);
                        if let Err(e) = app.config.save() {
                            app.add_message(format!("保存配置失败: {}", e));
                        } else {
                            app.add_message(format!("已删除仓库"));
                            
                            // 调整选中索引
                            if app.current_repo_index >= app.config.repos.len() && !app.config.repos.is_empty() {
                                app.current_repo_index = app.config.repos.len() - 1;
                                let _ = app.switch_repo(app.current_repo_index);
                            } else if app.config.repos.is_empty() {
                                app.current_repo_index = 0;
                                app.current_repo_path = None;
                                app.repo = None;
                            }
                        }
                    }
                }
                ConfirmAction::ResetStaging => {
                    // 重置暂存区
                    // 先执行 Git 操作，收集结果消息
                    let result = if let Some(ref repo) = app.repo {
                        // 获取 HEAD 指向的提交
                        if let Ok(head) = repo.head() {
                            if let Some(target) = head.target() {
                                if let Ok(commit) = repo.find_commit(target) {
                                    if let Ok(tree) = commit.tree() {
                                        let mut index = repo.index().unwrap();
                                        if let Err(e) = index.read_tree(&tree) {
                                            Some(Err(format!("重置暂存区失败: {}", e)))
                                        } else if let Err(e) = index.write() {
                                            Some(Err(format!("写入索引失败: {}", e)))
                                        } else {
                                            Some(Ok(()))
                                        }
                                    } else {
                                        None
                                    }
                                } else {
                                    None
                                }
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    } else {
                        None
                    };

                    // 现在所有对 repo 的借用都已经结束，可以安全地借用 app 的可变引用
                    match result {
                        Some(Ok(())) => {
                            app.add_message("已重置暂存区".to_string());
                            let _ = app.refresh_status();
                        }
                        Some(Err(msg)) => {
                            app.add_message(msg);
                        }
                        None => {}
                    }
                }
                ConfirmAction::CleanUntracked => {
                    // 清理未跟踪文件
                    // 这个功能需要调用 git clean
                    // 为了简化，这里只提示用户手动执行
                    app.add_message("请手动执行: git clean -fd".to_string());
                }
            }
        }
    }
}

/// 创建居中矩形
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
