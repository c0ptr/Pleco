//! Linux 清理逻辑。sudo 项默认不勾选，需显式开启。

use std::path::{Path, PathBuf};

use super::common::make_target;
use super::{CleanAction, CleanProvider, CleanTarget, FileFilter, Risk};

pub struct LinuxProvider;

impl CleanProvider for LinuxProvider {
    fn targets(&self) -> Vec<CleanTarget> {
        let home = dirs::home_dir().unwrap_or_default();
        let cache = home.join(".cache");
        let pip_cache = cache.join("pip");
        let trash = home.join(".local/share/Trash");

        let mut list = vec![
            make_target(
                0,
                "用户缓存",
                vec![cache.clone()],
                vec![pip_cache.clone()],
                Risk::Safe,
                true,
            ),
            make_target(
                1,
                "回收站",
                vec![trash.join("files"), trash.join("info")],
                vec![],
                Risk::Safe,
                false,
            ),
            {
                let mut t = make_target(
                    2,
                    "/tmp 陈旧文件",
                    vec![PathBuf::from("/tmp")],
                    vec![],
                    Risk::Safe,
                    false,
                );
                t.desc = "仅本人文件 · 7 天未访问".into();
                t.filter = FileFilter::TmpStale;
                t
            },
        ];

        // 包管理器缓存：按发行版探测，需要 sudo
        let mut id = 3;
        if Path::new("/var/cache/apt/archives").exists() {
            let mut t = make_target(
                id,
                "apt 缓存",
                vec![PathBuf::from("/var/cache/apt/archives")],
                vec![],
                Risk::NeedsSudo,
                false,
            );
            t.action = CleanAction::SudoCommand {
                program: "apt-get".into(),
                args: vec!["clean".into()],
            };
            list.push(t);
            id += 1;
        }
        if Path::new("/var/cache/dnf").exists() {
            let mut t = make_target(
                id,
                "dnf 缓存",
                vec![PathBuf::from("/var/cache/dnf")],
                vec![],
                Risk::NeedsSudo,
                false,
            );
            t.action = CleanAction::SudoCommand {
                program: "dnf".into(),
                args: vec!["clean".into(), "all".into()],
            };
            list.push(t);
            id += 1;
        }
        if Path::new("/var/cache/pacman/pkg").exists() {
            let mut t = make_target(
                id,
                "pacman 缓存",
                vec![PathBuf::from("/var/cache/pacman/pkg")],
                vec![],
                Risk::NeedsSudo,
                false,
            );
            t.action = CleanAction::SudoCommand {
                program: "pacman".into(),
                args: vec!["-Sc".into(), "--noconfirm".into()],
            };
            list.push(t);
            id += 1;
        }
        if Path::new("/var/log/journal").exists() {
            let mut t = make_target(
                id,
                "journal 日志",
                vec![],
                vec![],
                Risk::NeedsSudo,
                false,
            );
            t.desc = "收缩到 100M".into();
            t.action = CleanAction::SudoCommand {
                program: "journalctl".into(),
                args: vec!["--vacuum-size=100M".into()],
            };
            list.push(t);
            id += 1;
        }

        list.push(make_target(
            id,
            "npm 缓存",
            vec![home.join(".npm/_cacache")],
            vec![],
            Risk::Safe,
            false,
        ));
        list.push(make_target(
            id + 1,
            "pip 缓存",
            vec![pip_cache],
            vec![],
            Risk::Safe,
            false,
        ));
        list.push(make_target(
            id + 2,
            "Cargo 缓存",
            vec![home.join(".cargo/registry/cache")],
            vec![],
            Risk::Safe,
            false,
        ));
        list
    }
}