use crate::app::{App, AppView};
use crate::git::exec;
use anyhow::Result;
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub async fn handle_events(app: &mut App) -> Result<bool> {
    if event::poll(Duration::from_millis(100))? {
        if let Event::Key(key) = event::read()? {
            return handle_key_event(app, key).await;
        }
    }
    Ok(false)
}

async fn handle_key_event(app: &mut App, key: KeyEvent) -> Result<bool> {
    match app.current_view {
        AppView::ConfirmDialog => {
            return handle_confirm_dialog_keys(app, key);
        }
        AppView::InputDialog => {
            return handle_input_dialog_keys(app, key);
        }
        _ => {}
    }

    match (key.code, key.modifiers) {
        (KeyCode::Char('q'), KeyModifiers::NONE) => {
            app.quit();
            return Ok(true);
        }
        (KeyCode::Char('1'), KeyModifiers::NONE) => {
            app.current_view = AppView::BranchPanel;
        }
        (KeyCode::Char('2'), KeyModifiers::NONE) => {
            app.current_view = AppView::PullPanel;
            if app.pull_remote_list.is_empty() {
                app.refresh_pull_remotes();
            }
        }
        (KeyCode::Char('3'), KeyModifiers::NONE) => {
            app.current_view = AppView::PushPanel;
        }
        (KeyCode::Char('4'), KeyModifiers::NONE) => {
            app.current_view = AppView::LogPanel;
        }
        (KeyCode::Char('5'), KeyModifiers::NONE) => {
            app.current_view = AppView::StatusPanel;
        }
        (KeyCode::Char('6'), KeyModifiers::NONE) => {
            app.current_view = AppView::MultiRepo;
        }
        (KeyCode::Char('r'), KeyModifiers::NONE) => {
            app.refresh_current_repo()?;
            app.refresh_repo_statuses();
        }
        (KeyCode::Tab, KeyModifiers::NONE) => {
            if app.current_view == AppView::BranchPanel {
                app.show_remote_branches = !app.show_remote_branches;
                app.selected_branch_index = 0;
            }
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            app.current_view = AppView::BranchPanel;
        }
        _ => {
            handle_view_specific_keys(app, key).await?;
        }
    }

    Ok(false)
}

fn handle_confirm_dialog_keys(app: &mut App, key: KeyEvent) -> Result<bool> {
    match (key.code, key.modifiers) {
        (KeyCode::Enter, KeyModifiers::NONE) => {
            app.confirm()?;
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            app.cancel_confirm();
        }
        _ => {}
    }
    Ok(false)
}

fn handle_input_dialog_keys(app: &mut App, key: KeyEvent) -> Result<bool> {
    match (key.code, key.modifiers) {
        (KeyCode::Enter, KeyModifiers::NONE) => {
            app.submit_input()?;
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            app.cancel_input();
        }
        (KeyCode::Backspace, KeyModifiers::NONE) => {
            app.pop_input_char();
        }
        (KeyCode::Char(c), KeyModifiers::NONE) => {
            app.push_input_char(c);
        }
        _ => {}
    }
    Ok(false)
}

async fn handle_view_specific_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match app.current_view {
        AppView::BranchPanel => {
            handle_branch_panel_keys(app, key).await?;
        }
        AppView::LogPanel => {
            handle_log_panel_keys(app, key)?;
        }
        AppView::MultiRepo => {
            handle_multi_repo_keys(app, key)?;
        }
        AppView::StatusPanel => {
            handle_status_panel_keys(app, key)?;
        }
        AppView::PullPanel => {
            handle_pull_panel_keys(app, key).await?;
        }
        _ => {}
    }
    Ok(())
}

