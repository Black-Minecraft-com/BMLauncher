use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::launcher::paths;

use super::diagnosis::{CrashKind, Diagnosis};
use super::steps::{Action, Step};

const KEEP: usize = 20;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Helped,
    Again,
    Another,
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub at: i64,
    pub times: u32,
    pub kind: CrashKind,
    pub what: String,
    mark: String,
    pub step: Option<Action>,
    pub target: Option<String>,
    pub mb: Option<u32>,
    pub by_itself: bool,
    pub outcome: Option<Outcome>,
}

impl Entry {
    fn waits(&self) -> bool {
        self.outcome.is_none() && self.step.is_some_and(|s| s != Action::CopyWorld)
    }

    fn was(&self, s: &Step) -> bool {
        self.step == Some(s.action) && self.target == s.file && self.mb == s.mb
    }
}

#[derive(Default, Serialize, Deserialize)]
pub(super) struct Journal(HashMap<String, Vec<Entry>>);

pub(super) fn mark_of(d: &Diagnosis) -> String {
    let parts = [&d.mod_id, &d.dependency_id, &d.path, &d.world];
    let who: Vec<&str> = parts.iter().filter_map(|p| p.as_deref()).collect();
    let who = if who.is_empty() { d.mod_file.clone().unwrap_or_default() } else { who.join("/") };
    format!("{:?}:{who}", d.kind)
}

impl Journal {
    pub(super) fn crashed(&mut self, d: &Diagnosis, at: i64) {
        let list = self.0.entry(d.row_id.clone()).or_default();
        let mark = mark_of(d);
        if let Some(last) = list.last_mut() {
            if last.waits() {
                last.outcome = Some(if last.mark == mark { Outcome::Again } else { Outcome::Another });
            } else if last.step.is_none() && last.mark == mark {
                last.at = at;
                last.times += 1;
                return;
            }
        }
        list.push(Entry { at, times: 1, kind: d.kind, what: d.label(), mark, step: None, target: None, mb: None, by_itself: false, outcome: None });
        let extra = list.len().saturating_sub(KEEP);
        list.drain(..extra);
    }

    pub(super) fn stepped(&mut self, row_id: &str, step: &Step, by_itself: bool) {
        let Some(last) = self.0.get_mut(row_id).and_then(|l| l.last_mut()) else { return };
        last.step = Some(step.action);
        last.target = step.file.clone();
        last.mb = step.mb;
        last.by_itself = by_itself;
    }

    pub(super) fn went_well(&mut self, row_id: &str) -> bool {
        match self.0.get_mut(row_id).and_then(|l| l.last_mut()) {
            Some(last) if last.waits() => {
                last.outcome = Some(Outcome::Helped);
                true
            }
            _ => false,
        }
    }

    pub(super) fn drop_failed(&self, d: &mut Diagnosis) {
        let mark = mark_of(d);
        let list = self.0.get(&d.row_id).map(Vec::as_slice).unwrap_or_default();
        let failed: Vec<&Entry> = list
            .iter()
            .rev()
            .filter(|e| e.mark == mark)
            .take_while(|e| e.outcome != Some(Outcome::Helped))
            .filter(|e| e.outcome == Some(Outcome::Again))
            .collect();
        d.tried = failed.len();
        d.steps.retain(|s| !failed.iter().any(|e| e.was(s)));
    }

    pub(super) fn history(&self, row_id: &str) -> Vec<Entry> {
        self.0.get(row_id).into_iter().flatten().rev().cloned().collect()
    }

    fn path() -> Option<PathBuf> {
        if cfg!(test) {
            return None;
        }
        paths::launcher_instances_dir().ok().map(|d| d.join("doctor.json"))
    }

    fn load() -> Self {
        Self::path().and_then(|p| std::fs::read(p).ok()).and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default()
    }

