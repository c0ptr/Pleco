//! 弹窗：清理确认、主题选择（实时预览）、结果报告、帮助。

use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;

use crate::app::App;
use crate::theme::THEMES;
use crate::util::{human, pad};

fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let w = width.min(area.width.saturating_sub(2));
    let h = height.min(area.height.saturating_sub(2));
    Rect::new(
        area.x + (area.width.saturating_sub(w)) / 2,
        area.y + (area.height.saturating_sub(h)) / 2,
        w,
        h,
    )
}

pub fn draw_confirm(f: &mut Frame, app: &App) {
    let theme = app.theme();
    let selected: Vec<_> = app
        .targets
        .iter()
        .filter(|t| t.selected && t.size.is_some())
        .collect();
    let height = (selected.len() + 8) as u16;
    let rect = centered(f.area(), 64, height);
    f.render_widget(Clear, rect);

    let title = if app.dry_run { "预览清理（不删除）" } else { "确认清理" };
    let block = Block::bordered()
        .title(title)
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.bg).fg(theme.fg));

    let mut lines: Vec<Line> = selected
        .iter()
        .map(|ts| {
            Line::from(format!(
                "{} {}",
                pad(&ts.target.name, 22),
                human(ts.size.unwrap_or(0))
            ))
        })
        .collect();
    lines.push(Line::from(""));
    lines.push(Line::styled(
        format!(
            "合计: {}（{} 个文件）",
            human(app.selected_total()),
            app.selected_files()
        ),
        Style::default().add_modifier(Modifier::BOLD),
    ));
    lines.push(if app.dry_run {
        Line::styled("预览模式：只统计，不会删除文件", Style::default().fg(theme.success))
    } else {
        Line::styled("⚠ 真实删除，不可恢复！", Style::default().fg(theme.warning))
    });
    lines.push(Line::from(""));
    lines.push(Line::styled(
        "[Enter] 确认   [Esc] 取消   [d] 切换预览",
        Style::default().fg(theme.muted),
    ));
    f.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: false }),
        rect,
    );
}

pub fn draw_theme_picker(f: &mut Frame, app: &App, cursor: usize) {
    let theme = app.theme();
    let rect = centered(f.area(), 44, THEMES.len() as u16 + 4);
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .title("选择主题（实时预览）")
        .title_bottom(Line::styled(
            "[Enter] 应用并保存  [Esc] 取消",
            Style::default().fg(theme.muted),
        ))
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.bg));

    let items: Vec<ListItem> = THEMES
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let cur = i == cursor;
            let mut spans = vec![
                Span::styled(
                    if cur { "❯ " } else { "  " },
                    Style::default().fg(if cur { theme.accent } else { theme.fg }),
                ),
                Span::styled("██ ", Style::default().fg(t.accent)),
                Span::styled(t.name, Style::default().fg(theme.fg)),
            ];
            if i == app.theme_idx {
                spans.push(Span::styled(" （当前）", Style::default().fg(theme.muted)));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();
    let list = List::new(items).block(block).highlight_style(Style::default());
    let mut state = ListState::default().with_selected(Some(cursor));
    f.render_stateful_widget(list, rect, &mut state);
}

pub fn draw_report(
    f: &mut Frame,
    app: &App,
    freed: u64,
    failed: u64,
    dry_run: bool,
    cancelled: bool,
    errors: &[String],
) {
    let theme = app.theme();
    let extra = errors.len().min(3) as u16;
    let rect = centered(f.area(), 60, 9 + extra);
    f.render_widget(Clear, rect);
    let title = if dry_run { "预览完成" } else { "清理完成" };
    let block = Block::bordered()
        .title(title)
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.bg).fg(theme.fg));

    let mut lines = vec![
        Line::from(vec![
            Span::raw(if dry_run { "将释放: " } else { "释放空间: " }),
            Span::styled(
                human(freed),
                Style::default()
                    .fg(theme.accent)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::styled(
            if dry_run { "预览模式，未删除任何文件" } else { "文件已删除" },
            Style::default().fg(theme.muted),
        ),
    ];
    if failed > 0 {
        lines.push(Line::styled(
            format!("失败 {} 项（sudo 项可先运行 sudo -v）", failed),
            Style::default().fg(theme.danger),
        ));
    }
    if cancelled {
        lines.push(Line::styled("已中途取消", Style::default().fg(theme.warning)));
    }
    for e in errors.iter().take(3) {
        lines.push(Line::styled(
            crate::util::truncate(e, 56),
            Style::default().fg(theme.muted),
        ));
    }
    lines.push(Line::from(""));
    lines.push(Line::styled("[Enter] 关闭", Style::default().fg(theme.muted)));
    f.render_widget(
        Paragraph::new(lines).block(block).wrap(Wrap { trim: false }),
        rect,
    );
}

pub fn draw_help(f: &mut Frame, app: &App) {
    let theme = app.theme();
    let rect = centered(f.area(), 56, 18);
    f.render_widget(Clear, rect);
    let block = Block::bordered()
        .title("帮助")
        .border_style(Style::default().fg(theme.accent))
        .style(Style::default().bg(theme.bg).fg(theme.fg));
    let rows = [
        ("1 / 2 / Tab", "切换 分析 / 清理 页"),
        ("↑ ↓ / j k", "移动光标"),
        ("Space", "勾选 / 取消清理项"),
        ("a", "全选安全项"),
        ("Enter", "执行清理（弹确认框）"),
        ("d", "切换预览 / 真实删除"),
        ("r", "重新扫描"),
        ("t", "选择主题"),
        ("Esc", "关闭弹窗 / 取消清理"),
        ("q / Ctrl+C", "退出"),
    ];
    let lines: Vec<Line> = rows
        .iter()
        .map(|(k, v)| {
            Line::from(vec![
                Span::styled(pad(k, 16), Style::default().fg(theme.accent)),
                Span::styled(*v, Style::default().fg(theme.fg)),
            ])
        })
        .collect();
    f.render_widget(Paragraph::new(lines).block(block), rect);
}