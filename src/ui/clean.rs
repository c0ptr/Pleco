//! 清理页：可勾选清理项列表 + 汇总行 + 清理进度。

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Gauge, List, ListItem, ListState, Paragraph};
use ratatui::Frame;

use crate::app::{App, TargetStatus};
use crate::cleaner::Risk;
use crate::util::{human, pad, pad_left, truncate};

pub fn draw(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let chunks = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .split(area);

    let block = Block::bordered()
        .title("可清理项（Space 勾选，Enter 清理）")
        .border_style(Style::default().fg(theme.muted))
        .style(Style::default().bg(theme.bg));

    if app.targets.is_empty() {
        f.render_widget(
            Paragraph::new("正在初始化扫描…")
                .style(Style::default().fg(theme.muted))
                .block(block),
            chunks[0],
        );
    } else {
        let desc_w = (area.width.saturating_sub(58) as usize).max(8);
        let items: Vec<ListItem> = app
            .targets
            .iter()
            .enumerate()
            .map(|(i, ts)| {
                let cursor = i == app.clean_cursor;
                let t = &ts.target;
                let size_str = match &ts.status {
                    TargetStatus::Cleaning => "清理中…".to_string(),
                    TargetStatus::Done(f) => format!("✓ {}", human(*f)),
                    TargetStatus::Failed => "✗ 失败".to_string(),
                    _ => match ts.size {
                        Some(s) => human(s),
                        None => "扫描中…".to_string(),
                    },
                };
                let (tag, tag_color) = match t.risk {
                    Risk::Safe => ("安全", theme.success),
                    Risk::NeedsSudo => ("需sudo", theme.warning),
                };
                let size_color = match &ts.status {
                    TargetStatus::Done(_) => theme.success,
                    TargetStatus::Failed => theme.danger,
                    TargetStatus::Cleaning => theme.warning,
                    _ => theme.fg,
                };
                ListItem::new(Line::from(vec![
                    Span::styled(
                        if cursor { "❯ " } else { "  " },
                        Style::default().fg(if cursor { theme.accent } else { theme.fg }),
                    ),
                    Span::styled(
                        if ts.selected { "[x] " } else { "[ ] " },
                        Style::default().fg(if ts.selected { theme.accent } else { theme.muted }),
                    ),
                    Span::styled(
                        pad(&t.name, 18),
                        Style::default().fg(theme.fg).add_modifier(if cursor {
                            Modifier::BOLD
                        } else {
                            Modifier::empty()
                        }),
                    ),
                    Span::styled(
                        pad(&truncate(&t.desc, desc_w), desc_w),
                        Style::default().fg(theme.muted),
                    ),
                    Span::styled(
                        format!(" {} ", pad_left(&size_str, 10)),
                        Style::default().fg(size_color),
                    ),
                    Span::styled(tag, Style::default().fg(tag_color)),
                ]))
            })
            .collect();
        let list = List::new(items)
            .block(block)
            .highlight_style(Style::default());
        let mut state = ListState::default().with_selected(Some(app.clean_cursor));
        f.render_stateful_widget(list, chunks[0], &mut state);
    }

    // 汇总行
    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(28)]).split(chunks[1]);
    f.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled(
                format!("已选 {} 项 · 预计释放 ", app.selected_count()),
                Style::default().fg(theme.fg),
            ),
            Span::styled(
                human(app.selected_total()),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
        ])),
        cols[0],
    );
    let (mode_text, mode_color) = if app.dry_run {
        ("预览模式: 开", theme.success)
    } else {
        ("预览模式: 关（真实删除）", theme.warning)
    };
    f.render_widget(
        Paragraph::new(mode_text)
            .style(Style::default().fg(mode_color))
            .alignment(ratatui::layout::Alignment::Right),
        cols[1],
    );

    // 进度 / 提示行
    if app.cleaning {
        let cur = app.clean_progress.as_ref();
        let freed = app.clean_done_freed + cur.map(|p| p.freed).unwrap_or(0);
        let ratio = if app.clean_expected > 0 {
            (freed as f64 / app.clean_expected as f64).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let label = match cur {
            Some(p) => format!(
                "清理中: {} · {} 文件 · {}",
                p.name,
                p.files,
                human(freed)
            ),
            None => format!("清理中… {}", human(freed)),
        };
        let gauge = Gauge::default()
            .ratio(ratio)
            .label(label)
            .style(Style::default().fg(theme.fg))
            .gauge_style(Style::default().fg(theme.accent).bg(theme.muted));
        f.render_widget(gauge, chunks[2]);
    } else {
        let hint = if app.scan_done {
            "提示: d 切换预览/真实删除 · t 切换主题"
        } else {
            "正在扫描各项大小…"
        };
        f.render_widget(
            Paragraph::new(hint).style(Style::default().fg(theme.muted)),
            chunks[2],
        );
    }
}