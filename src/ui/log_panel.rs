use crate::app::App;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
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
            " Commit Log ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let mut items = Vec::new();
    let mut state = ListState::default();

    if let Some(commit_list) = &app.commit_list {
        for (i, commit) in commit_list.commits.iter().enumerate() {
            let mut spans = Vec::new();

            spans.push(Span::styled(
                format!("{} ", commit.short_hash),
                Style::default().fg(Color::Yellow),
            ));

            spans.push(Span::styled(
                format!("{} ", commit.author),
                Style::default().fg(Color::Blue),
            ));

            spans.push(Span::styled(
                format!("{} ", commit.date),
                Style::default().fg(Color::Gray),
            ));

            let message = commit.message.lines().next().unwrap_or("").trim();
            let message_style = if i == app.selected_commit_index {
                Style::default().fg(Color::White).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(message, message_style));

            items.push(ListItem::new(Line::from(spans)));
        }

        if app.selected_commit_index < items.len() {
            state.select(Some(app.selected_commit_index));
        }
    } else {
        items.push(ListItem::new(Line::from(Span::styled(
            "No commits found",
            Style::default().fg(Color::Red),
        ))));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(list, list_area, &mut state);

    let help_text = Line::from(vec![
        Span::styled(" [j/k↑↓] Navigate ", Style::default().fg(Color::Gray)),
    ]);

    let help = Block::default().borders(Borders::TOP);
    let paragraph = Paragraph::new(help_text).block(help);
    f.render_widget(paragraph, help_area);
}