    fn save(&self) {
        let (Some(path), Ok(body)) = (Self::path(), serde_json::to_vec(self)) else { return };
        let tmp = path.with_extension("part");
        if std::fs::write(&tmp, body).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

static LOCK: Mutex<()> = Mutex::new(());

pub(super) fn read<T>(look: impl FnOnce(&Journal) -> T) -> T {
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    look(&Journal::load())
}

pub(super) fn change<T>(edit: impl FnOnce(&mut Journal) -> T) -> T {
    let _guard = LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let mut journal = Journal::load();
    let out = edit(&mut journal);
    journal.save();
    out
}

pub(crate) fn forget(row_id: &str) {
    change(|j| j.0.remove(row_id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::crash_doctor::diagnosis::{Finding, Sure};
    use crate::launcher::crash_doctor::exam::blank;

    fn step(action: Action, file: Option<&str>, mb: Option<u32>) -> Step {
        Step { action, file: file.map(str::to_string), name: None, also: Vec::new(), also_files: Vec::new(), version: None, mb, safe: false }
    }

    fn crash(id: &str) -> Diagnosis {
        let mut d = blank("row", Finding::by_mod(CrashKind::ModError, Sure::Sure, id));
        d.steps = vec![step(Action::ReplaceMod, Some("a.jar"), None), step(Action::DisableMod, Some("a.jar"), None)];
        d
    }

    #[test]
    fn step_that_did_not_help_is_not_offered_again() {
        let mut j = Journal::default();
        j.crashed(&crash("a"), 1);
        j.stepped("row", &crash("a").steps[0], false);
        j.crashed(&crash("a"), 2);
        let mut d = crash("a");
        j.drop_failed(&mut d);
        assert_eq!(d.tried, 1);
        assert_eq!(d.steps.iter().map(|s| s.action).collect::<Vec<_>>(), vec![Action::DisableMod]);
        j.stepped("row", &d.steps[0], false);
        assert!(j.went_well("row"));
        assert!(!j.went_well("row"));
        let mut later = crash("a");
        j.drop_failed(&mut later);
        assert_eq!((later.steps.len(), later.tried), (2, 0));
        let seen: Vec<_> = j.history("row").iter().map(|e| e.outcome).collect();
        assert_eq!(seen, vec![Some(Outcome::Helped), Some(Outcome::Again)]);
    }

    #[test]
    fn another_error_is_told_apart() {
        let mut j = Journal::default();
        j.crashed(&crash("a"), 1);
        j.stepped("row", &crash("a").steps[1], true);
        j.crashed(&crash("b"), 2);
        let h = j.history("row");
        assert_eq!((h[1].outcome, h[1].by_itself, h[0].outcome), (Some(Outcome::Another), true, None));
        let mut d = crash("a");
        j.drop_failed(&mut d);
        assert_eq!(d.steps.len(), 2);
    }

    #[test]
    fn repeats_are_folded_and_the_list_is_short() {
        let mut j = Journal::default();
        for at in 0..5 {
            j.crashed(&crash("a"), at);
        }
        assert_eq!((j.history("row").len(), j.history("row")[0].times), (1, 5));
        for n in 0..50 {
            j.crashed(&crash(&format!("m{n}")), n);
        }
        assert_eq!(j.history("row").len(), KEEP);
        assert_eq!(j.history("row")[0].what, "m49");
    }

    #[test]
    fn world_copy_is_not_a_cure() {
        let mut j = Journal::default();
        j.crashed(&crash("a"), 1);
        j.stepped("row", &step(Action::CopyWorld, None, None), false);
        assert!(!j.went_well("row"));
    }

    #[test]
    fn other_amount_of_memory_is_another_step() {
        let mut j = Journal::default();
        let mut d = blank("row", Finding::of(CrashKind::OutOfMemory));
        j.crashed(&d, 1);
        j.stepped("row", &step(Action::MoreMemory, None, Some(4096)), true);
        j.crashed(&d, 2);
        d.steps = vec![step(Action::MoreMemory, None, Some(6144))];
        j.drop_failed(&mut d);
        assert_eq!((d.steps.len(), d.tried), (1, 1));
    }
}
