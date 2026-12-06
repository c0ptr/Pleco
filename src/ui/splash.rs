//! 启动页：PLECO 横幅 + 版本 + 扫描进度，任意键进入主界面。

use ratatui::layout::{Alignment, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::Line;
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::app::App;

/// ANSI Shadow 风格的 PLECO 横幅（宽 41 列）。
const BANNER: [&str; 6] = [
    "██████╗ ██╗     ███████╗ ██████╗ ██████╗",
    "██╔══██╗██║     ██╔════╝██╔════╝██╔═══██╗",
    "██████╔╝██║     █████╗  ██║     ██║   ██║",
    "██╔═══╝ ██║     ██╔══╝  ██║     ██║   ██║",
    "██║     ███████╗███████╗╚██████╗╚██████╔╝",
    "╚═╝     ╚══════╝╚══════╝ ╚═════╝ ╚═════╝",
];

pub fn draw(f: &mut Frame, app: &App) {
    let theme = app.theme();
    let area = f.area();
    if area.width < 20 || area.height < 6 {
        f.render_widget(
            Paragraph::new("PLECO · 按任意键进入").style(Style::default().fg(theme.warning)),
            area,
        );
        return;
    }

    let use_banner = area.width >= 43 && area.height >= 13;
    let mut lines: Vec<Line> = Vec::new();
    if use_banner {
        for row in BANNER {
            lines.push(Line::styled(
                row,
                Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
            ));
        }
    } else {
        lines.push(Line::styled(
            "PLECO",
            Style::default().fg(theme.accent).add_modifier(Modifier::BOLD),
        ));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("v{} · macOS / Linux 终端清理工具", env!("CARGO_PKG_VERSION")),
        Style::default().fg(theme.muted),
    ));
    lines.push(Line::raw(""));

    let scanned = app.targets.iter().filter(|t| t.size.is_some()).count();
    let progress = if app.scan_done && app.analyze_done {
        "扫描完成".to_string()
    } else {
        format!(
            "扫描清理项 {}/{} · 分析目录 {}/{}",
            scanned,
            app.targets.len(),
            app.analyze_progress.0,
            app.analyze_progress.1
        )
    };
    lines.push(Line::styled(progress, Style::default().fg(theme.fg)));
    lines.push(Line::raw(""));
    lines.push(Line::styled("按任意键进入", Style::default().fg(theme.muted)));

    let h = lines.len() as u16;
    let top = area.height.saturating_sub(h) / 2;
    let inner = Rect {
        x: area.x,
        y: area.y + top,
        width: area.width,
        height: h.min(area.height.saturating_sub(top)),
    };
    f.render_widget(Paragraph::new(lines).alignment(Alignment::Center), inner);
}
