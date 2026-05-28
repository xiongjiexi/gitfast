use crate::app::App;
use crate::utils::LogLevel;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, Paragraph};
use ratatui::Frame;

pub mod branch_panel;
pub mod confirm_dialog;
pub mod input_dialog;
pub mod layout;
pub mod log_panel;
pub mod menus;
pub mod multi_repo;
pub mod pull_panel;
pub mod push_panel;
pub mod status_panel;

pub fn draw_ui(f: &mut Frame, app: &mut App) {
    let chunks = layout::split_main_layout(f.area());
    
    menus::draw_title_bar(f, chunks[0], app);
    menus::draw_menu_bar(f, chunks[1], app);
    
    match app.current_view {
        crate::app::AppView::BranchPanel => {
            branch_panel::draw(f, chunks[2], app);
        }
        crate::app::AppView::LogPanel => {
            log_panel::draw(f, chunks[2], app);
        }
        crate::app::AppView::MultiRepo => {
            multi_repo::draw(f, chunks[2], app);
        }
        crate::app::AppView::PullPanel => {
            pull_panel::draw(f, chunks[2], app);
        }
        crate::app::AppView::PushPanel => {
            push_panel::draw(f, chunks[2], app);
        }
        crate::app::AppView::StatusPanel => {
            status_panel::draw(f, chunks[2], app);
        }
        crate::app::AppView::ConfirmDialog => {
            multi_repo::draw(f, chunks[2], app);
            confirm_dialog::draw(f, f.area(), app);
        }
        crate::app::AppView::InputDialog => {
            multi_repo::draw(f, chunks[2], app);
            input_dialog::draw(f, f.area(), app);
        }
    }
    
    draw_log_area(f, chunks[3], app);
    draw_status_bar(f, chunks[4], app);
}

fn draw_log_area(f: &mut Frame, area: Rect, app: &mut App) {
    let block = Block::default()
        .title(Span::styled(
            " Log ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let log_lines: Vec<ListItem> = app
        .log_buffer
        .iter()
        .map(|entry| {
            let level_span = match entry.level {
                LogLevel::Error => Span::styled(
                    " ERR ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Red)
                        .add_modifier(Modifier::BOLD),
                ),
                LogLevel::Command => Span::styled(
                    " CMD ",
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Green)
                        .add_modifier(Modifier::BOLD),
                ),
                LogLevel::Info => Span::styled(
                    " INFO",
                    Style::default()
                        .fg(Color::Black)
                        .bg(Color::Cyan)
                        .add_modifier(Modifier::BOLD),
                ),
            };

            let ts = Span::styled(
                format!(" {} ", entry.timestamp),
                Style::default().fg(Color::DarkGray),
            );

            let msg_style = match entry.level {
                LogLevel::Error => Style::default().fg(Color::Red),
                LogLevel::Command => Style::default().fg(Color::Green),
                LogLevel::Info => Style::default().fg(Color::Blue),
            };
            let msg = Span::styled(&entry.message, msg_style);

            ListItem::new(Line::from(vec![level_span, ts, msg]))
        })
        .collect();

    if !log_lines.is_empty() {
        app.log_list_state
            .select(Some(log_lines.len().saturating_sub(1)));
    } else {
        app.log_list_state.select(None);
    }

    let list = List::new(log_lines).block(block);
    f.render_stateful_widget(list, area, &mut app.log_list_state);
}

fn draw_status_bar(f: &mut Frame, area: Rect, app: &App) {
    let repo_name = app
        .repo_status
        .as_ref()
        .map(|rs| rs.name.as_str())
        .unwrap_or("No Repository");
    
    let branch_name = app
        .repo_status
        .as_ref()
        .map(|rs| rs.current_branch.as_str())
        .unwrap_or("Unknown");
    
    let status = if app.repo_status.as_ref().map(|rs| rs.is_clean).unwrap_or(false) {
        "Clean"
    } else {
        "Dirty"
    };
    
    let status_color = if status == "Clean" {
        Color::Green
    } else {
        Color::Yellow
    };

    let status_text = Line::from(vec![
        Span::styled(" Repo: ", Style::default().fg(Color::Cyan)),
        Span::styled(repo_name, Style::default().fg(Color::White)),
        Span::raw(" | "),
        Span::styled(" Branch: ", Style::default().fg(Color::Cyan)),
        Span::styled(branch_name, Style::default().fg(Color::White)),
        Span::raw(" | "),
        Span::styled(" Status: ", Style::default().fg(Color::Cyan)),
        Span::styled(status, Style::default().fg(status_color)),
    ]);

    let status_bar = Paragraph::new(status_text).block(Block::default().borders(Borders::TOP));
    f.render_widget(status_bar, area);
}
