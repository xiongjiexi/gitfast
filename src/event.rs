use crate::app::{AppState, InputMode};
use anyhow::{Context, Result};
use crossterm::{
    event::{self, Event, KeyCode, KeyEvent, KeyModifiers},
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    layout::Rect,
    Terminal,
};
use std::io::{self, Stdout};
use std::time::Duration;

/// 运行事件循环
pub fn run_event_loop(
    terminal: &mut Terminal<ratatui::backend::CrosstermBackend<Stdout>>,
    app: &mut AppState,
) -> Result<()> {
    // 初始化面板状态
    let mut branch_panel = crate::ui::branch_panel::BranchPanel::new();
    let mut pull_push_panel = crate::ui::pull_push_panel::PullPushPanel::new();
    let mut log_panel = crate::ui::log_panel::LogPanel::new();
    let mut repos_panel = crate::ui::repos_panel::ReposPanel::new();
    let mut confirm_dialog = crate::ui::confirmation::ConfirmDialog::new();

    // 刷新分支列表
    if let Some(ref repo) = app.repo {
        let _ = branch_panel.refresh(repo);
    }

    // 主事件循环
    loop {
        // 渲染 UI - 使用闭包避免借用问题
        let app_ref = &*app;
        let branch_panel_ref = &branch_panel;
        let pull_push_panel_ref = &pull_push_panel;
        let log_panel_ref = &log_panel;
        let repos_panel_ref = &repos_panel;
        let confirm_dialog_ref = &confirm_dialog;

        terminal.draw(|f| {
            ui_render(
                f,
                app_ref,
                branch_panel_ref,
                pull_push_panel_ref,
                log_panel_ref,
                repos_panel_ref,
                confirm_dialog_ref,
            );
        })?;

        // 处理事件
        if crossterm::event::poll(Duration::from_millis(100))? {
            match event::read()? {
                Event::Key(key_event) => {
                    // 如果确认对话框可见，优先处理
                    if confirm_dialog.visible {
                        if confirm_dialog.handle_input(key_event, app) {
                            continue;
                        }
                    }

                    // 根据当前输入模式处理按键
                    match app.input_mode {
                        InputMode::Normal => {
                            if handle_normal_mode(
                                key_event,
                                app,
                                &mut branch_panel,
                                &mut pull_push_panel,
                                &mut log_panel,
                                &mut repos_panel,
                                &mut confirm_dialog,
                            )? {
                                // 处理成功
                            }
                        }
                        InputMode::Editing => {
                            if handle_editing_mode(key_event, app)? {
                                // 处理成功
                            }
                        }
                        InputMode::Confirm => {
                            if handle_confirm_mode(key_event, app)? {
                                // 处理成功
                            }
                        }
                    }
                }
                Event::Resize(_, _) => {
                    // 终端大小改变，重新渲染
                }
                _ => {}
            }
        }
    }
}

/// 处理普通模式的按键
fn handle_normal_mode(
    key_event: KeyEvent,
    app: &mut AppState,
    branch_panel: &mut crate::ui::branch_panel::BranchPanel,
    pull_push_panel: &mut crate::ui::pull_push_panel::PullPushPanel,
    log_panel: &mut crate::ui::log_panel::LogPanel,
    repos_panel: &mut crate::ui::repos_panel::ReposPanel,
    confirm_dialog: &mut crate::ui::confirmation::ConfirmDialog,
) -> Result<bool> {
    // 全局快捷键
    match key_event.code {
        KeyCode::Char('q') | KeyCode::Char('Q') => {
            if key_event.modifiers.contains(KeyModifiers::CONTROL) {
                // Ctrl+Q 退出
                return Ok(false); // 退出事件循环
            }
        }
        KeyCode::Char('?') => {
            // 切换帮助显示
            app.show_help = !app.show_help;
            return Ok(true);
        }
        KeyCode::F(1) => {
            // 切换帮助显示
            app.show_help = !app.show_help;
            return Ok(true);
        }
        KeyCode::F(2) => {
            // 切换分支面板显示
            app.show_branch_panel = !app.show_branch_panel;
            return Ok(true);
        }
        KeyCode::F(3) => {
            // 切换 Pull/Push 面板显示
            app.show_pull_push_panel = !app.show_pull_push_panel;
            return Ok(true);
        }
        KeyCode::F(4) => {
            // 切换 Log 面板显示
            app.show_log_panel = !app.show_log_panel;
            if app.show_log_panel {
                // 刷新 Log 面板
                if let Some(ref repo_path) = app.current_repo_path {
                    let _ = log_panel.refresh(repo_path);
                }
            }
            return Ok(true);
        }
        KeyCode::Tab => {
            // 切换到下一个仓库
            let _ = app.next_repo();
            // 刷新分支列表
            if let Some(ref repo) = app.repo {
                let _ = branch_panel.refresh(repo);
            }
            return Ok(true);
        }
        KeyCode::BackTab => {
            // 切换到上一个仓库
            let _ = app.prev_repo();
            // 刷新分支列表
            if let Some(ref repo) = app.repo {
                let _ = branch_panel.refresh(repo);
            }
            return Ok(true);
        }
        _ => {}
    }

    // 如果帮助面板显示，按 Esc 或 ? 关闭
    if app.show_help {
        match key_event.code {
            KeyCode::Esc | KeyCode::Char('?') => {
                app.show_help = false;
                return Ok(true);
            }
            _ => return Ok(true), // 帮助面板显示时，其他按键不处理
        }
    }

    // 根据当前显示的面板处理按键
    if app.show_branch_panel && branch_panel.handle_input(key_event, app)? {
        return Ok(true);
    }

    if app.show_pull_push_panel && pull_push_panel.handle_input(key_event, app)? {
        return Ok(true);
    }

    if app.show_log_panel && log_panel.handle_input(key_event, app)? {
        return Ok(true);
    }

    if app.show_repos_panel && repos_panel.handle_input(key_event, app)? {
        return Ok(true);
    }

    // 如果没有面板显示，处理全局按键
    match key_event.code {
        KeyCode::Char('b') => {
            // 显示分支面板
            app.show_branch_panel = true;
            if let Some(ref repo) = app.repo {
                let _ = branch_panel.refresh(repo);
            }
            return Ok(true);
        }
        KeyCode::Char('p') => {
            // 显示 Pull/Push 面板
            app.show_pull_push_panel = true;
            return Ok(true);
        }
        KeyCode::Char('l') => {
            // 显示 Log 面板
            app.show_log_panel = true;
            if let Some(ref repo_path) = app.current_repo_path {
                let _ = log_panel.refresh(repo_path);
            }
            return Ok(true);
        }
        KeyCode::Char('r') => {
            // 显示仓库面板
            app.show_repos_panel = true;
            return Ok(true);
        }
        KeyCode::Esc => {
            // 关闭所有面板
            app.show_branch_panel = false;
            app.show_pull_push_panel = false;
            app.show_log_panel = false;
            app.show_repos_panel = false;
            return Ok(true);
        }
        _ => {}
    }

    Ok(true)
}

