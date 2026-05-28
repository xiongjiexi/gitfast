use crate::app::{App, PullActivePanel};
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .split(area);

    draw_header(f, chunks[0], app);

    let main_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(40), Constraint::Percentage(60)])
        .split(chunks[1]);

    draw_local_panel(f, main_chunks[0], app);
    draw_remote_panel(f, main_chunks[1], app);

    draw_help(f, chunks[2], app);
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let repo_name = app
        .current_repo_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    let current_branch = app
        .repo_status
        .as_ref()
        .map(|rs| rs.current_branch.as_str())
        .unwrap_or("unknown");

    let loading_text = if app.pull_is_loading {
        Span::styled(
            " [LOADING...] ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        )
    } else {
        Span::raw("")
    };

    let selected_info = if let (Some(local), Some((remote, remote_branch))) =
        (app.get_selected_local_branch_name(), app.get_selected_remote_branch_name())
    {
        format!(
            " Pull: {}/{} -> {} ",
            remote, remote_branch, local
        )
    } else {
        " Select branches to pull ".to_string()
    };

    let header_text = Line::from(vec![
        Span::styled(
            " Pull ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("{} @ {} ", repo_name, current_branch),
            Style::default().fg(Color::White),
        ),
        Span::styled(selected_info, Style::default().fg(Color::Yellow)),
        loading_text,
    ]);

    let paragraph = Paragraph::new(header_text);
    f.render_widget(paragraph, area);
}

fn draw_local_panel(f: &mut Frame, area: Rect, app: &App) {
    let is_active = app.pull_active_panel == PullActivePanel::Local;
    let border_color = if is_active {
        Color::Cyan
    } else {
        Color::DarkGray
    };

    let block = Block::default()
        .title(Span::styled(
            " Local Branches ",
            Style::default()
                .fg(if is_active { Color::Yellow } else { Color::Gray })
                .add_modifier(if is_active {
                    Modifier::BOLD
                } else {
                    Modifier::default()
                }),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(border_color));

    let mut items = Vec::new();
    let mut state = ListState::default();

    if let Some(branch_list) = &app.branch_list {
        let filtered_branches: Vec<_> = if app.pull_filter_text.is_empty() {
            branch_list.local.iter().collect()
        } else {
            let filter = app.pull_filter_text.to_lowercase();
            branch_list
                .local
                .iter()
                .filter(|b| b.name.to_lowercase().contains(&filter))
                .collect()
        };

        for (i, branch) in filtered_branches.iter().enumerate() {
            let mut spans = Vec::new();

            if branch.is_current {
                spans.push(Span::styled(
                    "● ",
                    Style::default().fg(Color::Green),
                ));
            } else {
                spans.push(Span::raw("  "));
            }

            let branch_style = if i == app.pull_selected_local_index
                && is_active
            {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(&branch.name, branch_style));

            items.push(ListItem::new(Line::from(spans)));
        }
    } else {
        items.push(ListItem::new(Line::from(Span::styled(
            "No branches found",
            Style::default().fg(Color::Red),
        ))));
    }

    if is_active && app.pull_selected_local_index < items.len() && !items.is_empty() {
        state.select(Some(app.pull_selected_local_index));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_remote_panel(f: &mut Frame, area: Rect, app: &App) {
    let inner_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(1)])
        .split(area);

    let is_repo_active = app.pull_active_panel == PullActivePanel::RemoteRepo;
    let repo_border_color = if is_repo_active {
        Color::Cyan
    } else {
        Color::DarkGray
    };

    let block = Block::default()
        .title(Span::styled(
            " Remote Repositories ",
            Style::default()
                .fg(if is_repo_active {
                    Color::Yellow
                } else {
                    Color::Gray
                })
                .add_modifier(if is_repo_active {
                    Modifier::BOLD
                } else {
                    Modifier::default()
                }),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(repo_border_color));

    let mut remote_items = Vec::new();
    let mut remote_state = ListState::default();

    if app.pull_remote_list.is_empty() {
        remote_items.push(ListItem::new(Line::from(Span::styled(
            "No remotes found (press 'f' to fetch)",
            Style::default().fg(Color::DarkGray),
        ))));
    } else {
        for (i, remote) in app.pull_remote_list.iter().enumerate() {
            let style = if i == app.pull_selected_remote_index && is_repo_active {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(if is_repo_active {
                    Color::White
                } else {
                    Color::Gray
                })
            };
            remote_items.push(ListItem::new(Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(remote, style),
            ])));
        }
    }

    if !app.pull_remote_list.is_empty() {
        remote_state.select(Some(app.pull_selected_remote_index));
    }

    let remote_list = List::new(remote_items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(remote_list, inner_chunks[0], &mut remote_state);

    let is_branch_active = app.pull_active_panel == PullActivePanel::RemoteBranch;
    let branch_border_color = if is_branch_active {
        Color::Cyan
    } else {
        Color::DarkGray
    };

    let branch_block = Block::default()
        .title(Span::styled(
            " Remote Branches ",
            Style::default()
                .fg(if is_branch_active {
                    Color::Yellow
                } else {
                    Color::Gray
                })
                .add_modifier(if is_branch_active {
                    Modifier::BOLD
                } else {
                    Modifier::default()
                }),
        ))
        .borders(Borders::ALL)
        .border_style(Style::default().fg(branch_border_color));

    let mut branch_items = Vec::new();
    let mut branch_state = ListState::default();

    if app.pull_remote_list.is_empty() {
        branch_items.push(ListItem::new(Line::from(Span::styled(
            "No remote data available",
            Style::default().fg(Color::DarkGray),
        ))));
    } else if app.pull_remote_branches.is_empty() {
        branch_items.push(ListItem::new(Line::from(Span::styled(
            "No branches for selected remote",
            Style::default().fg(Color::DarkGray),
        ))));
    } else {
        let filtered: Vec<_> = if app.pull_filter_text.is_empty() {
            app.pull_remote_branches.iter().collect()
        } else {
            let filter = app.pull_filter_text.to_lowercase();
            app.pull_remote_branches
                .iter()
                .filter(|b| b.to_lowercase().contains(&filter))
                .collect()
        };

        for (i, branch) in filtered.iter().enumerate() {
            let branch_style = if i == app.pull_selected_remote_branch_index
                && is_branch_active
            {
                Style::default()
                    .fg(Color::Yellow)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(if is_branch_active {
                    Color::White
                } else {
                    Color::Gray
                })
            };

            branch_items.push(ListItem::new(Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(*branch, branch_style),
            ])));
        }

        if is_branch_active
            && app.pull_selected_remote_branch_index < branch_items.len()
        {
            branch_state.select(Some(app.pull_selected_remote_branch_index));
        }
    }

    let branch_list = List::new(branch_items)
        .block(branch_block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(branch_list, inner_chunks[1], &mut branch_state);
}

