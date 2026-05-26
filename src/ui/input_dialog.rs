use crate::app::App;
use crate::ui::layout;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph, Clear};
use ratatui::Frame;

pub fn draw(f: &mut Frame, area: Rect, app: &App) {
    let area = layout::centered_rect(60, 25, area);
    
    let title = app.input_dialog_title.as_deref().unwrap_or("Input");
    
    let block = Block::default()
        .title(Span::styled(
            format!(" {} ", title),
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL);

    let prompt_text = app.input_dialog_prompt.as_deref().unwrap_or("Enter repository path:");
    
    let input_text = format!("{}_", app.input_dialog_content);
    
    let text = vec![
        Line::from(vec![]),
        Line::from(Span::styled(
            prompt_text,
            Style::default().fg(Color::Gray),
        )),
        Line::from(vec![]),
        Line::from(Span::styled(
            input_text,
            Style::default().fg(Color::Yellow),
        )),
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
