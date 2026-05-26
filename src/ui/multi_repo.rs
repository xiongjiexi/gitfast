use crate::app::App;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(1)].as_ref())
        .split(area);

    let list_area = chunks[0];
    let help_area = chunks[1];

    let block = Block::default()
        .title(Span::styled(
            " Repositories ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let mut items = Vec::new();
    let mut state = ListState::default();

    for (i, repo) in app.repo_statuses.iter().enumerate() {
        let is_current = repo.path == app.current_repo_path.to_str().unwrap();

        let mut spans = Vec::new();

        if is_current {
            spans.push(Span::styled(
                "● ",
                Style::default().fg(Color::Green),
            ));
        } else {
            spans.push(Span::raw("  "));
        }

        let repo_style = if i == app.selected_repo_index {
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
        } else {
            Style::default().fg(Color::White)
        };
        spans.push(Span::styled(format!("{} ", repo.name), repo_style));

        spans.push(Span::styled(
            format!("[{}] ", repo.current_branch),
            Style::default().fg(Color::Blue),
        ));

        let status_color = if repo.is_clean { Color::Green } else { Color::Yellow };
        spans.push(Span::styled(
            format!("{} ", if repo.is_clean { "Clean" } else { "Dirty" }),
            Style::default().fg(status_color),
        ));

        if repo.ahead > 0 || repo.behind > 0 {
            spans.push(Span::styled(
                format!("↑{} ↓{}", repo.ahead, repo.behind),
                Style::default().fg(Color::Magenta),
            ));
        }

        items.push(ListItem::new(Line::from(spans)));
    }

    if items.is_empty() {
        items.push(ListItem::new(Line::from(Span::styled(
            "No repositories configured",
            Style::default().fg(Color::Red),
        ))));
    }

    if app.selected_repo_index < items.len() {
        state.select(Some(app.selected_repo_index));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(list, list_area, &mut state);

    let help_text = Line::from(vec![
        Span::styled(" [j/k↑↓] Navigate ", Style::default().fg(Color::Gray)),
        Span::styled(" [Enter] Switch ", Style::default().fg(Color::Gray)),
        Span::styled(" [a] Add Repo ", Style::default().fg(Color::Green)),
        Span::styled(" [d] Delete Repo ", Style::default().fg(Color::Red)),
        Span::styled(" [r] Refresh ", Style::default().fg(Color::Gray)),
    ]);

    let help = Block::default().borders(Borders::TOP);
    let paragraph = ratatui::widgets::Paragraph::new(help_text).block(help);
    f.render_widget(paragraph, help_area);
}
