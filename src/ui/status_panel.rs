use crate::app::{App, StatusSort, StatusViewMode};
use crate::git::status::FileStatus;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, List, ListItem, ListState, Paragraph};
use ratatui::Frame;
use std::collections::BTreeMap;

const ADDED_COLOR: Color = Color::Green;
const MODIFIED_COLOR: Color = Color::Rgb(200, 120, 0);
const DELETED_COLOR: Color = Color::Red;
const UNTRACKED_COLOR: Color = Color::Red;
const RENAMED_COLOR: Color = Color::Magenta;
const TYPECHANGED_COLOR: Color = Color::Blue;
const HEADER_ACCENT: Color = Color::Blue;
const MODE_ACCENT: Color = Color::Magenta;
const FILTER_ACCENT: Color = Color::Green;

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

    let files = app.get_status_files();
    let mut sorted_files = files.clone();
    match app.status_sort_by {
        StatusSort::Name => {
            sorted_files.sort_by(|a, b| a.path().cmp(b.path()));
        }
        StatusSort::Type => {
            sorted_files.sort_by(|a, b| {
                let type_order = |f: &&FileStatus| match f {
                    FileStatus::Added(_) => 0,
                    FileStatus::Modified(_) => 1,
                    FileStatus::Deleted(_) => 2,
                    FileStatus::Renamed(_) => 3,
                    FileStatus::TypeChanged(_) => 4,
                    FileStatus::Untracked(_) => 5,
                };
                let ord = type_order(a).cmp(&type_order(b));
                if ord == std::cmp::Ordering::Equal {
                    a.path().cmp(b.path())
                } else {
                    ord
                }
            });
        }
    }

    if app.status_show_hierarchy {
        draw_hierarchy_view(f, chunks[1], app, &sorted_files);
    } else {
        draw_flat_view(f, chunks[1], app, &sorted_files);
    }

    draw_help(f, chunks[2], app);
}

