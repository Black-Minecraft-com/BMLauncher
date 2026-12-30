use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::launcher::launcher_log;

const DAY: Duration = Duration::from_secs(86_400);

struct Rule {
    folder: &'static str,
    ours: fn(&str) -> bool,
    keep_always: usize,
    keep_most: usize,
    keep_for: Duration,
    max_bytes: u64,
}

const RULES: [Rule; 3] = [
    Rule { folder: "logs", ours: is_dated_log, keep_always: 5, keep_most: 40, keep_for: Duration::from_secs(30 * DAY.as_secs()), max_bytes: 100 * 1024 * 1024 },
    Rule { folder: "logs", ours: is_debug_archive, keep_always: 2, keep_most: 5, keep_for: Duration::from_secs(30 * DAY.as_secs()), max_bytes: 100 * 1024 * 1024 },
    Rule { folder: "crash-reports", ours: is_crash_report, keep_always: 5, keep_most: 30, keep_for: Duration::from_secs(60 * DAY.as_secs()), max_bytes: 100 * 1024 * 1024 },
];

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit())
}

fn is_dated_log(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".log.gz") else { return false };
    let parts: Vec<&str> = stem.split('-').collect();
    parts.len() == 4 && [4, 2, 2].iter().zip(&parts).all(|(len, part)| part.len() == *len) && parts.iter().all(|part| digits(part))
}

fn is_debug_archive(name: &str) -> bool {
    name.strip_prefix("debug-").and_then(|rest| rest.strip_suffix(".log.gz")).is_some_and(|rest| rest.split('-').all(digits))
}

fn is_crash_report(name: &str) -> bool {
    name.starts_with("crash-") && name.ends_with(".txt")
}

pub fn spare(game_dir: &Path) -> Vec<(PathBuf, u64)> {
    RULES
        .iter()
        .filter(|rule| game_dir.join(rule.folder).symlink_metadata().is_ok_and(|meta| meta.is_dir()))
        .flat_map(|rule| {
            std::fs::read_dir(game_dir.join(rule.folder))
                .into_iter()
                .flatten()
                .flatten()
                .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
                .filter(|entry| entry.file_name().to_str().is_some_and(rule.ours))
                .map(|entry| (entry.path(), entry.metadata().map(|meta| meta.len()).unwrap_or(0)))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn sweep_folder(game_dir: &Path, rule: &Rule, now: SystemTime) -> (usize, u64) {
    let dir = game_dir.join(rule.folder);
    if !dir.symlink_metadata().is_ok_and(|meta| meta.is_dir()) {
        return (0, 0);
    }
    let Ok(entries) = std::fs::read_dir(&dir) else { return (0, 0) };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = entries
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_file()))
        .filter(|entry| entry.file_name().to_str().is_some_and(rule.ours))
        .filter_map(|entry| {
            let meta = entry.metadata().ok()?;
            Some((meta.modified().ok()?, meta.len(), entry.path()))
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    let (mut kept, mut gone, mut freed) = (0u64, 0usize, 0u64);
    for (index, (modified, size, path)) in files.iter().enumerate() {
        let old = now.duration_since(*modified).is_ok_and(|age| age > rule.keep_for);
        let extra = index >= rule.keep_most || kept + size > rule.max_bytes;
        if index >= rule.keep_always && (old || extra) && std::fs::remove_file(path).is_ok() {
            gone += 1;
            freed += size;
        } else {
            kept += size;
        }
    }
    (gone, freed)
}

fn sweep(game_dir: &Path, now: SystemTime) -> (usize, u64) {
    RULES.iter().map(|rule| sweep_folder(game_dir, rule, now)).fold((0, 0), |sum, one| (sum.0 + one.0, sum.1 + one.1))
}

pub fn sweep_before_launch(game_dir: PathBuf) {
    std::thread::spawn(move || {
        let (gone, freed) = sweep(&game_dir, SystemTime::now());
        if gone > 0 {
            launcher_log::append_line(&format!("Старые логи сборки: удалено {gone}, освобождено {:.1} МБ", freed as f64 / 1_048_576.0));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    struct Home(PathBuf);

    impl Home {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("bm-old-logs-{name}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(dir.join("logs")).unwrap();
            fs::create_dir_all(dir.join("crash-reports")).unwrap();
            Self(dir)
        }

        fn put(&self, rel: &str, days: u64, size: u64) {
            let path = self.0.join(rel);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            let file = fs::File::create(&path).unwrap();
            file.set_len(size).unwrap();
            file.set_modified(SystemTime::now() - DAY * days as u32).unwrap();
        }

        fn has(&self, rel: &str) -> bool {
            self.0.join(rel).exists()
        }

        fn count(&self, folder: &str) -> usize {
            fs::read_dir(self.0.join(folder)).unwrap().count()
        }

        fn sweep(&self) -> (usize, u64) {
            sweep(&self.0, SystemTime::now())
        }
    }

    impl Drop for Home {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn touches_only_dated_archives() {
        let home = Home::new("names");
        let mine = ["logs/latest.log", "logs/debug.log", "logs/notes.txt", "logs/my-server.log.gz", "logs/2024-01-01.log.gz", "logs/2024-01-01-1.log", "logs/telemetry/2024-01-01-1.log.gz", "crash-reports/readme.md", "saves/World/level.dat", "saves/World/logs/2024-01-01-1.log.gz", "screenshots/2024-01-01-1.log.gz", "options.txt"];
        for rel in mine {
            home.put(rel, 900, 10);
        }
        for n in 1..=9 {
            home.put(&format!("logs/2024-01-0{n}-1.log.gz"), 500 - n, 10);
            home.put(&format!("crash-reports/crash-2024-01-0{n}_10.00.00-client.txt"), 500 - n, 10);
        }
        assert_eq!(home.sweep(), (8, 80));
        for rel in mine {
            assert!(home.has(rel), "{rel}");
        }
        assert!(home.has("logs/2024-01-09-1.log.gz") && home.has("logs/2024-01-05-1.log.gz") && !home.has("logs/2024-01-04-1.log.gz"));
        assert_eq!(home.sweep(), (0, 0));
    }

    #[test]
    fn fresh_logs_stay_until_there_are_too_many() {
        let home = Home::new("many");
        for n in 0..60 {
            home.put(&format!("logs/2026-12-24-{n}.log.gz"), 1, 10);
        }
        assert_eq!(home.sweep().0, 20);
        assert_eq!(home.count("logs"), 40);
    }

    #[test]
    fn huge_logs_go_even_when_fresh() {
        let home = Home::new("huge");
        for n in 0..9 {
            home.put(&format!("logs/2026-12-1{n}-1.log.gz"), 10 - n, 30 * 1024 * 1024);
        }
        assert_eq!(home.sweep().0, 4);
        assert!(home.has("logs/2026-12-18-1.log.gz") && !home.has("logs/2026-12-10-1.log.gz"));
    }

    #[test]
    fn a_missing_folder_is_fine() {
        assert_eq!(sweep(Path::new("no-such-instance"), SystemTime::now()), (0, 0));
    }
}
