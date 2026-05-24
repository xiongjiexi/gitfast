use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph, Wrap},
    Frame,
};

/// 渲染仓库列表菜单
pub fn render_repo_list(
    frame: &mut Frame,
    area: Rect,
    repos: &[String],
    selected: Option<usize>,
) {
    let items: Vec<ListItem> = repos
        .iter()
        .enumerate()
        .map(|(i, name)| {
            let style = if Some(i) == selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let prefix = if Some(i) == selected { "► " } else { "  " };
            ListItem::new(Line::from(vec![Span::styled(
                format!("{}{}", prefix, name),
                style,
            )]))
        })
        .collect();

    let list = List::new(items)
        .block(super::layout::create_block(" 仓库列表 ", Color::Cyan))
        .highlight_style(super::layout::highlight_style())
        .highlight_symbol("► ");

    let mut state = ListState::default();
    if let Some(index) = selected {
        state.select(Some(index));
    }

    frame.render_stateful_widget(list, area, &mut state);
}

/// 渲染分支列表菜单
pub fn render_branch_list(
    frame: &mut Frame,
    area: Rect,
    branches: &[crate::git::branch::BranchInfo],
    selected: Option<usize>,
) {
    let items: Vec<ListItem> = branches
        .iter()
        .enumerate()
        .map(|(i, branch)| {
            let style = if branch.is_current {
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD)
            } else if Some(i) == selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let prefix = if branch.is_current {
                "● ".to_string()
            } else if Some(i) == selected {
                "► ".to_string()
            } else {
                "  ".to_string()
            };

            let branch_display = if branch.is_remote {
                format!("  remotes/{}", branch.name)
            } else {
                branch.name.clone()
            };

            let mut spans = vec![
                Span::styled(format!("{}{}", prefix, branch_display), style),
            ];

            if let Some(ref commit) = branch.latest_commit {
                spans.push(Span::styled(
                    format!(" ({})", commit),
                    Style::default().fg(Color::Gray),
                ));
            }

            if let Some((ahead, behind)) = branch.ahead_behind {
                if ahead > 0 {
                    spans.push(Span::styled(
                        format!(" ↑{}", ahead),
                        Style::default().fg(Color::Green),
                    ));
                }
                if behind > 0 {
                    spans.push(Span::styled(
                        format!(" ↓{}", behind),
                        Style::default().fg(Color::Red),
                    ));
                }
            }

            ListItem::new(Line::from(spans))
        })
        .collect();

    let list = List::new(items)
        .block(super::layout::create_block(" 分支列表 ", Color::Magenta))
        .highlight_style(super::layout::highlight_style())
        .highlight_symbol("► ");

    let mut state = ListState::default();
    if let Some(index) = selected {
        state.select(Some(index));
    }

    frame.render_stateful_widget(list, area, &mut state);
}

/// 渲染文件状态菜单
pub fn render_file_status(
    frame: &mut Frame,
    area: Rect,
    git_status: &crate::git::status::GitStatus,
    selected: Option<usize>,
) {
    let mut items = Vec::new();

    // 暂存的文件
    if !git_status.staged.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "=== 已暂存 (Staged) ===",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )])));

        for file in &git_status.staged {
            let marker = crate::git::status::format_status(&file.status);
            items.push(ListItem::new(Line::from(vec![
                Span::styled(marker, Style::default().fg(Color::Green)),
                Span::raw(" "),
                Span::styled(&file.path, Style::default().fg(Color::White)),
            ])));
        }
    }

    // 未暂存的修改
    if !git_status.unstaged.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "=== 未暂存 (Unstaged) ===",
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )])));

        for file in &git_status.unstaged {
            let marker = crate::git::status::format_status(&file.status);
            items.push(ListItem::new(Line::from(vec![
                Span::styled(marker, Style::default().fg(Color::Yellow)),
                Span::raw(" "),
                Span::styled(&file.path, Style::default().fg(Color::White)),
            ])));
        }
    }

    // 未跟踪的文件
    if !git_status.untracked.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "=== 未跟踪 (Untracked) ===",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )])));

        for file in &git_status.untracked {
            items.push(ListItem::new(Line::from(vec![
                Span::styled("[?]", Style::default().fg(Color::Red)),
                Span::raw(" "),
                Span::styled(&file.path, Style::default().fg(Color::White)),
            ])));
        }
    }

    // 冲突文件
    if !git_status.conflicted.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "=== 冲突 (Conflicted) ===",
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )])));

        for file in &git_status.conflicted {
            let marker = crate::git::status::format_status(&file.status);
            items.push(ListItem::new(Line::from(vec![
                Span::styled(marker, Style::default().fg(Color::Magenta)),
                Span::raw(" "),
                Span::styled(&file.path, Style::default().fg(Color::White)),
            ])));
        }
    }

    // 如果没有文件
    if items.is_empty() {
        items.push(ListItem::new(Line::from(vec![Span::styled(
            "工作区干净，无更改",
            Style::default().fg(Color::Green),
        )])));
    }

    let list = List::new(items)
        .block(super::layout::create_block(" 文件状态 ", Color::Yellow))
        .highlight_style(super::layout::highlight_style())
        .highlight_symbol("► ");

    let mut state = ListState::default();
    if let Some(index) = selected {
        state.select(Some(index));
    }

    frame.render_stateful_widget(list, area, &mut state);
}

