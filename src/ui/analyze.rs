//! 分析页：目录占用排行 + 大文件列表。

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::App;
use crate::util::{human, pad, truncate};

const BAR_WIDTH: usize = 16;

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let outer = Layout::vertical([Constraint::Length(4), Constraint::Min(0)]).split(area);
    draw_dashboard(f, app, outer[0]);
    let chunks = Layout::vertical([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(outer[1]);

    // 目录占用
    let title = if app.analyze_done {
        "目录占用".to_string()
    } else {
        format!(
            "目录占用（分析中 {}/{}）",
            app.analyze_progress.0, app.analyze_progress.1
        )
    };
    let block = Block::bordered()
        .title(title)
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));

    if app.dirs.is_empty() {
        f.render_widget(
            Paragraph::new("扫描中…")
                .style(Style::default().fg(theme.muted))
                .block(block),
            chunks[0],
        );
    } else {
        let max = app.dirs[0].size.max(1);
        let items: Vec<ListItem> = app
            .dirs
            .iter()
            .enumerate()
            .map(|(i, d)| {
                let cursor = i == app.analyze_cursor;
                let n = ((d.size as f64 / max as f64) * BAR_WIDTH as f64).round() as usize;
                let n = n.min(BAR_WIDTH);
                ListItem::new(Line::from(vec![
                    Span::styled(
                        if cursor { "❯ " } else { "  " },
                        Style::default().fg(if cursor { theme.accent } else { theme.fg }),
                    ),
                    Span::styled(
                        pad(&d.name, 16),
                        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled("█".repeat(n), Style::default().fg(theme.accent)),
                    Span::styled(
                        "░".repeat(BAR_WIDTH - n),
                        Style::default().fg(theme.muted),
                    ),
                    Span::styled(
                        format!(" {}", human(d.size)),
                        Style::default().fg(theme.fg).add_modifier(Modifier::BOLD),
                    ),
                ]))
            })
            .collect();
        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default());
        let mut state = ListState::default().with_selected(Some(app.analyze_cursor));
        f.render_stateful_widget(list, chunks[0], &mut state);
    }

    // 大文件
    let block = Block::bordered()
        .title("大文件 (>100 MB)")
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));
    let inner_w = chunks[1].width.saturating_sub(12) as usize;
    let lines: Vec<Line> = if app.large.is_empty() {
        vec![Line::styled(
            if app.analyze_done { "未发现 >100 MB 的文件" } else { "扫描中…" },
            Style::default().fg(theme.muted),
        )]
    } else {
        app.large
            .iter()
            .map(|lf| {
                Line::from(vec![
                    Span::styled(pad(&human(lf.size), 10), Style::default().fg(theme.accent)),
                    Span::styled(
                        truncate(&lf.path, inner_w),
                        Style::default().fg(theme.fg),
                    ),
                ])
            })
            .collect()
    };
    f.render_widget(Paragraph::new(lines).block(block), chunks[1]);
}

/// 清理仪表盘：累计统计 + 近 8 次真实清理的 braille 趋势图。
fn draw_dashboard(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let block = Block::bordered()
        .title("清理仪表盘")
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));
    let s = &app.history;
    let lines: Vec<Line> = if s.count == 0 {
        vec![Line::styled(
            "暂无真实清理记录 · 完成一次清理后这里会显示统计与趋势",
            Style::default().fg(theme.muted),
        )]
    } else {
        let last = s.last_ts.map(ago).unwrap_or_else(|| "未知".into());
        vec![
            Line::from(vec![
                Span::styled("累计释放 ", Style::default().fg(theme.muted)),
                Span::styled(
                    human(s.total_freed),
                    Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
                ),
                Span::styled(
                    format!(" · 清理 {} 次 · 上次 {}", s.count, last),
                    Style::default().fg(theme.fg),
                ),
            ]),
            Line::from(vec![
                Span::styled("近 8 次 ", Style::default().fg(theme.muted)),
                Span::styled(sparkline(&s.recent), Style::default().fg(theme.accent)),
                Span::styled(
                    format!("  峰值 {}", human(s.recent.iter().copied().max().unwrap_or(0))),
                    Style::default().fg(theme.muted),
                ),
            ]),
        ]
    };
    f.render_widget(Paragraph::new(lines).block(block), area);
}

/// braille 迷你趋势图：每个值一列，按相对高度取 8 级点阵。
fn sparkline(values: &[u64]) -> String {
    const LEVELS: [char; 9] = [' ', '⡀', '⡄', '⡆', '⡇', '⣇', '⣧', '⣷', '⣿'];
    let max = values.iter().copied().max().unwrap_or(0).max(1);
    values
        .iter()
        .map(|&v| {
            let level = ((v as f64 / max as f64) * 8.0).round() as usize;
            LEVELS[level.min(8)]
        })
        .collect()
}

/// 相对时间：刚刚 / N 分钟前 / N 小时前 / N 天前。
fn ago(ts: u64) -> String {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(ts);
    let d = now.saturating_sub(ts);
    if d < 60 {
        "刚刚".into()
    } else if d < 3600 {
        format!("{} 分钟前", d / 60)
    } else if d < 86400 {
        format!("{} 小时前", d / 3600)
    } else {
        format!("{} 天前", d / 86400)
    }
}