fn draw_help(f: &mut Frame, area: Rect, app: &App) {
    let active_panel_text = match app.pull_active_panel {
        PullActivePanel::Local => "Local",
        PullActivePanel::RemoteRepo => "Remote Repo",
        PullActivePanel::RemoteBranch => "Remote Branch",
    };

    let mut spans = vec![
        Span::styled(" [Tab] Switch Panel ", Style::default().fg(Color::Gray)),
        Span::styled(
            format!("[Active: {}] ", active_panel_text),
            Style::default().fg(Color::Yellow),
        ),
        Span::styled(" [j/k↑↓] Navigate ", Style::default().fg(Color::Gray)),
        Span::styled(" [h/l] Switch Remote ", Style::default().fg(Color::Gray)),
        Span::styled(" [Enter] Pull ", Style::default().fg(Color::Green)),
        Span::styled(" [f] Fetch Remotes ", Style::default().fg(Color::Blue)),
        Span::styled(" [/] Filter ", Style::default().fg(Color::Gray)),
    ];

    if !app.pull_filter_text.is_empty() {
        spans.push(Span::styled(
            format!(" Filter: '{}'", app.pull_filter_text),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ));
    }

    if app.pull_is_loading {
        spans.push(Span::styled(
            " [Processing...] ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let help_text = Line::from(spans);
    let help = Block::default().borders(Borders::TOP);
    let paragraph = Paragraph::new(help_text).block(help);
    f.render_widget(paragraph, area);
}