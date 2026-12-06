//! 清理历史：JSONL 追加写入 + 读取统计（统计只计真实清理）。

use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

/// 单次清理记录。
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Record {
    /// Unix 时间戳（秒）
    pub ts: u64,
    pub freed: u64,
    pub files: u64,
    pub dry_run: bool,
}

/// 真实清理的汇总统计。
#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub total_freed: u64,
    pub count: usize,
    pub last_ts: Option<u64>,
    /// 最近 8 次真实清理的释放量（旧 → 新）
    pub recent: Vec<u64>,
}

/// 默认历史文件：~/.local/share/pleco/history.jsonl
pub fn default_path() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join(".local/share/pleco/history.jsonl"))
}

/// 追加一条记录（尽力而为，失败不影响主流程）。
pub fn append(freed: u64, files: u64, dry_run: bool) {
    let Some(path) = default_path() else { return };
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let _ = append_to(&path, Record { ts, freed, files, dry_run });
}

pub fn append_to(path: &Path, rec: Record) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut f = OpenOptions::new().create(true).append(true).open(path)?;
    writeln!(f, "{}", serde_json::to_string(&rec).unwrap())
}

/// 读取全部记录，跳过损坏行。
pub fn load_from(path: &Path) -> Vec<Record> {
    let Ok(f) = fs::File::open(path) else {
        return Vec::new();
    };
    BufReader::new(f)
        .lines()
        .map_while(Result::ok)
        .filter_map(|l| serde_json::from_str(&l).ok())
        .collect()
}

pub fn load() -> Vec<Record> {
    default_path().map(|p| load_from(&p)).unwrap_or_default()
}

/// 汇总统计：只计 dry_run=false 的真实清理。
pub fn stats(records: &[Record]) -> Stats {
    let mut s = Stats::default();
    for r in records.iter().filter(|r| !r.dry_run) {
        s.total_freed += r.freed;
        s.count += 1;
        s.last_ts = Some(s.last_ts.map_or(r.ts, |t| t.max(r.ts)));
        s.recent.push(r.freed);
    }
    if s.recent.len() > 8 {
        s.recent.drain(..s.recent.len() - 8);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.jsonl");
        append_to(&path, Record { ts: 1, freed: 100, files: 2, dry_run: false }).unwrap();
        append_to(&path, Record { ts: 2, freed: 50, files: 1, dry_run: true }).unwrap();
        let recs = load_from(&path);
        assert_eq!(recs.len(), 2);
        assert_eq!(recs[0].freed, 100);
        assert!(recs[1].dry_run);
    }

    #[test]
    fn stats_only_real_cleans() {
        let recs = vec![
            Record { ts: 1, freed: 100, files: 1, dry_run: false },
            Record { ts: 2, freed: 999, files: 9, dry_run: true },
            Record { ts: 3, freed: 200, files: 2, dry_run: false },
        ];
        let s = stats(&recs);
        assert_eq!(s.total_freed, 300);
        assert_eq!(s.count, 2);
        assert_eq!(s.last_ts, Some(3));
        assert_eq!(s.recent, vec![100, 200]);
    }

    #[test]
    fn recent_keeps_last_8() {
        let recs: Vec<Record> = (0..12)
            .map(|i| Record { ts: i, freed: i * 10, files: 1, dry_run: false })
            .collect();
        let s = stats(&recs);
        assert_eq!(s.recent, vec![40, 50, 60, 70, 80, 90, 100, 110]);
    }

    #[test]
    fn load_skips_corrupt_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("h.jsonl");
        fs::write(
            &path,
            "{\"ts\":1,\"freed\":5,\"files\":1,\"dry_run\":false}\nnot json\n\n",
        )
        .unwrap();
        let recs = load_from(&path);
        assert_eq!(recs.len(), 1);
    }
}
