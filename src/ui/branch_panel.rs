use crate::app::App;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(1), Constraint::Length(3)].as_ref())
        .split(area);

    let list_area = chunks[0];
    let help_area = chunks[1];

    let block = Block::default()
        .title(Span::styled(
            " Branches ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let mut items = Vec::new();
    let mut state = ListState::default();

    if let Some(branch_list) = &app.branch_list {
        let branches = if app.show_remote_branches {
            &branch_list.remote
        } else {
            &branch_list.local
        };

        for (i, branch) in branches.iter().enumerate() {
            let mut spans = Vec::new();

            if branch.is_current {
                spans.push(Span::styled(
                    "● ",
                    Style::default().fg(Color::Green),
                ));
            } else {
                spans.push(Span::raw("  "));
            }

            let branch_style = if i == app.selected_branch_index {
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };
            spans.push(Span::styled(&branch.name, branch_style));

            items.push(ListItem::new(Line::from(spans)));
        }

        if app.selected_branch_index < items.len() {
            state.select(Some(app.selected_branch_index));
        }
    } else {
        items.push(ListItem::new(Line::from(Span::styled(
            "No branches found",
            Style::default().fg(Color::Red),
        ))));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(Style::default().bg(Color::DarkGray));

    f.render_stateful_widget(list, list_area, &mut state);

    let help_text = Line::from(vec![
        Span::styled(" [j/k↑↓] Navigate ", Style::default().fg(Color::Gray)),
        Span::styled(" [Enter] Checkout ", Style::default().fg(Color::Gray)),
        Span::styled(" [n] New ", Style::default().fg(Color::Gray)),
        Span::styled(" [d] Delete ", Style::default().fg(Color::Gray)),
        Span::styled(" [Tab] Toggle Remote ", Style::default().fg(Color::Gray)),
    ]);

    let help = Block::default().borders(Borders::TOP);
    let paragraph = ratatui::widgets::Paragraph::new(help_text).block(help);
    f.render_widget(paragraph, help_area);
}
