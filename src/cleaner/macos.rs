//! macOS 清理逻辑（全部用户级，无需 sudo）。

use std::path::PathBuf;
use std::process::Command;

use super::common::make_target;
use super::{CleanProvider, CleanTarget, Risk};

pub struct MacosProvider;

impl CleanProvider for MacosProvider {
    fn targets(&self) -> Vec<CleanTarget> {
        let home = dirs::home_dir().unwrap_or_default();
        let lib = home.join("Library");
        let caches = lib.join("Caches");
        let pip_cache = caches.join("pip");

        vec![
            make_target(
                0,
                "用户缓存",
                vec![caches.clone()],
                vec![pip_cache.clone()],
                Risk::Safe,
                true,
            ),
            make_target(1, "用户日志", vec![lib.join("Logs")], vec![], Risk::Safe, true),
            make_target(2, "废纸篓", vec![home.join(".Trash")], vec![], Risk::Safe, false),
            make_target(
                3,
                "Xcode DerivedData",
                vec![lib.join("Developer/Xcode/DerivedData")],
                vec![],
                Risk::Safe,
                false,
            ),
            make_target(
                4,
                "Xcode DeviceSupport",
                vec![lib.join("Developer/Xcode/iOS DeviceSupport")],
                vec![],
                Risk::Safe,
                false,
            ),
            make_target(5, "Homebrew 缓存", vec![brew_cache(&home)], vec![], Risk::Safe, false),
            make_target(
                6,
                "npm 缓存",
                vec![home.join(".npm/_cacache")],
                vec![],
                Risk::Safe,
                false,
            ),
            make_target(7, "pip 缓存", vec![pip_cache], vec![], Risk::Safe, false),
            make_target(
                8,
                "Cargo 缓存",
                vec![home.join(".cargo/registry/cache")],
                vec![],
                Risk::Safe,
                false,
            ),
        ]
    }
}

fn brew_cache(home: &std::path::Path) -> PathBuf {
    Command::new("brew")
        .arg("--cache")
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| PathBuf::from(String::from_utf8_lossy(&o.stdout).trim().to_string()))
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or_else(|| home.join("Library/Caches/Homebrew"))
}