/// 渲染提交历史
pub fn render_commit_history(
    frame: &mut Frame,
    area: Rect,
    commits: &[crate::git::log::CommitInfo],
    selected: Option<usize>,
) {
    let items: Vec<ListItem> = commits
        .iter()
        .enumerate()
        .map(|(i, commit)| {
            let style = if Some(i) == selected {
                Style::default()
                    .bg(Color::DarkGray)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::White)
            };

            let merge_mark = if commit.is_merge { "⚡ " } else { "" };
            
            let line = Line::from(vec![
                Span::styled(&commit.short_id, Style::default().fg(Color::Cyan)),
                Span::raw(" "),
                Span::styled(&commit.author, Style::default().fg(Color::Green)),
                Span::raw(" "),
                Span::styled(
                    format!("({})", &commit.time_formatted),
                    Style::default().fg(Color::Gray),
                ),
                Span::raw(" "),
                Span::styled(
                    format!("{}{}", merge_mark, commit.summary),
                    style,
                ),
            ]);

            ListItem::new(line)
        })
        .collect();

    let list = List::new(items)
        .block(super::layout::create_block(" 提交历史 ", Color::Blue))
        .highlight_style(super::layout::highlight_style())
        .highlight_symbol("► ");

    let mut state = ListState::default();
    if let Some(index) = selected {
        state.select(Some(index));
    }

    frame.render_stateful_widget(list, area, &mut state);
}

/// 渲染提交详情
pub fn render_commit_details(
    frame: &mut Frame,
    area: Rect,
    details: &crate::git::log::CommitDetails,
) {
    let commit = &details.commit_info;

    let text = vec![
        Line::from(vec![
            Span::styled("提交: ", Style::default().fg(Color::Gray)),
            Span::styled(&commit.full_id, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("作者: ", Style::default().fg(Color::Gray)),
            Span::styled(&commit.author, Style::default().fg(Color::Green)),
            Span::raw(" <"),
            Span::styled(&commit.author_email, Style::default().fg(Color::Green)),
            Span::raw(">"),
        ]),
        Line::from(vec![
            Span::styled("时间: ", Style::default().fg(Color::Gray)),
            Span::styled(&commit.time_formatted, Style::default().fg(Color::Yellow)),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "提交信息:",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        )]),
        Line::from(vec![Span::styled(
            &commit.message,
            Style::default().fg(Color::White),
        )]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "修改的文件:",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        )]),
    ];

    let mut lines = text;

    for file in &details.modified_files {
        let status_color = match file.status.as_str() {
            "added" => Color::Green,
            "deleted" => Color::Red,
            "modified" => Color::Yellow,
            "renamed" => Color::Cyan,
            _ => Color::Gray,
        };

        lines.push(Line::from(vec![
            Span::styled(
                format!("[{}]", file.status.to_uppercase()),
                Style::default().fg(status_color),
            ),
            Span::raw(" "),
            Span::styled(&file.path, Style::default().fg(Color::White)),
        ]));
    }

    let paragraph = Paragraph::new(Text::from(lines))
        .block(super::layout::create_block(" 提交详情 ", Color::Blue))
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}

/// 渲染 Pull/Push 面板
pub fn render_pull_push_panel(
    frame: &mut Frame,
    area: Rect,
    repo_name: &str,
    branch_name: Option<&str>,
) {
    let text = vec![
        Line::from(vec![
            Span::styled("仓库: ", Style::default().fg(Color::Gray)),
            Span::styled(repo_name, Style::default().fg(Color::Cyan)),
        ]),
        Line::from(vec![
            Span::styled("分支: ", Style::default().fg(Color::Gray)),
            Span::styled(
                branch_name.unwrap_or("无"),
                Style::default().fg(Color::Magenta),
            ),
        ]),
        Line::from(""),
        Line::from(vec![Span::styled(
            "操作:",
            Style::default().fg(Color::Gray).add_modifier(Modifier::BOLD),
        )]),
        Line::from(""),
        Line::from(vec![
            Span::styled("p", Style::default().fg(Color::Yellow)),
            Span::raw(" - 拉取 (Pull)"),
        ]),
        Line::from(vec![
            Span::styled("P", Style::default().fg(Color::Yellow)),
            Span::raw(" - 推送 (Push)"),
        ]),
        Line::from(vec![
            Span::styled("f", Style::default().fg(Color::Yellow)),
            Span::raw(" - 获取 (Fetch)"),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("提示:", Style::default().fg(Color::Gray)),
            Span::raw(" 按 Esc 关闭面板"),
        ]),
    ];

    let paragraph = Paragraph::new(Text::from(text))
        .block(super::layout::create_block(" Pull/Push ", Color::Green))
        .wrap(Wrap { trim: true });

    frame.render_widget(paragraph, area);
}
