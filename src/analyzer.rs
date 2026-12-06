//! 磁盘分析：容量总览、Home 一级目录大小排行、大文件 Top N。
//! 在后台线程运行，通过消息通道增量回报，UI 不阻塞。

use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use walkdir::WalkDir;

use crate::app::BgMsg;

pub const LARGE_FILE_THRESHOLD: u64 = 100 * 1024 * 1024;
const LARGE_FILE_TOP: usize = 10;

#[derive(Clone, Copy)]
pub struct DiskInfo {
    pub total: u64,
    pub used: u64,
    pub free: u64,
}

#[derive(Clone)]
pub struct DirSize {
    pub name: String,
    pub size: u64,
}

#[derive(Clone)]
pub struct LargeFile {
    pub path: String,
    pub size: u64,
}

pub fn disk_info(path: &Path) -> Option<DiskInfo> {
    use std::os::unix::ffi::OsStrExt;
    let c = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let frsize = s.f_frsize as u64;
    let total = s.f_blocks as u64 * frsize;
    let free = s.f_bavail as u64 * frsize;
    let used = (s.f_blocks as u64).saturating_sub(s.f_bfree as u64) * frsize;
    Some(DiskInfo { total, used, free })
}

pub fn run(home: PathBuf, tx: Sender<BgMsg>) {
    if let Some(d) = disk_info(&home) {
        let _ = tx.send(BgMsg::DiskInfo(d));
    }

    let Ok(rd) = std::fs::read_dir(&home) else {
        let _ = tx.send(BgMsg::AnalyzeDone);
        return;
    };
    let entries: Vec<PathBuf> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .map(|e| e.path())
        .collect();
    let total = entries.len();
    let mut large: Vec<LargeFile> = Vec::new();

    for (i, path) in entries.iter().enumerate() {
        let mut size = 0u64;
        for entry in WalkDir::new(path).follow_links(false).into_iter().flatten() {
            if !entry.file_type().is_file() {
                continue;
            }
            let Ok(md) = entry.metadata() else { continue };
            size += md.len();
            if md.len() >= LARGE_FILE_THRESHOLD {
                large.push(LargeFile {
                    path: crate::util::tilde(entry.path()),
                    size: md.len(),
                });
            }
        }
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let _ = tx.send(BgMsg::DirSize(DirSize { name, size }));
        let _ = tx.send(BgMsg::AnalyzeProgress { done: i + 1, total });
    }

    large.sort_by(|a, b| b.size.cmp(&a.size));
    large.truncate(LARGE_FILE_TOP);
    let _ = tx.send(BgMsg::LargeFiles(large));
    let _ = tx.send(BgMsg::AnalyzeDone);
}