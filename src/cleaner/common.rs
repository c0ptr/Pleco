//! 跨平台共享的安全扫描/删除逻辑。
//!
//! 安全约束：
//! - 只处理白名单路径内的内容，绝不删除根目录本身
//! - 不跟随符号链接（链接本身可删，链接指向的内容不动）
//! - 可跳过最近修改的文件；单文件失败只记录不中断
//! - dry_run 模式只统计不删除

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use walkdir::WalkDir;

use super::{CleanAction, CleanOptions, CleanOutcome, CleanTarget, FileFilter, Progress};

fn excluded(target: &CleanTarget, path: &Path) -> bool {
    target.exclude.iter().any(|ex| path.starts_with(ex))
}

fn is_recent(md: &fs::Metadata, window: Duration) -> bool {
    md.modified()
        .ok()
        .and_then(|t| t.elapsed().ok())
        .map(|e| e < window)
        .unwrap_or(false)
}

/// 判断一个文件是否属于可清理范围。
fn accept_file(target: &CleanTarget, md: &fs::Metadata, opts_recent: Duration) -> bool {
    if target.skip_recent && is_recent(md, opts_recent) {
        return false;
    }
    match target.filter {
        FileFilter::None => true,
        FileFilter::TmpStale => {
            use std::os::unix::fs::MetadataExt;
            let uid = unsafe { libc::getuid() };
            if md.uid() != uid {
                return false;
            }
            let now = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            now - md.atime() > 7 * 24 * 3600
        }
    }
}

/// 扫描目标可清理大小与文件数。
pub fn scan_target(target: &CleanTarget, skip_recent: Duration) -> (u64, u64) {
    let mut size = 0u64;
    let mut count = 0u64;
    for root in &target.paths {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_entry(|e| !excluded(target, e.path()))
        {
            let Ok(entry) = entry else { continue };
            if !entry.file_type().is_file() {
                continue;
            }
            let Ok(md) = entry.metadata() else { continue };
            if accept_file(target, &md, skip_recent) {
                size += md.len();
                count += 1;
            }
        }
    }
    (size, count)
}

pub fn clean_target(
    target: &CleanTarget,
    opts: &CleanOptions,
    scanned_size: u64,
    on_progress: &mut dyn FnMut(Progress),
) -> CleanOutcome {
    match &target.action {
        CleanAction::DeleteContents => delete_contents(target, opts, on_progress),
        CleanAction::SudoCommand { program, args } => {
            run_sudo(program, args, opts, scanned_size)
        }
    }
}

/// 删除白名单目录的内容，保留目录本身。
fn delete_contents(
    target: &CleanTarget,
    opts: &CleanOptions,
    on_progress: &mut dyn FnMut(Progress),
) -> CleanOutcome {
    let mut out = CleanOutcome::default();
    for root in &target.paths {
        // 安全护栏：拒绝相对路径与文件系统根
        if !root.is_absolute() || root.parent().is_none() {
            out.failed += 1;
            out.errors.push(format!("拒绝不安全路径: {}", root.display()));
            continue;
        }
        if !root.exists() {
            continue;
        }
        let Ok(rd) = fs::read_dir(root) else {
            out.failed += 1;
            out.errors.push(format!("无法读取: {}", root.display()));
            continue;
        };
        for entry in rd.flatten() {
            if opts.cancel.load(Ordering::Relaxed) {
                return out;
            }
            let path = entry.path();
            if excluded(target, &path) {
                continue;
            }
            delete_recursive(&path, target, opts, &mut out, on_progress);
        }
    }
    on_progress(Progress { files: out.files, freed: out.freed });
    out
}

fn delete_recursive(
    path: &Path,
    target: &CleanTarget,
    opts: &CleanOptions,
    out: &mut CleanOutcome,
    on_progress: &mut dyn FnMut(Progress),
) {
    if opts.cancel.load(Ordering::Relaxed) {
        return;
    }
    // symlink_metadata：不跟随符号链接
    let Ok(md) = fs::symlink_metadata(path) else {
        out.failed += 1;
        return;
    };
    if md.is_dir() {
        if let Ok(rd) = fs::read_dir(path) {
            for child in rd.flatten() {
                delete_recursive(&child.path(), target, opts, out, on_progress);
            }
        }
        // 目录可能因保留了新文件而非空，删除失败静默忽略
        if !opts.dry_run {
            let _ = fs::remove_dir(path);
        }
        return;
    }
    if !accept_file(target, &md, opts.skip_recent) {
        return;
    }
    let len = md.len();
    if opts.dry_run {
        out.freed += len;
        out.files += 1;
    } else {
        match fs::remove_file(path) {
            Ok(()) => {
                out.freed += len;
                out.files += 1;
            }
            Err(e) => {
                out.failed += 1;
                if out.errors.len() < 20 {
                    out.errors.push(format!("{}: {}", path.display(), e));
                }
            }
        }
    }
    if out.files % 100 == 0 {
        on_progress(Progress { files: out.files, freed: out.freed });
    }
}