/// 处理编辑模式的按键
fn handle_editing_mode(key_event: KeyEvent, app: &mut AppState) -> Result<bool> {
    match key_event.code {
        KeyCode::Enter => {
            // 确认输入
            app.input_mode = InputMode::Normal;
            // 这里可以处理输入内容，比如执行命令
            if !app.input_buffer.is_empty() {
                app.add_message(format!("执行: {}", app.input_buffer));
                app.input_buffer.clear();
            }
            return Ok(true);
        }
        KeyCode::Esc => {
            // 取消编辑
            app.input_mode = InputMode::Normal;
            app.input_buffer.clear();
            return Ok(true);
        }
        KeyCode::Char(c) => {
            // 输入字符
            app.input_buffer.push(c);
            return Ok(true);
        }
        KeyCode::Backspace => {
            // 删除字符
            app.input_buffer.pop();
            return Ok(true);
        }
        _ => {}
    }

    Ok(false)
}

/// 处理确认模式的按键
fn handle_confirm_mode(key_event: KeyEvent, app: &mut AppState) -> Result<bool> {
    match key_event.code {
        KeyCode::Char('y') | KeyCode::Char('Y') => {
            // 确认
            app.input_mode = InputMode::Normal;
            app.add_message("操作已确认".to_string());
            return Ok(true);
        }
        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
            // 取消
            app.input_mode = InputMode::Normal;
            app.add_message("操作已取消".to_string());
            return Ok(true);
        }
        _ => {}
    }

    Ok(false)
}

/// UI 渲染函数
fn ui_render(
    frame: &mut ratatui::Frame,
    app: &AppState,
    branch_panel: &crate::ui::branch_panel::BranchPanel,
    pull_push_panel: &crate::ui::pull_push_panel::PullPushPanel,
    log_panel: &crate::ui::log_panel::LogPanel,
    repos_panel: &crate::ui::repos_panel::ReposPanel,
    confirm_dialog: &crate::ui::confirmation::ConfirmDialog,
) {
    let layout = crate::ui::layout::calculate_layout(frame);

    // 渲染菜单栏
    crate::ui::layout::render_menu_bar(frame, layout.menu_bar);

    // 渲染左侧面板
    if app.show_repos_panel {
        // 显示仓库面板
        repos_panel.render(frame, layout.left_panel, app);
    } else if app.show_branch_panel {
        // 显示分支面板
        branch_panel.render(frame, layout.left_panel, app);
    } else {
        // 默认显示仓库列表
        let repo_names = app.config.repo_names();
        crate::ui::menus::render_repo_list(
            frame,
            layout.left_panel,
            &repo_names,
            Some(app.current_repo_index),
        );
    }

    // 渲染右侧面板
    if app.show_log_panel {
        // 显示 Log 面板
        log_panel.render(frame, layout.right_panel, app);
    } else if app.show_pull_push_panel {
        // 显示 Pull/Push 面板
        pull_push_panel.render(frame, layout.right_panel, app);
    } else {
        // 默认显示文件状态
        // 这里需要从 AppState 获取 GitStatus
        // 为简化，先显示空状态
        let status = crate::git::status::GitStatus::default();
        crate::ui::menus::render_file_status(
            frame,
            layout.right_panel,
            &status,
            None,
        );
    }

    // 渲染状态栏
    let status_count = if let Some(ref repo) = app.repo {
        // 获取状态数量
        0 // 简化，实际需要调用 git::status::get_status
    } else {
        0
    };
    
    crate::ui::layout::render_status_bar(
        frame,
        layout.status_bar,
        &app.current_repo_name(),
        app.current_branch.as_deref(),
        status_count,
    );

    // 渲染消息栏
    crate::ui::layout::render_message_bar(frame, layout.message_bar, &app.messages);

    // 渲染输入框
    if app.input_mode == InputMode::Editing {
        crate::ui::layout::render_input_bar(
            frame,
            layout.input_bar,
            &app.input_buffer,
            "输入",
        );
    }

    // 渲染帮助对话框
    if app.show_help {
        crate::ui::layout::render_help_dialog(frame);
    }

    // 渲染确认对话框
    confirm_dialog.render(frame, frame.area());
}
