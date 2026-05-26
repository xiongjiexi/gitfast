use crate::app::App;
use crate::app::AppView;
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

pub fn draw_title_bar(f: &mut Frame, area: Rect, _app: &App) {
    let title = Line::from(vec![
        Span::styled(
            " GitFast ",
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            " v0.1.1 ",
            Style::default()
                .fg(Color::Gray)
                .add_modifier(Modifier::DIM),
        ),
    ]);

    let paragraph = Paragraph::new(title);
    f.render_widget(paragraph, area);
}

pub fn draw_menu_bar(f: &mut Frame, area: Rect, app: &App) {
    let menu_items = [
        ("1", "Branches", AppView::BranchPanel),
        ("2", "Pull", AppView::PullPanel),
        ("3", "Push", AppView::PushPanel),
        ("4", "Log", AppView::LogPanel),
        ("5", "Status", AppView::StatusPanel),
        ("6", "Repos", AppView::MultiRepo),
    ];

    let mut spans = Vec::new();
    for (key, label, view) in menu_items.iter() {
        let is_active = app.current_view == *view;
        spans.push(Span::styled(
            " [",
            Style::default().fg(if is_active { Color::White } else { Color::Gray }),
        ));
        spans.push(Span::styled(
            *key,
            Style::default()
                .fg(if is_active { Color::Yellow } else { Color::DarkGray })
                .add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::styled(
            "] ",
            Style::default().fg(if is_active { Color::White } else { Color::Gray }),
        ));
        spans.push(Span::styled(
            format!("{} ", label),
            Style::default().fg(if is_active {
                Color::Cyan
            } else {
                Color::Gray
            }),
        ));
    }

    let help = Span::styled(
        " | q: Quit, r: Refresh, Tab: Switch Focus",
        Style::default().fg(Color::DarkGray),
    );
    spans.push(help);

    let paragraph = Paragraph::new(Line::from(spans));
    f.render_widget(paragraph, area);
}
