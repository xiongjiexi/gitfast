use crate::app::App;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, _app: &App) {
    let block = Block::default()
        .title(Span::styled(
            " Push ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let text = vec![
        Line::from(vec![]),
        Line::from(Span::styled(
            "Coming soon...",
            Style::default().fg(Color::Gray),
        )),
        Line::from(vec![]),
        Line::from(vec![
            Span::styled(" [", Style::default().fg(Color::Gray)),
            Span::styled("P", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled("] Push ", Style::default().fg(Color::Gray)),
        ]),
    ];

    let paragraph = Paragraph::new(text).block(block).centered();
    f.render_widget(paragraph, area);
}
