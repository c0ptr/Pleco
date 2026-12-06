//! 无头 TUI 集成测试：TestBackend 渲染 + 完整交互流程（沙盒内可运行，无需真实终端）。

use std::time::{Duration, Instant};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::backend::TestBackend;
use ratatui::Terminal;
use pleco::app::{App, Modal, Tab};
use pleco::config::Config;
use pleco::event::handle_key;

fn ch(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE)
}

fn kc(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// 创建应用并按任意键跳过启动页。
fn new_app() -> App {
    let mut app = App::new(Config::default());
    assert!(app.splash, "启动应显示 splash");
    handle_key(&mut app, kc(KeyCode::Enter));
    assert!(!app.splash, "任意键应跳过 splash");
    app
}

/// 持续处理后台消息直到条件满足或超时。
fn wait_until(app: &mut App, pred: impl Fn(&App) -> bool, timeout: Duration) -> bool {
    let start = Instant::now();
    while start.elapsed() < timeout {
        if pred(app) {
            return true;
        }
        if let Ok(msg) = app.rx.recv_timeout(Duration::from_millis(50)) {
            app.handle_msg(msg);
        }
    }
    pred(app)
}

fn render(app: &App) -> String {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|f| pleco::ui::draw(f, app)).unwrap();
    let buf = terminal.backend().buffer().clone();
    // 宽字符（CJK）占两格：按符号显示宽度跳过其后的填充格
    let mut out = String::new();
    let mut i = 0;
    while i < buf.content.len() {
        let sym = buf.content[i].symbol();
        out.push_str(sym);
        i += unicode_width::UnicodeWidthStr::width(sym).max(1);
    }
    let text = out;
    if std::env::var("SWEEP_TEST_DUMP").is_ok() {
        eprintln!("--- rendered ---\n{}", text);
    }
    text
}

#[test]
fn startup_scan_and_both_tabs_render() {
    let mut app = new_app();
    // 清理项扫描完成 + 磁盘信息到位（分析页全量遍历 home 较慢，只验证增量渲染）
    assert!(wait_until(&mut app, |a| a.scan_done && a.disk.is_some(), Duration::from_secs(60)));
    assert!(!app.targets.is_empty());
    assert!(app.targets.iter().all(|t| t.size.is_some()));

    // 分析页渲染
    let text = render(&app);
    assert!(text.contains("Pleco"), "标题栏缺失");
    assert!(text.contains("分析"), "页签缺失");
    assert!(text.contains("目录占用"), "分析页主体缺失");
    assert!(text.contains("Disk"), "磁盘条缺失");

    // 切到清理页渲染
    handle_key(&mut app, ch('2'));
    assert_eq!(app.tab, Tab::Clean);
    let text = render(&app);
    assert!(text.contains("可清理项"), "清理页主体缺失");
    assert!(text.contains("用户缓存"), "清理项缺失");
    assert!(text.contains("预览模式: 开"), "默认应为预览模式");
}

#[test]
fn dry_run_full_flow_deletes_nothing() {
    let mut app = new_app();
    assert!(app.dry_run, "默认必须是预览模式");
    assert!(wait_until(&mut app, |a| a.scan_done, Duration::from_secs(60)));

    // 记录清理前各路径存在性
    let before: Vec<bool> = app
        .targets
        .iter()
        .flat_map(|t| t.target.paths.iter())
        .map(|p| p.exists())
        .collect();

    handle_key(&mut app, ch('2')); // 清理页
    handle_key(&mut app, ch('a')); // 全选安全项
    assert!(app.selected_count() > 0);

    handle_key(&mut app, kc(KeyCode::Enter)); // 弹确认框
    assert!(matches!(app.modal, Modal::Confirm));
    let text = render(&app);
    assert!(text.contains("预览清理"), "确认框应标明预览");
    assert!(text.contains("合计"), "确认框应有合计");

    handle_key(&mut app, kc(KeyCode::Enter)); // 执行
    assert!(app.cleaning);
    assert!(wait_until(&mut app, |a| !a.cleaning, Duration::from_secs(120)));

    match &app.modal {
        Modal::Report { dry_run, freed, .. } => {
            assert!(dry_run, "报告应标明预览");
            assert!(*freed > 0, "本机应能统计出可清理空间");
        }
        _ => panic!("清理后应弹出报告"),
    }
    let text = render(&app);
    assert!(text.contains("预览完成"));

    // 预览模式不得删除任何路径
    let after: Vec<bool> = app
        .targets
        .iter()
        .flat_map(|t| t.target.paths.iter())
        .map(|p| p.exists())
        .collect();
    assert_eq!(before, after, "dry-run 删除了文件！");

    handle_key(&mut app, kc(KeyCode::Enter)); // 关闭报告
    assert!(matches!(app.modal, Modal::None));
}

