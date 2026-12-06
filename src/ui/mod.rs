//! TUI 渲染入口：整体布局 + 页签分发 + 弹窗覆盖。

mod analyze;
mod clean;
mod modal;
mod splash;

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Gauge, Paragraph, Tabs};
use ratatui::Frame;

use crate::app::{App, Modal, Tab};
use crate::util::human;

pub fn draw(f: &mut Frame, app: &App) {
    let theme = app.theme();
    let area = f.area();
    f.render_widget(
        Block::default().style(Style::default().bg(theme.bg).fg(theme.fg)),
        area,
    );
    if app.splash {
        splash::draw(f, app);
        return;
    }
    if area.width < 40 || area.height < 12 {
        f.render_widget(
            Paragraph::new("终端窗口太小，请放大后重试").style(Style::default().fg(theme.warning)),
            area,
        );
        return;
    }

    let chunks = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Length(1),
        Constraint::Min(0),
        Constraint::Length(1),
    ])
    .split(area);

    draw_header(f, app, chunks[0]);
    draw_disk(f, app, chunks[1]);
    draw_tabs(f, app, chunks[2]);
    match app.tab {
        Tab::Analyze => analyze::draw(f, app, chunks[3]),
        Tab::Clean => clean::draw(f, app, chunks[3]),
    }
    draw_footer(f, app, chunks[4]);

    match &app.modal {
        Modal::None => {}
        Modal::Confirm => modal::draw_confirm(f, app),
        Modal::ThemePicker { cursor } => modal::draw_theme_picker(f, app, *cursor),
        Modal::Report { freed, failed, dry_run, cancelled, errors } => {
            modal::draw_report(f, app, *freed, *failed, *dry_run, *cancelled, errors)
        }
        Modal::Help => modal::draw_help(f, app),
    }
}

fn draw_header(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let cols = Layout::horizontal([Constraint::Min(0), Constraint::Length(24)]).split(area);
    f.render_widget(
        Paragraph::new(Line::from(Span::styled(
            format!("Pleco v{}", env!("CARGO_PKG_VERSION")),
            Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
        ))),
        cols[0],
    );
    let os = match std::env::consts::OS {
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    f.render_widget(
        Paragraph::new(format!("{} · {}", os, std::env::consts::ARCH))
            .style(Style::default().fg(theme.muted))
            .alignment(ratatui::layout::Alignment::Right),
        cols[1],
    );
}

fn draw_disk(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    match app.disk {
        Some(d) if d.total > 0 => {
            let ratio = (d.used as f64 / d.total as f64).clamp(0.0, 1.0);
            let gauge = Gauge::default()
                .ratio(ratio)
                .label(format!(
                    "Disk  {} / {} · 剩余 {}",
                    human(d.used),
                    human(d.total),
                    human(d.free)
                ))
                .style(Style::default().fg(theme.fg))
                .gauge_style(Style::default().fg(theme.accent).bg(theme.muted));
            f.render_widget(gauge, area);
        }
        _ => {
            f.render_widget(
                Paragraph::new("Disk  读取中…").style(Style::default().fg(theme.muted)),
                area,
            );
        }
    }
}

fn draw_tabs(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    let idx = match app.tab {
        Tab::Analyze => 0,
        Tab::Clean => 1,
    };
    let tabs = Tabs::new(vec![" 分析 ", " 清理 "])
        .select(idx)
        .style(Style::default().fg(theme.muted))
        .highlight_style(
            Style::default()
                .fg(theme.accent)
                .add_modifier(Modifier::BOLD),
        )
        .divider(Span::styled("│", Style::default().fg(theme.muted)));
    f.render_widget(tabs, area);
}

fn draw_footer(f: &mut Frame, app: &App, area: Rect) {
    let theme = app.theme();
    if let Some((msg, at)) = &app.status_msg {
        if at.elapsed().as_secs() < 3 {
            f.render_widget(
                Paragraph::new(msg.as_str()).style(Style::default().fg(theme.accent)),
                area,
            );
            return;
        }
    }
    let keys = if app.cleaning {
        "清理进行中… [Esc] 取消"
    } else {
        "1/2 切换 · ↑↓ 移动 · Space 勾选 · a 全选 · Enter 清理 · d 预览 · r 重扫 · t 主题 · ? 帮助 · q 退出"
    };
    f.render_widget(
        Paragraph::new(keys).style(Style::default().fg(theme.fg)),
        area,
    );
}