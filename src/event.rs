//! 键盘事件 → 状态机动作。

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::{App, Modal, Tab};
use crate::theme::THEMES;

pub fn handle_key(app: &mut App, key: KeyEvent) {
    if key.kind != KeyEventKind::Press {
        return;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
        app.should_quit = true;
        return;
    }

    // 启动页：任意键进入主界面（Ctrl+C 仍可退出）
    if app.splash {
        app.splash = false;
        return;
    }

    // 清理进行中：只允许取消
    if app.cleaning {
        match key.code {
            KeyCode::Esc => app.cancel_clean(),
            KeyCode::Char('q') => app.set_status("清理进行中，按 Esc 取消"),
            _ => {}
        }
        return;
    }

    match app.modal {
        Modal::None => handle_normal(app, key),
        Modal::Confirm => match key.code {
            KeyCode::Enter => app.confirm_clean(),
            KeyCode::Esc => app.modal = Modal::None,
            KeyCode::Char('d') => app.toggle_dry_run(),
            _ => {}
        },
        Modal::ThemePicker { cursor } => {
            let mut c = cursor;
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => c = c.saturating_sub(1),
                KeyCode::Down | KeyCode::Char('j') => c = (c + 1).min(THEMES.len() - 1),
                KeyCode::Enter => {
                    app.apply_theme(c);
                    app.modal = Modal::None;
                }
                KeyCode::Esc => app.modal = Modal::None,
                _ => {}
            }
            if let Modal::ThemePicker { cursor } = &mut app.modal {
                *cursor = c;
            }
        }
        Modal::Report { .. } => match key.code {
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char('q') => app.modal = Modal::None,
            _ => {}
        },
        Modal::Help => match key.code {
            KeyCode::Enter | KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q') => {
                app.modal = Modal::None
            }
            _ => {}
        },
    }
}

fn handle_normal(app: &mut App, key: KeyEvent) {
    match key.code {
        KeyCode::Char('q') => app.should_quit = true,
        KeyCode::Char('1') => app.tab = Tab::Analyze,
        KeyCode::Char('2') => app.tab = Tab::Clean,
        KeyCode::Tab => {
            app.tab = match app.tab {
                Tab::Analyze => Tab::Clean,
                Tab::Clean => Tab::Analyze,
            };
        }
        KeyCode::Up | KeyCode::Char('k') => app.move_cursor(-1),
        KeyCode::Down | KeyCode::Char('j') => app.move_cursor(1),
        KeyCode::Char(' ') => app.toggle_select(),
        KeyCode::Char('a') => app.select_all_safe(),
        KeyCode::Enter => app.open_confirm(),
        KeyCode::Char('d') => app.toggle_dry_run(),
        KeyCode::Char('r') => app.rescan(),
        KeyCode::Char('t') => app.modal = Modal::ThemePicker { cursor: app.theme_idx },
        KeyCode::Char('?') => app.modal = Modal::Help,
        _ => {}
    }
}