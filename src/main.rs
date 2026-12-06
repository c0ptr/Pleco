//! Pleco — macOS / Linux 终端清理工具。

use pleco::{app, config, event, theme, ui};

use std::time::Duration;

use crossterm::event::{self as ct_event, Event};

fn main() -> anyhow::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut cli_theme: Option<String> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--help" | "-h" => {
                print_help();
                return Ok(());
            }
            "--version" | "-V" => {
                println!("Pleco {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--theme" => {
                i += 1;
                let Some(name) = args.get(i) else {
                    anyhow::bail!("--theme 需要主题名");
                };
                cli_theme = Some(name.clone());
            }
            other => anyhow::bail!("未知参数: {other}（--help 查看用法）"),
        }
        i += 1;
    }

    let mut config = config::Config::load();
    if let Some(name) = cli_theme {
        if theme::find(&name).is_none() {
            anyhow::bail!("未知主题: {name}（--help 查看主题列表）");
        }
        config.theme = name;
    }

    let mut terminal = ratatui::init();
    let mut app = app::App::new(config);
    let result = run(&mut terminal, &mut app);
    ratatui::restore();
    result
}

fn run(terminal: &mut ratatui::DefaultTerminal, app: &mut app::App) -> anyhow::Result<()> {
    while !app.should_quit {
        terminal.draw(|f| ui::draw(f, app))?;
        while let Ok(msg) = app.rx.try_recv() {
            app.handle_msg(msg);
        }
        if ct_event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = ct_event::read()? {
                event::handle_key(app, key);
            }
        }
    }
    Ok(())
}

fn print_help() {
    println!(
        "Pleco {} — macOS / Linux 终端清理工具

用法: pleco [选项]

选项:
  --theme <名称>  指定主题（本次会话生效）
  -h, --help      显示帮助
  -V, --version   显示版本

主题: {}",
        env!("CARGO_PKG_VERSION"),
        theme::THEMES
            .iter()
            .map(|t| t.name)
            .collect::<Vec<_>>()
            .join(", ")
    );
}