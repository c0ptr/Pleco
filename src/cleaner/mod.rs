//! 清理模块：平台逻辑各自独立，编译期选择实现。

pub mod common;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "linux")]
mod linux;

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    Safe,
    NeedsSudo,
}

/// 清理动作：删除目录内容（保留目录本身），或执行需要 sudo 的命令。
#[derive(Clone)]
pub enum CleanAction {
    DeleteContents,
    SudoCommand { program: String, args: Vec<String> },
}

/// 额外的文件过滤规则。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileFilter {
    None,
    /// /tmp：仅当前用户拥有且 7 天未访问的文件
    TmpStale,
}

#[derive(Clone)]
pub struct CleanTarget {
    pub id: usize,
    pub name: String,
    pub desc: String,
    /// 白名单路径：扫描与删除只发生在这里面
    pub paths: Vec<PathBuf>,
    /// 扫描/删除时跳过的子路径（避免与其他清理项重复计算）
    pub exclude: Vec<PathBuf>,
    pub risk: Risk,
    /// 是否跳过最近修改过的文件
    pub skip_recent: bool,
    pub filter: FileFilter,
    pub action: CleanAction,
}

pub struct CleanOptions {
    pub dry_run: bool,
    pub skip_recent: Duration,
    pub cancel: Arc<AtomicBool>,
}

#[derive(Clone, Copy)]
pub struct Progress {
    pub files: u64,
    pub freed: u64,
}

#[derive(Default)]
pub struct CleanOutcome {
    pub freed: u64,
    pub files: u64,
    pub failed: u64,
    pub errors: Vec<String>,
}

pub trait CleanProvider: Send {
    fn targets(&self) -> Vec<CleanTarget>;

    fn clean(
        &self,
        target: &CleanTarget,
        opts: &CleanOptions,
        scanned_size: u64,
        on_progress: &mut dyn FnMut(Progress),
    ) -> CleanOutcome {
        common::clean_target(target, opts, scanned_size, on_progress)
    }
}

/// 编译期选择平台实现，公共代码里不写平台 if-else。
pub fn current() -> Box<dyn CleanProvider> {
    #[cfg(target_os = "macos")]
    return Box::new(macos::MacosProvider);
    #[cfg(target_os = "linux")]
    return Box::new(linux::LinuxProvider);
}