async fn handle_branch_panel_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    match (key.code, key.modifiers) {
        (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
            let count = app.get_branch_count();
            if count > 0 && app.selected_branch_index < count - 1 {
                app.selected_branch_index += 1;
            }
        }
        (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => {
            if app.selected_branch_index > 0 {
                app.selected_branch_index -= 1;
            }
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            if let Some(branch_name) = app.get_selected_branch() {
                let repo_path = app.current_repo_path.to_str().unwrap();
                
                app.log_buffer.push_command(&format!("git checkout {}", branch_name));

                match exec::execute_git_command(repo_path, &["checkout", &branch_name], None).await {
                    Ok((stdout, stderr, exit_code)) => {
                        for line in stdout {
                            app.log_buffer.push_info(line);
                        }
                        for line in stderr {
                            if exit_code != 0 {
                                app.log_buffer.push_error(line);
                            } else {
                                app.log_buffer.push_info(line);
                            }
                        }
                        if exit_code != 0 {
                            app.log_buffer.push_error(format!(
                                "checkout failed with exit code: {}",
                                exit_code
                            ));
                        }
                    }
                    Err(e) => {
                        app.log_buffer.push_error(format!(
                            "checkout error: {}",
                            e
                        ));
                    }
                }
                
                if let Err(e) = app.refresh_current_repo() {
                    app.log_buffer.push_error(format!("refresh error: {}", e));
                }
                app.selected_branch_index = 0;
            }
        }
        (KeyCode::Char('n'), KeyModifiers::NONE) => {
            app.show_input_dialog(
                "New Branch Name".to_string(),
                "Please enter new branch name:".to_string(),
                Box::new(move |app: &mut App, branch_name: &str| -> Result<()> {
                    let repo_path = app.current_repo_path.to_str().unwrap();
                    let branch_name = branch_name.to_string();
                    if branch_name.is_empty() {
                        app.log_buffer.push_error("branch name cannot be empty".to_string());
                        return Ok(());
                    }
                    app.log_buffer.push_command(&format!("git branch {}", branch_name));
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            match exec::execute_git_command(
                                repo_path,
                                &["branch", &branch_name],
                                None,
                            )
                            .await
                            {
                                Ok((stdout, stderr, exit_code)) => {
                                    for line in stdout {
                                        app.log_buffer.push_info(line);
                                    }
                                    for line in stderr {
                                        if exit_code != 0 {
                                            app.log_buffer.push_error(line);
                                        } else {
                                            app.log_buffer.push_info(line);
                                        }
                                    }
                                    if exit_code != 0 {
                                        app.log_buffer.push_error(format!(
                                            "branch creation failed with exit code: {}",
                                            exit_code
                                        ));
                                    }
                                }
                                Err(e) => {
                                    app.log_buffer.push_error(format!(
                                        "branch creation error: {}",
                                        e
                                    ));
                                }
                            }
                        });
                    });
                    if let Err(e) = app.refresh_current_repo() {
                        app.log_buffer.push_error(format!("refresh error: {}", e));
                    }
                    Ok(())
                }),
            );
        }
        (KeyCode::Char('d'), KeyModifiers::NONE) => {
            if let Some(branch_name) = app.get_selected_branch() {
                let is_current = if let Some(bl) = &app.branch_list {
                    bl.local.iter().any(|b| b.name == branch_name && b.is_current)
                } else {
                    false
                };
                
                if !is_current {
                    let message = format!("Are you sure you want to delete branch '{}'?", branch_name);
                    let branch_name_clone = branch_name.clone();
                    
                    app.show_confirm(
                        message,
                        Box::new(move |app: &mut App| -> Result<()> {
                            let repo_path = app.current_repo_path.to_str().unwrap();
                            app.log_buffer.push_command(&format!("git branch -d {}", branch_name_clone));
                            tokio::task::block_in_place(|| {
                                tokio::runtime::Handle::current().block_on(async {
                                    match exec::execute_git_command(
                                        repo_path,
                                        &["branch", "-d", &branch_name_clone],
                                        None,
                                    )
                                    .await
                                    {
                                        Ok((stdout, stderr, exit_code)) => {
                                            for line in stdout {
                                                app.log_buffer.push_info(line);
                                            }
                                            for line in stderr {
                                                if exit_code != 0 {
                                                    app.log_buffer.push_error(line);
                                                } else {
                                                    app.log_buffer.push_info(line);
                                                }
                                            }
                                            if exit_code != 0 {
                                                app.log_buffer.push_error(format!(
                                                    "branch delete failed with exit code: {}",
                                                    exit_code
                                                ));
                                            }
                                        }
                                        Err(e) => {
                                            app.log_buffer.push_error(format!(
                                                "branch delete error: {}",
                                                e
                                            ));
                                        }
                                    }
                                });
                            });
                            if let Err(e) = app.refresh_current_repo() {
                                app.log_buffer.push_error(format!("refresh error: {}", e));
                            }
                            Ok(())
                        }),
                    );
                }
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_log_panel_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    let commit_count = app.commit_list.as_ref().map(|cl| cl.commits.len()).unwrap_or(0);
    
    match (key.code, key.modifiers) {
        (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
            if commit_count > 0 && app.selected_commit_index < commit_count - 1 {
                app.selected_commit_index += 1;
            }
        }
        (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => {
            if app.selected_commit_index > 0 {
                app.selected_commit_index -= 1;
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_multi_repo_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    let repo_count = app.repo_statuses.len();

    match (key.code, key.modifiers) {
        (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
            if repo_count > 0 && app.selected_repo_index < repo_count - 1 {
                app.selected_repo_index += 1;
            }
        }
        (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => {
            if app.selected_repo_index > 0 {
                app.selected_repo_index -= 1;
            }
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            if app.selected_repo_index < repo_count {
                let path = app.repo_statuses[app.selected_repo_index].path.clone();
                app.switch_repository(&path)?;
            }
        }
        (KeyCode::Char('a'), KeyModifiers::NONE) => {
            app.show_input_dialog(
                "Add Repository".to_string(),
                "Enter repository path:".to_string(),
                Box::new(|app: &mut App, path: &str| -> Result<()> {
                    app.add_repository(path)
                }),
            );
        }
        (KeyCode::Char('d'), KeyModifiers::NONE) => {
            if app.selected_repo_index < repo_count {
                let path = app.repo_statuses[app.selected_repo_index].path.clone();
                let name = app.repo_statuses[app.selected_repo_index].name.clone();
                let message = format!(
                    "Are you sure you want to remove '{}' from the list?",
                    name
                );

                app.show_confirm(
                    message,
                    Box::new(move |app: &mut App| -> Result<()> {
                        app.remove_repository(&path)?;
                        if app.selected_repo_index > 0 {
                            app.selected_repo_index -= 1;
                        }
                        Ok(())
                    }),
                );
            }
        }
        _ => {}
    }
    Ok(())
}

fn handle_status_panel_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    use crate::app::StatusViewMode;
    use crate::app::StatusSort;

    let file_count = app.get_status_files().len();

    match (key.code, key.modifiers) {
        (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
            if file_count > 0 && app.status_selected_index < file_count - 1 {
                app.status_selected_index += 1;
            }
        }
        (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => {
            if app.status_selected_index > 0 {
                app.status_selected_index -= 1;
            }
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            let selected_file = app.get_selected_status_file().map(|f| f.path().to_string());
            if let Some(file_path) = selected_file {
                let is_staged = app
                    .repo_status
                    .as_ref()
                    .map(|s| s.staged_files.iter().any(|f| f.path() == file_path))
                    .unwrap_or(false);

                let repo_path = app.current_repo_path.to_str().unwrap().to_string();

                if is_staged {
                    app.log_buffer
                        .push_command(&format!("git reset HEAD {}", file_path));
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            match exec::execute_git_command(
                                &repo_path,
                                &["reset", "HEAD", &file_path],
                                None,
                            )
                            .await
                            {
                                Ok((stdout, stderr, _exit_code)) => {
                                    for line in stdout {
                                        app.log_buffer.push_info(line);
                                    }
                                    for line in stderr {
                                        app.log_buffer
                                            .push_info(format!("Unstaged {}: {}", file_path, line));
                                    }
                                }
                                Err(e) => {
                                    app.log_buffer.push_error(format!(
                                        "Reset error: {}",
                                        e
                                    ));
                                }
                            }
                        });
                    });
                } else {
                    app.log_buffer
                        .push_command(&format!("git add {}", file_path));
                    tokio::task::block_in_place(|| {
                        tokio::runtime::Handle::current().block_on(async {
                            match exec::execute_git_command(
                                &repo_path,
                                &["add", &file_path],
                                None,
                            )
                            .await
                            {
                                Ok((stdout, stderr, _exit_code)) => {
                                    for line in stdout {
                                        app.log_buffer.push_info(line);
                                    }
                                    for line in stderr {
                                        app.log_buffer
                                            .push_info(format!("Staged {}: {}", file_path, line));
                                    }
                                }
                                Err(e) => {
                                    app.log_buffer.push_error(format!("Add error: {}", e));
                                }
                            }
                        });
                    });
                }

                let _ = app.refresh_current_repo();
                if app.status_selected_index >= app.get_status_files().len()
                    && app.status_selected_index > 0
                {
                    app.status_selected_index -= 1;
                }
            }
        }
        (KeyCode::Tab, KeyModifiers::NONE) => {
            app.status_view_mode = match app.status_view_mode {
                StatusViewMode::All => StatusViewMode::Staged,
                StatusViewMode::Staged => StatusViewMode::Unstaged,
                StatusViewMode::Unstaged => StatusViewMode::Untracked,
                StatusViewMode::Untracked => StatusViewMode::All,
            };
            app.status_selected_index = 0;
        }
        (KeyCode::Char('t'), KeyModifiers::NONE) => {
            app.status_show_hierarchy = !app.status_show_hierarchy;
            app.status_selected_index = 0;
        }
        (KeyCode::Char('s'), KeyModifiers::NONE) => {
            app.status_sort_by = match app.status_sort_by {
                StatusSort::Name => StatusSort::Type,
                StatusSort::Type => StatusSort::Name,
            };
        }
        (KeyCode::Char('/'), KeyModifiers::NONE) => {
            let previous_view = app.current_view;
            app.show_input_dialog(
                "Filter Files".to_string(),
                "Enter filter text:".to_string(),
                Box::new(move |app: &mut App, text: &str| -> Result<()> {
                    app.status_filter_text = text.to_string();
                    app.status_selected_index = 0;
                    app.current_view = previous_view;
                    Ok(())
                }),
            );
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            if !app.status_filter_text.is_empty() {
                app.status_filter_text.clear();
                app.status_selected_index = 0;
            } else {
                app.current_view = AppView::BranchPanel;
            }
        }
        _ => {}
    }
    Ok(())
}

async fn handle_pull_panel_keys(app: &mut App, key: KeyEvent) -> Result<()> {
    use crate::app::PullActivePanel;

    match (key.code, key.modifiers) {
        (KeyCode::Tab, KeyModifiers::NONE) => {
            app.pull_active_panel = match app.pull_active_panel {
                PullActivePanel::Local => PullActivePanel::RemoteRepo,
                PullActivePanel::RemoteRepo => PullActivePanel::RemoteBranch,
                PullActivePanel::RemoteBranch => PullActivePanel::Local,
            };
        }
        (KeyCode::Down | KeyCode::Char('j'), KeyModifiers::NONE) => {
            match app.pull_active_panel {
                PullActivePanel::Local => {
                    let count = app.branch_list.as_ref().map(|bl| bl.local.len()).unwrap_or(0);
                    if count > 0 && app.pull_selected_local_index < count - 1 {
                        app.pull_selected_local_index += 1;
                    }
                }
                PullActivePanel::RemoteRepo => {
                    let remote_count = app.pull_remote_list.len();
                    if remote_count > 0
                        && app.pull_selected_remote_index < remote_count - 1
                    {
                        app.pull_selected_remote_index += 1;
                        app.pull_selected_remote_branch_index = 0;
                        app.refresh_pull_remote_branches();
                    }
                }
                PullActivePanel::RemoteBranch => {
                    let remote_count = app.pull_remote_branches.len();
                    if remote_count > 0
                        && app.pull_selected_remote_branch_index < remote_count - 1
                    {
                        app.pull_selected_remote_branch_index += 1;
                    }
                }
            }
        }
        (KeyCode::Up | KeyCode::Char('k'), KeyModifiers::NONE) => {
            match app.pull_active_panel {
                PullActivePanel::Local => {
                    if app.pull_selected_local_index > 0 {
                        app.pull_selected_local_index -= 1;
                    }
                }
                PullActivePanel::RemoteRepo => {
                    if app.pull_selected_remote_index > 0 {
                        app.pull_selected_remote_index -= 1;
                        app.pull_selected_remote_branch_index = 0;
                        app.refresh_pull_remote_branches();
                    }
                }
                PullActivePanel::RemoteBranch => {
                    if app.pull_selected_remote_branch_index > 0 {
                        app.pull_selected_remote_branch_index -= 1;
                    }
                }
            }
        }
        (KeyCode::Left | KeyCode::Char('h'), KeyModifiers::NONE) => {
            if app.pull_active_panel == PullActivePanel::RemoteRepo
                || app.pull_active_panel == PullActivePanel::RemoteBranch
            {
                let remote_count = app.pull_remote_list.len();
                if remote_count > 0 && app.pull_selected_remote_index < remote_count - 1 {
                    app.pull_selected_remote_index += 1;
                    app.pull_selected_remote_branch_index = 0;
                    app.refresh_pull_remote_branches();
                }
            }
        }
        (KeyCode::Right | KeyCode::Char('l'), KeyModifiers::NONE) => {
            if app.pull_active_panel == PullActivePanel::RemoteRepo
                || app.pull_active_panel == PullActivePanel::RemoteBranch
            {
                if app.pull_selected_remote_index > 0 {
                    app.pull_selected_remote_index -= 1;
                    app.pull_selected_remote_branch_index = 0;
                    app.refresh_pull_remote_branches();
                }
            }
        }
        (KeyCode::Char('/'), KeyModifiers::NONE) => {
            let previous_view = app.current_view;
            app.show_input_dialog(
                "Filter Branches".to_string(),
                "Enter filter text:".to_string(),
                Box::new(move |app: &mut App, text: &str| -> Result<()> {
                    app.pull_filter_text = text.to_string();
                    app.current_view = previous_view;
                    Ok(())
                }),
            );
        }
        (KeyCode::Char('f'), KeyModifiers::NONE) => {
            let repo_path = app.current_repo_path.to_str().unwrap().to_string();
            app.pull_is_loading = true;
            app.log_buffer.push_command("git fetch --all");

            match exec::execute_git_command(&repo_path, &["fetch", "--all"], None).await {
                Ok((stdout, stderr, exit_code)) => {
                    for line in stdout {
                        app.log_buffer.push_info(line);
                    }
                    for line in stderr {
                        if exit_code != 0 {
                            app.log_buffer.push_error(line);
                        } else {
                            app.log_buffer.push_info(line);
                        }
                    }
                    if exit_code == 0 {
                        app.log_buffer.push_info("Fetch completed successfully".to_string());
                    }
                }
                Err(e) => {
                    app.log_buffer
                        .push_error(format!("Fetch error: {}", e));
                }
            }

            app.pull_is_loading = false;
            let _ = app.refresh_current_repo();
            app.refresh_pull_remotes();
        }
        (KeyCode::Enter, KeyModifiers::NONE) => {
            if let (Some(local_branch), Some((remote, remote_branch))) =
                (app.get_selected_local_branch_name(), app.get_selected_remote_branch_name())
            {
                let repo_path = app.current_repo_path.to_str().unwrap().to_string();
                app.log_buffer.push_command(&format!(
                    "git pull {} {}",
                    remote, remote_branch
                ));

                app.pull_is_loading = true;

                match exec::execute_git_command(
                    &repo_path,
                    &["pull", remote.as_str(), remote_branch.as_str()],
                    None,
                )
                .await
                {
                    Ok((stdout, stderr, exit_code)) => {
                        for line in stdout {
                            app.log_buffer.push_info(line);
                        }
                        for line in stderr {
                            if exit_code != 0 {
                                app.log_buffer.push_error(line);
                            } else {
                                app.log_buffer.push_info(line);
                            }
                        }
                        if exit_code == 0 {
                            app.log_buffer.push_info(format!(
                                "Pull {} {} -> {} completed successfully",
                                remote, remote_branch, local_branch
                            ));
                        } else {
                            app.log_buffer.push_error(format!(
                                "Pull failed with exit code: {}",
                                exit_code
                            ));
                        }
                    }
                    Err(e) => {
                        app.log_buffer
                            .push_error(format!("Pull error: {}", e));
                    }
                }

                app.pull_is_loading = false;
                let _ = app.refresh_current_repo();
                app.refresh_pull_remotes();
            }
        }
        (KeyCode::Esc, KeyModifiers::NONE) => {
            if !app.pull_filter_text.is_empty() {
                app.pull_filter_text.clear();
            } else {
                app.current_view = AppView::BranchPanel;
            }
        }
        _ => {}
    }
    Ok(())
}
