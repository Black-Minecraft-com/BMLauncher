use super::config::{Marks, Rules};
use super::naming::CopyName;

const RETRY_SECS: i64 = 30 * 60;
const DAY: i64 = 24 * 3600;

fn passed(since: Option<i64>, need: i64, now: i64) -> bool {
    since.is_none_or(|t| t > now || now - t >= need)
}

pub fn due(rules: &Rules, marks: &Marks, now: i64) -> bool {
    if marks.last_error.is_some() && !passed(marks.last_try, RETRY_SECS, now) {
        return false;
    }
    marks.pending || (rules.by_interval && passed(marks.last_ok, i64::from(rules.every_hours) * 3600, now))
}

pub fn due_after_game(rules: &Rules, marks: &Marks, now: i64) -> bool {
    marks.pending || due(rules, marks, now) || (rules.after_game && passed(marks.last_ok, i64::from(rules.min_gap_minutes) * 60, now))
}

pub fn next_at(rules: &Rules, marks: &Marks, now: i64) -> Option<i64> {
    if !rules.by_interval && !marks.pending {
        return None;
    }
    if marks.last_error.is_some() {
        return marks.last_try.map(|t| (t + RETRY_SECS).max(now));
    }
    if marks.pending {
        return Some(now);
    }
    Some(marks.last_ok.map_or(now, |t| (t + i64::from(rules.every_hours) * 3600).max(now)))
}

pub fn stale(files: &[String], fresh: &CopyName, rules: &Rules, now: i64) -> Vec<String> {
    let fresh_file = fresh.file();
    if !files.contains(&fresh_file) {
        return Vec::new();
    }
    let mut mine: Vec<(i64, &String)> = files
        .iter()
        .filter_map(|f| CopyName::parse(f).filter(|n| n.same_source(fresh)).map(|n| (n.at, f)))
        .filter(|(_, f)| **f != fresh_file)
        .collect();
    mine.sort_by(|a, b| b.cmp(a));
    let room = (rules.keep_last as usize).saturating_sub(1);
    mine.iter()
        .enumerate()
        .filter(|(i, (at, _))| {
            let extra = rules.keep_last > 0 && *i >= room;
            let old = rules.keep_days > 0 && now - at > i64::from(rules.keep_days) * DAY;
            extra || old
        })
        .map(|(_, (_, f))| f.to_string())
        .collect()
}
