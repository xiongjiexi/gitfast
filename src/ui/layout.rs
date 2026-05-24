use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Paragraph},
    Frame,
};

/// 应用布局
pub struct AppLayout {
    /// 顶部菜单栏
    pub menu_bar: Rect,
    /// 主内容区（左侧面板 + 右侧面板）
    pub main_area: Rect,
    /// 左侧面板（仓库列表/分支列表）
    pub left_panel: Rect,
    /// 右侧面板（文件状态/提交历史）
    pub right_panel: Rect,
    /// 底部状态栏
    pub status_bar: Rect,
    /// 底部消息栏
    pub message_bar: Rect,
    /// 底部输入框
    pub input_bar: Rect,
}

/// 计算应用布局
pub fn calculate_layout(frame: &Frame) -> AppLayout {
    let size = frame.area();

    // 主布局：从上到下
    let main_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Length(1), // 菜单栏
                Constraint::Min(1),    // 主内容区
                Constraint::Length(1), // 状态栏
                Constraint::Length(1), // 消息栏
                Constraint::Length(1), // 输入框
            ]
            .as_ref(),
        )
        .split(size);

    // 主内容区布局：从左到右
    let content_chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage(30), // 左侧面板
                Constraint::Percentage(70), // 右侧面板
            ]
            .as_ref(),
        )
        .split(main_chunks[1]);

    AppLayout {
        menu_bar: main_chunks[0],
        main_area: main_chunks[1],
        left_panel: content_chunks[0],
        right_panel: content_chunks[1],
        status_bar: main_chunks[2],
        message_bar: main_chunks[3],
        input_bar: main_chunks[4],
    }
}

/// 渲染菜单栏
pub fn render_menu_bar(frame: &mut Frame, area: Rect) {
    let menu_items = vec![
        Span::styled("GitFast", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        Span::raw(" | "),
        Span::styled("F1", Style::default().fg(Color::Yellow)),
        Span::raw(":帮助 "),
        Span::styled("F2", Style::default().fg(Color::Yellow)),
        Span::raw(":分支 "),
        Span::styled("F3", Style::default().fg(Color::Yellow)),
        Span::raw(":Pull/Push "),
        Span::styled("F4", Style::default().fg(Color::Yellow)),
        Span::raw(":Log "),
        Span::styled("Tab", Style::default().fg(Color::Yellow)),
        Span::raw(":切换仓库 "),
        Span::raw(" | "),
        Span::styled("q", Style::default().fg(Color::Red)),
        Span::raw(":退出"),
    ];

    let line = Line::from(menu_items);
    let paragraph = Paragraph::new(line)
        .block(Block::default().borders(Borders::BOTTOM))
        .style(Style::default().bg(Color::DarkGray).fg(Color::White));

    frame.render_widget(paragraph, area);
}

/// 渲染状态栏
pub fn render_status_bar(
    frame: &mut Frame,
    area: Rect,
    repo_name: &str,
    branch_name: Option<&str>,
    status_count: usize,
) {
    let status_text = if status_count > 0 {
        format!("● {} 个更改", status_count)
    } else {
        "✓ 工作区干净".to_string()
    };

    let status_color = if status_count > 0 {
        Color::Yellow
    } else {
        Color::Green
    };

    let spans = vec![
        Span::styled(
            format!("仓库: {}", repo_name),
            Style::default().fg(Color::Cyan),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("分支: {}", branch_name.unwrap_or("无")),
            Style::default().fg(Color::Magenta),
        ),
        Span::raw(" | "),
        Span::styled(status_text, Style::default().fg(status_color)),
    ];

    let line = Line::from(spans);
    let paragraph = Paragraph::new(line)
        .block(Block::default().borders(Borders::TOP))
        .style(Style::default().bg(Color::DarkGray).fg(Color::White));

    frame.render_widget(paragraph, area);
}

/// 渲染消息栏
pub fn render_message_bar(frame: &mut Frame, area: Rect, messages: &[String]) {
    let default_message = "欢迎使用 GitFast".to_string();
    let message = messages.last().unwrap_or(&default_message);

    let paragraph = Paragraph::new(message.as_str())
        .block(Block::default())
        .style(Style::default().fg(Color::Gray));

    frame.render_widget(paragraph, area);
}

/// 渲染输入框
pub fn render_input_bar(frame: &mut Frame, area: Rect, input_buffer: &str, mode: &str) {
    let text = format!("{}: {}", mode, input_buffer);

    let paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::TOP))
        .style(Style::default().fg(Color::White).bg(Color::DarkGray));

    frame.render_widget(paragraph, area);
}

/// 创建带边框的块
pub fn create_block(title: &str, border_color: Color) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(border_color))
        .title(title)
}

/// 创建选中高亮的样式
pub fn highlight_style() -> Style {
    Style::default()
        .bg(Color::DarkGray)
        .fg(Color::White)
        .add_modifier(Modifier::BOLD)
}

/// 渲染帮助对话框
pub fn render_help_dialog(frame: &mut Frame) {
    let area = centered_rect(60, 60, frame.area());

    // 清空背景
    frame.render_widget(
        ratatui::widgets::Clear,
        area,
    );

    let text = vec![
        Line::from(vec![
            Span::styled("GitFast 帮助", Style::default().fg(Color::Cyan).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("全局快捷键", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  F1        - 显示/隐藏帮助"),
        Line::from("  F2        - 显示/隐藏分支面板"),
        Line::from("  F3        - 显示/隐藏 Pull/Push 面板"),
        Line::from("  F4        - 显示/隐藏 Log 面板"),
        Line::from("  Tab       - 切换到下一个仓库"),
        Line::from("  Shift+Tab - 切换到上一个仓库"),
        Line::from("  q / Ctrl+C - 退出应用"),
        Line::from(""),
        Line::from(vec![
            Span::styled("分支管理", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  b         - 创建新分支"),
        Line::from("  d         - 删除当前分支"),
        Line::from("  Enter     - 切换分支"),
        Line::from(""),
        Line::from(vec![
            Span::styled("文件操作", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  Space     - 暂存/取消暂存文件"),
        Line::from("  a         - 暂存所有文件"),
        Line::from("  c         - 提交更改"),
        Line::from("  D         - 丢弃文件修改"),
        Line::from(""),
        Line::from(vec![
            Span::styled("导航", Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        ]),
        Line::from(""),
        Line::from("  ↑/k       - 上移"),
        Line::from("  ↓/j       - 下移"),
        Line::from("  PgUp      - 上翻页"),
        Line::from("  PgDn      - 下翻页"),
        Line::from("  Home      - 跳到开头"),
        Line::from("  End       - 跳到结尾"),
        Line::from(""),
        Line::from(vec![
            Span::styled("按 Esc 或 ? 关闭帮助", Style::default().fg(Color::Gray)),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(create_block(" 帮助 ", Color::Cyan))
        .style(Style::default().fg(Color::White).bg(Color::Black));

    frame.render_widget(paragraph, area);
}

/// 创建居中矩形
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints(
            [
                Constraint::Percentage((100 - percent_y) / 2),
                Constraint::Percentage(percent_y),
                Constraint::Percentage((100 - percent_y) / 2),
            ]
            .as_ref(),
        )
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])
        .to_vec()
        .to_vec();

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints(
            [
                Constraint::Percentage((100 - percent_x) / 2),
                Constraint::Percentage(percent_x),
                Constraint::Percentage((100 - percent_x) / 2),
            ]
            .as_ref(),
        )
        .split(popup_layout[1])[1]
}