#[test]
fn theme_picker_preview_and_apply() {
    let mut app = new_app();
    let original = app.theme_idx;

    handle_key(&mut app, ch('t'));
    assert!(matches!(app.modal, Modal::ThemePicker { .. }));
    let text = render(&app);
    assert!(text.contains("选择主题"));
    assert!(text.contains("Catppuccin"));

    handle_key(&mut app, ch('j')); // 下移 → 实时预览 Light
    if let Modal::ThemePicker { cursor } = app.modal {
        assert_eq!(cursor, original + 1);
    }
    assert_eq!(app.theme().name, pleco::theme::THEMES[original + 1].name);

    handle_key(&mut app, kc(KeyCode::Enter)); // 应用
    assert!(matches!(app.modal, Modal::None));
    assert_eq!(app.theme_idx, original + 1);

    // 还原，避免影响用户配置
    app.apply_theme(original);
}

#[test]
fn help_and_cancel_modal() {
    let mut app = new_app();
    handle_key(&mut app, ch('?'));
    assert!(matches!(app.modal, Modal::Help));
    let text = render(&app);
    assert!(text.contains("帮助"));
    assert!(text.contains("Space"));
    handle_key(&mut app, kc(KeyCode::Esc));
    assert!(matches!(app.modal, Modal::None));
}

#[test]
fn splash_shows_banner_and_any_key_skips() {
    let mut app = App::new(Config::default());
    assert!(app.splash);
    let text = render(&app);
    assert!(text.contains("██████╗"), "PLECO 横幅缺失");
    assert!(text.contains(env!("CARGO_PKG_VERSION")), "版本号缺失");
    assert!(text.contains("按任意键进入"), "提示缺失");

    // splash 期间按 q 只进入主界面，不退出
    handle_key(&mut app, ch('q'));
    assert!(!app.splash);
    assert!(!app.should_quit);
    let text = render(&app);
    assert!(text.contains("目录占用"), "跳过后应进入分析页");
}

#[test]
fn dashboard_renders_history_stats() {
    let mut app = new_app();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    app.history = pleco::history::Stats {
        total_freed: 3 * 1024 * 1024 * 1024,
        count: 5,
        last_ts: Some(now - 3600),
        recent: vec![100, 200, 300, 400, 500, 600, 700, 800],
    };
    let text = render(&app);
    assert!(text.contains("清理仪表盘"), "仪表盘缺失");
    assert!(text.contains("累计释放"), "统计行缺失");
    assert!(text.contains("3.0 GB"), "累计释放数值错误");
    assert!(text.contains("清理 5 次"), "清理次数错误");
    assert!(text.contains("1 小时前"), "上次清理时间错误");
    assert!(text.contains("⣿"), "sparkline 缺失");
}

#[test]
fn dashboard_empty_state() {
    let mut app = new_app();
    app.history = pleco::history::Stats::default();
    let text = render(&app);
    assert!(text.contains("暂无真实清理记录"), "空状态提示缺失");
}