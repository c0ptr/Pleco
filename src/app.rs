//! 应用状态机：页签、选中、扫描/清理状态、弹窗、后台消息处理。

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use crate::analyzer::{self, DirSize, DiskInfo, LargeFile};
use crate::cleaner::{self, CleanOptions, CleanTarget, Progress, Risk};
use crate::config::Config;
use crate::history::{self, Stats as HistoryStats};
use crate::theme::{self, Theme, THEMES};

/// 后台线程 → UI 的消息。
pub enum BgMsg {
    TargetsReady(Vec<CleanTarget>),
    TargetSize { id: usize, size: u64, count: u64 },
    ScanDone,
    DiskInfo(DiskInfo),
    DirSize(DirSize),
    AnalyzeProgress { done: usize, total: usize },
    LargeFiles(Vec<LargeFile>),
    AnalyzeDone,
    CleanStarted { id: usize },
    CleanProgress { files: u64, freed: u64 },
    CleanTargetDone { id: usize, freed: u64, failed: u64 },
    CleanFinished {
        freed: u64,
        files: u64,
        failed: u64,
        dry_run: bool,
        cancelled: bool,
        errors: Vec<String>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tab {
    Analyze,
    Clean,
}

#[derive(Clone)]
pub enum TargetStatus {
    Waiting,
    Ready,
    Cleaning,
    Done(u64),
    Failed,
}

pub struct TargetState {
    pub target: CleanTarget,
    pub selected: bool,
    pub size: Option<u64>,
    pub count: u64,
    pub status: TargetStatus,
}

pub enum Modal {
    None,
    Confirm,
    ThemePicker { cursor: usize },
    Report {
        freed: u64,
        failed: u64,
        dry_run: bool,
        cancelled: bool,
        errors: Vec<String>,
    },
    Help,
}

pub struct CleanProgressInfo {
    pub name: String,
    pub files: u64,
    pub freed: u64,
}

pub struct App {
    /// 启动页：任意键进入主界面
    pub splash: bool,
    pub tab: Tab,
    pub theme_idx: usize,
    pub config: Config,
    pub dry_run: bool,

    // 分析页
    pub disk: Option<DiskInfo>,
    pub dirs: Vec<DirSize>,
    pub large: Vec<LargeFile>,
    pub analyze_done: bool,
    pub analyze_progress: (usize, usize),
    pub analyze_cursor: usize,
    pub history: HistoryStats,

    // 清理页
    pub targets: Vec<TargetState>,
    pub clean_cursor: usize,
    pub scan_done: bool,
    pub cleaning: bool,
    pub clean_progress: Option<CleanProgressInfo>,
    pub clean_done_freed: u64,
    pub clean_expected: u64,
    pub clean_cancel: Arc<AtomicBool>,

    pub modal: Modal,
    pub status_msg: Option<(String, Instant)>,
    pub should_quit: bool,

    pub tx: Sender<BgMsg>,
    pub rx: Receiver<BgMsg>,
}

impl App {
    pub fn new(config: Config) -> Self {
        let (tx, rx) = mpsc::channel();
        let theme_idx = theme::find(&config.theme).unwrap_or(0);
        let dry_run = config.dry_run;
        let app = Self {
            splash: true,
            tab: Tab::Analyze,
            theme_idx,
            config,
            dry_run,
            disk: None,
            dirs: Vec::new(),
            large: Vec::new(),
            analyze_done: false,
            analyze_progress: (0, 0),
            analyze_cursor: 0,
            history: history::stats(&history::load()),
            targets: Vec::new(),
            clean_cursor: 0,
            scan_done: false,
            cleaning: false,
            clean_progress: None,
            clean_done_freed: 0,
            clean_expected: 0,
            clean_cancel: Arc::new(AtomicBool::new(false)),
            modal: Modal::None,
            status_msg: None,
            should_quit: false,
            tx,
            rx,
        };
        app.spawn_scan();
        app.spawn_analyze();
        app
    }

    /// 当前生效主题：主题选择弹窗打开时实时预览悬停项。
    pub fn theme(&self) -> &'static Theme {
        if let Modal::ThemePicker { cursor } = self.modal {
            &THEMES[cursor]
        } else {
            &THEMES[self.theme_idx]
        }
    }

    pub fn set_status(&mut self, msg: impl Into<String>) {
        self.status_msg = Some((msg.into(), Instant::now()));
    }

    fn skip_recent(&self) -> Duration {
        Duration::from_secs(self.config.skip_recent_hours * 3600)
    }

    fn spawn_scan(&self) {
        let tx = self.tx.clone();
        let skip = self.skip_recent();
        thread::spawn(move || {
            let provider = cleaner::current();
            let targets = provider.targets();
            let _ = tx.send(BgMsg::TargetsReady(targets.clone()));
            for t in &targets {
                let (size, count) = cleaner::common::scan_target(t, skip);
                let _ = tx.send(BgMsg::TargetSize { id: t.id, size, count });
            }
            let _ = tx.send(BgMsg::ScanDone);
        });
    }

    fn spawn_analyze(&self) {
        let tx = self.tx.clone();
        let Some(home) = dirs::home_dir() else { return };
        thread::spawn(move || analyzer::run(home, tx));
    }

    pub fn rescan(&mut self) {
        if self.cleaning {
            self.set_status("清理进行中，无法重扫");
            return;
        }
        match self.tab {
            Tab::Clean => {
                for ts in &mut self.targets {
                    ts.size = None;
                    ts.count = 0;
                    ts.status = TargetStatus::Waiting;
                }
                self.scan_done = false;
                self.spawn_scan();
                self.set_status("重新扫描清理项…");
            }
            Tab::Analyze => {
                self.dirs.clear();
                self.large.clear();
                self.analyze_done = false;
                self.analyze_progress = (0, 0);
                self.analyze_cursor = 0;
                self.spawn_analyze();
                self.set_status("重新分析磁盘…");
            }
        }
    }

    pub fn move_cursor(&mut self, delta: i32) {
        let (len, cursor) = match self.tab {
            Tab::Analyze => (self.dirs.len(), &mut self.analyze_cursor),
            Tab::Clean => (self.targets.len(), &mut self.clean_cursor),
        };
        if len == 0 {
            return;
        }
        let next = (*cursor as i32 + delta).clamp(0, len as i32 - 1);
        *cursor = next as usize;
    }

    pub fn toggle_select(&mut self) {
        if self.tab != Tab::Clean || self.cleaning {
            return;
        }
        if let Some(ts) = self.targets.get_mut(self.clean_cursor) {
            ts.selected = !ts.selected;
        }
    }

    pub fn select_all_safe(&mut self) {
        if self.tab != Tab::Clean || self.cleaning {
            return;
        }
        for ts in &mut self.targets {
            if ts.target.risk == Risk::Safe {
                ts.selected = true;
            }
        }
        self.set_status("已全选安全项");
    }

    pub fn selected_total(&self) -> u64 {
        self.targets
            .iter()
            .filter(|t| t.selected)
            .map(|t| t.size.unwrap_or(0))
            .sum()
    }

    pub fn selected_files(&self) -> u64 {
        self.targets
            .iter()
            .filter(|t| t.selected)
            .map(|t| t.count)
            .sum()
    }

    pub fn selected_count(&self) -> usize {
        self.targets.iter().filter(|t| t.selected).count()
    }

    pub fn open_confirm(&mut self) {
        if self.tab != Tab::Clean || self.cleaning {
            return;
        }
        let ready = self
            .targets
            .iter()
            .any(|t| t.selected && t.size.is_some());
        if !ready {
            self.set_status("请先勾选已知大小的清理项");
            return;
        }
        self.modal = Modal::Confirm;
    }

    pub fn confirm_clean(&mut self) {
        let selected: Vec<(CleanTarget, u64)> = self
            .targets
            .iter()
            .filter(|t| t.selected && t.size.is_some())
            .map(|t| (t.target.clone(), t.size.unwrap()))
            .collect();
        if selected.is_empty() {
            self.modal = Modal::None;
            return;
        }

        self.clean_cancel = Arc::new(AtomicBool::new(false));
        let cancel = self.clean_cancel.clone();
        let dry_run = self.dry_run;
        let opts = CleanOptions {
            dry_run,
            skip_recent: self.skip_recent(),
            cancel: cancel.clone(),
        };
        let tx = self.tx.clone();

        self.cleaning = true;
        self.clean_done_freed = 0;
        self.clean_progress = None;
        self.clean_expected = selected.iter().map(|(_, s)| s).sum();
        self.modal = Modal::None;

        thread::spawn(move || {
            let provider = cleaner::current();
            let mut freed_total = 0u64;
            let mut failed_total = 0u64;
            let mut files_total = 0u64;
            let mut errors: Vec<String> = Vec::new();
            for (t, size) in &selected {
                if cancel.load(Ordering::Relaxed) {
                    break;
                }
                let _ = tx.send(BgMsg::CleanStarted { id: t.id });
                let tx2 = tx.clone();
                let mut cb = move |p: Progress| {
                    let _ = tx2.send(BgMsg::CleanProgress { files: p.files, freed: p.freed });
                };
                let out = provider.clean(t, &opts, *size, &mut cb);
                freed_total += out.freed;
                failed_total += out.failed;
                files_total += out.files;
                errors.extend(out.errors);
                let _ = tx.send(BgMsg::CleanTargetDone {
                    id: t.id,
                    freed: out.freed,
                    failed: out.failed,
                });
            }
            errors.truncate(20);
            let _ = tx.send(BgMsg::CleanFinished {
                freed: freed_total,
                files: files_total,
                failed: failed_total,
                dry_run,
                cancelled: cancel.load(Ordering::Relaxed),
                errors,
            });
        });
    }

    pub fn cancel_clean(&mut self) {
        self.clean_cancel.store(true, Ordering::Relaxed);
        self.set_status("正在取消清理…");
    }

    pub fn toggle_dry_run(&mut self) {
        self.dry_run = !self.dry_run;
        self.config.dry_run = self.dry_run;
        let _ = self.config.save();
        self.set_status(if self.dry_run {
            "预览模式：开（只统计不删除）"
        } else {
            "预览模式：关（将真实删除！）"
        });
    }

    pub fn apply_theme(&mut self, idx: usize) {
        self.theme_idx = idx;
        self.config.theme = THEMES[idx].name.into();
        let _ = self.config.save();
        self.set_status(format!("已应用主题 {}（已保存）", THEMES[idx].name));
    }

    pub fn handle_msg(&mut self, msg: BgMsg) {
        match msg {
            BgMsg::TargetsReady(targets) => {
                self.targets = targets
                    .into_iter()
                    .map(|target| TargetState {
                        target,
                        selected: false,
                        size: None,
                        count: 0,
                        status: TargetStatus::Waiting,
                    })
                    .collect();
                self.clean_cursor = self.clean_cursor.min(self.targets.len().saturating_sub(1));
            }
            BgMsg::TargetSize { id, size, count } => {
                if let Some(ts) = self.targets.iter_mut().find(|t| t.target.id == id) {
                    ts.size = Some(size);
                    ts.count = count;
                    if matches!(ts.status, TargetStatus::Waiting) {
                        ts.status = TargetStatus::Ready;
                    }
                }
            }
            BgMsg::ScanDone => self.scan_done = true,
            BgMsg::DiskInfo(d) => self.disk = Some(d),
            BgMsg::DirSize(d) => {
                self.dirs.push(d);
                self.dirs.sort_by(|a, b| b.size.cmp(&a.size));
                self.analyze_cursor = self.analyze_cursor.min(self.dirs.len().saturating_sub(1));
            }
            BgMsg::AnalyzeProgress { done, total } => self.analyze_progress = (done, total),
            BgMsg::LargeFiles(files) => self.large = files,
            BgMsg::AnalyzeDone => self.analyze_done = true,
            BgMsg::CleanStarted { id } => {
                if let Some(ts) = self.targets.iter_mut().find(|t| t.target.id == id) {
                    ts.status = TargetStatus::Cleaning;
                    self.clean_progress = Some(CleanProgressInfo {
                        name: ts.target.name.clone(),
                        files: 0,
                        freed: 0,
                    });
                }
            }
            BgMsg::CleanProgress { files, freed } => {
                if let Some(p) = &mut self.clean_progress {
                    p.files = files;
                    p.freed = freed;
                }
            }
            BgMsg::CleanTargetDone { id, freed, failed } => {
                if let Some(ts) = self.targets.iter_mut().find(|t| t.target.id == id) {
                    ts.status = if failed > 0 && freed == 0 {
                        TargetStatus::Failed
                    } else {
                        TargetStatus::Done(freed)
                    };
                }
                self.clean_done_freed += freed;
                self.clean_progress = None;
            }
            BgMsg::CleanFinished { freed, files, failed, dry_run, cancelled, errors } => {
                self.cleaning = false;
                self.clean_progress = None;
                if !dry_run && !cancelled {
                    history::append(freed, files, false);
                    self.history = history::stats(&history::load());
                }
                self.modal = Modal::Report { freed, failed, dry_run, cancelled, errors };
            }
        }
    }
}