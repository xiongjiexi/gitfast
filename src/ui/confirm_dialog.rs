use crate::app::App;
use crate::ui::layout;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Clear};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let area = layout::centered_rect(60, 20, area);
    
    let block = Block::default()
        .title(Span::styled(
            " Confirm ",
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let message = app.confirm_dialog_message.as_deref().unwrap_or("");
    let text = vec![
        Line::from(vec![]),
        Line::from(Span::styled(message, Style::default().fg(Color::White))),
        Line::from(vec![]),
        Line::from(vec![
            Span::styled(" [", Style::default().fg(Color::Gray)),
            Span::styled("Enter", Style::default().fg(Color::Green).add_modifier(Modifier::BOLD)),
            Span::styled("] Confirm ", Style::default().fg(Color::Gray)),
            Span::styled(" [", Style::default().fg(Color::Gray)),
            Span::styled("Esc", Style::default().fg(Color::Red).add_modifier(Modifier::BOLD)),
            Span::styled("] Cancel", Style::default().fg(Color::Gray)),
        ]),
    ];

    let paragraph = Paragraph::new(text).block(block).centered();
    
    f.render_widget(Clear, area);
    f.render_widget(paragraph, area);
}
