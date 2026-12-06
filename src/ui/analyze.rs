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
    let chunks = Layout::vertical([Constraint::Percentage(60), Constraint::Percentage(40)])
        .split(area);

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
                        Style::default().fg(theme.fg).add_modifier(if cursor {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                    ),
                    Span::styled("█".repeat(n), Style::default().fg(theme.accent)),
                    Span::styled(
                        "░".repeat(BAR_WIDTH - n),
                        Style::default().fg(theme.muted),
                    ),
                    Span::styled(format!(" {}", human(d.size)), Style::default().fg(theme.fg)),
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
                        Style::default().fg(theme.muted),
                    ),
                ])
            })
            .collect()
    };
    f.render_widget(Paragraph::new(lines).block(block), chunks[1]);
}