fn draw_header(f: &mut Frame, area: Rect, app: &App) {
    let counts = if let Some(status) = &app.repo_status {
        format!(
            " {} | Staged: {}  Unstaged: {}  Untracked: {} ",
            app.current_repo_path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown"),
            status.staged_files.len(),
            status.unstaged_files.len(),
            status.untracked_files.len(),
        )
    } else {
        " No repository ".to_string()
    };

    let mode_str = match app.status_view_mode {
        StatusViewMode::All => "ALL",
        StatusViewMode::Staged => "STAGED",
        StatusViewMode::Unstaged => "UNSTAGED",
        StatusViewMode::Untracked => "UNTRACKED",
    };

    let sort_str = match app.status_sort_by {
        StatusSort::Name => "Name",
        StatusSort::Type => "Type",
    };

    let header_text = Line::from(vec![
        Span::styled(
            " Status ",
            Style::default()
                .fg(HEADER_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(counts, Style::default().fg(Color::Reset)),
        Span::styled(
            format!(" [{}] ", mode_str),
            Style::default()
                .fg(MODE_ACCENT)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(
            format!("Sort: {} ", sort_str),
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::DIM),
        ),
        if !app.status_filter_text.is_empty() {
            Span::styled(
                format!("Filter: \"{}\" ", app.status_filter_text),
                Style::default()
                    .fg(FILTER_ACCENT)
                    .add_modifier(Modifier::BOLD),
            )
        } else {
            Span::raw("")
        },
    ]);

    let paragraph = Paragraph::new(header_text);
    f.render_widget(paragraph, area);
}

fn file_status_style(file: &FileStatus) -> (&'static str, Color) {
    match file {
        FileStatus::Added(_) => ("A ", ADDED_COLOR),
        FileStatus::Modified(_) => ("M ", MODIFIED_COLOR),
        FileStatus::Deleted(_) => ("D ", DELETED_COLOR),
        FileStatus::Untracked(_) => ("??", UNTRACKED_COLOR),
        FileStatus::Renamed(_) => ("R ", RENAMED_COLOR),
        FileStatus::TypeChanged(_) => ("T ", TYPECHANGED_COLOR),
    }
}

fn draw_flat_view(f: &mut Frame, area: Rect, app: &App, files: &[&FileStatus]) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Reset).add_modifier(Modifier::DIM));

    let mut items = Vec::new();
    let mut state = ListState::default();

    for file in files {
        let path = file.path();
        let (code, color) = file_status_style(file);

        let staged = app.repo_status.as_ref()
            .map(|s| s.staged_files.iter().any(|f| f.path() == path))
            .unwrap_or(false);

        let mut spans = Vec::new();
        let (bracket, bracket_style) = if staged {
            ("[x] ", Style::default().fg(Color::Blue).add_modifier(Modifier::BOLD))
        } else {
            ("[ ] ", Style::default().fg(Color::Reset).add_modifier(Modifier::DIM))
        };
        spans.push(Span::styled(bracket, bracket_style));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(code, Style::default().fg(color).add_modifier(Modifier::BOLD)));
        spans.push(Span::raw(" "));
        spans.push(Span::styled(path, Style::default().fg(Color::Reset)));

        items.push(ListItem::new(Line::from(spans)));
    }

    if items.is_empty() {
        let msg = if !app.status_filter_text.is_empty() {
            "No files match the filter"
        } else {
            "Working tree clean"
        };
        items.push(ListItem::new(Line::from(Span::styled(
            msg,
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::DIM),
        ))));
    }

    if app.status_selected_index < items.len() && !items.is_empty() {
        state.select(Some(app.status_selected_index));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Rgb(180, 180, 180))
                .add_modifier(Modifier::BOLD),
        );

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_hierarchy_view(f: &mut Frame, area: Rect, app: &App, files: &[&FileStatus]) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::Reset).add_modifier(Modifier::DIM));

    let mut tree: BTreeMap<String, Vec<&FileStatus>> = BTreeMap::new();
    for file in files {
        let path = file.path();
        let dir = std::path::Path::new(path)
            .parent()
            .and_then(|p| p.to_str())
            .unwrap_or(".")
            .to_string();
        tree.entry(dir).or_default().push(file);
    }

    let mut items = Vec::new();
    let mut state = ListState::default();

    for (dir, dir_files) in &tree {
        items.push(ListItem::new(Line::from(vec![
            Span::styled(
                format!("▸ {}/", dir),
                Style::default()
                    .fg(Color::Blue)
                    .add_modifier(Modifier::BOLD),
            ),
        ])));

        for file in dir_files {
            let file_path = file.path();
            let display_name = if dir.as_str() == "." {
                file_path.to_string()
            } else {
                file_path
                    .strip_prefix(&format!("{}/", dir))
                    .unwrap_or(file_path)
                    .to_string()
            };

            let (code, color) = file_status_style(file);

            items.push(ListItem::new(Line::from(vec![
                Span::styled(
                    format!("    {} ", code),
                    Style::default().fg(color).add_modifier(Modifier::BOLD),
                ),
                Span::styled(display_name, Style::default().fg(Color::Reset)),
            ])));
        }
    }

    if items.is_empty() {
        let msg = if !app.status_filter_text.is_empty() {
            "No files match the filter"
        } else {
            "Working tree clean"
        };
        items.push(ListItem::new(Line::from(Span::styled(
            msg,
            Style::default()
                .fg(Color::Reset)
                .add_modifier(Modifier::DIM),
        ))));
    }

    if app.status_selected_index < items.len() && !items.is_empty() {
        state.select(Some(app.status_selected_index));
    }

    let list = List::new(items)
        .block(block)
        .highlight_style(
            Style::default()
                .fg(Color::Black)
                .bg(Color::Rgb(180, 180, 180))
                .add_modifier(Modifier::BOLD),
        );

    f.render_stateful_widget(list, area, &mut state);
}

fn draw_help(f: &mut Frame, area: Rect, app: &App) {
    let label_style = Style::default().fg(Color::Reset).add_modifier(Modifier::DIM);
    let key_style = Style::default().fg(Color::Reset).add_modifier(Modifier::BOLD);

    let mut spans = vec![
        Span::styled(" [", label_style),
        Span::styled("j/k↑↓", key_style),
        Span::styled("] Navigate ", label_style),
        Span::styled(" [Tab] View: ", label_style),
        Span::styled(
            format!(
                "{} ",
                match app.status_view_mode {
                    StatusViewMode::All => "All",
                    StatusViewMode::Staged => "Staged",
                    StatusViewMode::Unstaged => "Unstaged",
                    StatusViewMode::Untracked => "Untracked",
                }
            ),
            Style::default().fg(MODE_ACCENT).add_modifier(Modifier::BOLD),
        ),
        Span::styled(" [t] Toggle Tree ", label_style),
        Span::styled(" [s] Sort ", label_style),
        Span::styled(" [/] Filter ", label_style),
        Span::styled(" [Esc] Clear ", label_style),
    ];

    if !app.status_filter_text.is_empty() {
        spans.push(Span::styled(
            format!(" Filtering: '{}'", app.status_filter_text),
            Style::default()
                .fg(FILTER_ACCENT)
                .add_modifier(Modifier::BOLD),
        ));
    }

    let help_text = Line::from(spans);
    let help = Block::default()
        .borders(Borders::TOP)
        .border_style(Style::default().fg(Color::Reset).add_modifier(Modifier::DIM));
    let paragraph = Paragraph::new(help_text).block(help);
    f.render_widget(paragraph, area);
}