/// sudo 项：用 sudo -n（非交互）。凭证缺失时失败并提示，不在 TUI 里弹密码框。
fn run_sudo(
    program: &str,
    args: &[String],
    opts: &CleanOptions,
    scanned_size: u64,
) -> CleanOutcome {
    let mut out = CleanOutcome::default();
    if opts.dry_run {
        out.freed = scanned_size;
        return out;
    }
    let mut cmd = Command::new("sudo");
    cmd.arg("-n").arg(program).args(args);
    match cmd.output() {
        Ok(o) if o.status.success() => {
            out.freed = scanned_size; // 命令类清理只能给估算值
        }
        Ok(o) => {
            out.failed += 1;
            let stderr = String::from_utf8_lossy(&o.stderr);
            out.errors.push(format!(
                "sudo {} 失败（可先在终端运行 sudo -v 缓存凭证）: {}",
                program,
                stderr.trim()
            ));
        }
        Err(e) => {
            out.failed += 1;
            out.errors.push(format!("无法执行 sudo {}: {}", program, e));
        }
    }
    out
}

/// 构造目标的辅助函数。
pub(super) fn make_target(
    id: usize,
    name: &str,
    paths: Vec<PathBuf>,
    exclude: Vec<PathBuf>,
    risk: super::Risk,
    skip_recent: bool,
) -> CleanTarget {
    let desc = paths
        .first()
        .map(|p| crate::util::tilde(p))
        .unwrap_or_else(|| "—".into());
    CleanTarget {
        id,
        name: name.into(),
        desc,
        paths,
        exclude,
        risk,
        skip_recent,
        filter: FileFilter::None,
        action: CleanAction::DeleteContents,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cleaner::{CleanAction, FileFilter, Risk};
    use std::sync::atomic::AtomicBool;
    use std::sync::Arc;
    use std::time::Duration;
    use tempfile::tempdir;

    fn opts(dry_run: bool) -> CleanOptions {
        CleanOptions {
            dry_run,
            skip_recent: Duration::from_secs(24 * 3600),
            cancel: Arc::new(AtomicBool::new(false)),
        }
    }

    fn target(root: &Path, skip_recent: bool) -> CleanTarget {
        CleanTarget {
            id: 0,
            name: "test".into(),
            desc: String::new(),
            paths: vec![root.to_path_buf()],
            exclude: vec![],
            risk: Risk::Safe,
            skip_recent,
            filter: FileFilter::None,
            action: CleanAction::DeleteContents,
        }
    }

    fn write(path: &Path, bytes: usize, old: bool) {
        if let Some(p) = path.parent() {
            fs::create_dir_all(p).unwrap();
        }
        fs::write(path, vec![b'x'; bytes]).unwrap();
        if old {
            let f = fs::File::options().write(true).open(path).unwrap();
            f.set_modified(SystemTime::now() - Duration::from_secs(48 * 3600))
                .unwrap();
        }
    }

    #[test]
    fn scan_skips_recent_files() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("old.bin"), 100, true);
        write(&dir.path().join("new.bin"), 50, false);
        let t = target(dir.path(), true);
        let (size, count) = scan_target(&t, Duration::from_secs(24 * 3600));
        assert_eq!((size, count), (100, 1));
        let t2 = target(dir.path(), false);
        let (size2, count2) = scan_target(&t2, Duration::from_secs(24 * 3600));
        assert_eq!((size2, count2), (150, 2));
    }

    #[test]
    fn dry_run_deletes_nothing() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("a.bin"), 10, true);
        let t = target(dir.path(), false);
        let out = clean_target(&t, &opts(true), 0, &mut |_| {});
        assert_eq!(out.freed, 10);
        assert!(dir.path().join("a.bin").exists());
    }

    #[test]
    fn real_delete_keeps_root_and_respects_exclude() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("a.bin"), 10, true);
        write(&dir.path().join("sub/b.bin"), 20, true);
        write(&dir.path().join("keep/c.bin"), 30, true);
        let mut t = target(dir.path(), false);
        t.exclude = vec![dir.path().join("keep")];
        let out = clean_target(&t, &opts(false), 0, &mut |_| {});
        assert_eq!(out.freed, 30);
        assert_eq!(out.failed, 0);
        assert!(dir.path().exists()); // 根目录保留
        assert!(!dir.path().join("a.bin").exists());
        assert!(!dir.path().join("sub").exists());
        assert!(dir.path().join("keep/c.bin").exists());
    }

    #[test]
    fn symlink_target_not_followed() {
        let dir = tempdir().unwrap();
        let outside = dir.path().join("outside");
        write(&outside, 42, true);
        let root = dir.path().join("root");
        fs::create_dir_all(&root).unwrap();
        std::os::unix::fs::symlink(&outside, root.join("link")).unwrap();
        let t = target(&root, false);
        let out = clean_target(&t, &opts(false), 0, &mut |_| {});
        assert!(outside.exists(), "符号链接指向的文件不能被删除");
        assert!(!root.join("link").exists());
        assert_eq!(out.failed, 0);
    }

    #[test]
    fn cancel_stops_deletion() {
        let dir = tempdir().unwrap();
        write(&dir.path().join("a.bin"), 10, true);
        let t = target(dir.path(), false);
        let o = opts(false);
        o.cancel.store(true, Ordering::Relaxed);
        let out = clean_target(&t, &o, 0, &mut |_| {});
        assert_eq!(out.files, 0);
        assert!(dir.path().join("a.bin").exists());
    }
}