use std::path::Path;

use serde::Serialize;

use crate::launcher::mod_dupes;
use crate::launcher::mod_requires;

use super::describe::describe;
use super::diagnosis::{CrashKind, Diagnosis};
use super::excerpt::excerpt;
use super::jar_book::JarBook;
use super::journal::mark_of;
use super::mods::{listing, manifest_projects, mods_dir};
use super::packs::{COMPILE, find_quiet, is_gone};
use super::search::on_disk;
use super::steps::{Action, Memory, Room};
use super::story::Story;

#[derive(Clone, Copy, Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Found,
    Clean,
    Same,
    OnlyInGame,
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Checkup {
    pub verdict: Verdict,
    pub diagnosis: Option<Diagnosis>,
}

pub(super) struct Place<'a> {
    pub(super) row_id: &'a str,
    pub(super) game_dir: &'a Path,
    pub(super) loader: Option<&'a str>,
    pub(super) game: Option<&'a str>,
    pub(super) locked: bool,
    pub(super) tweaked: bool,
    pub(super) memory: Memory,
}

fn seen_on_disk(kind: CrashKind) -> bool {
    use CrashKind::*;
    matches!(kind, MissingDependency | OutdatedDependency | WrongVersion | WrongLoader | DuplicateMod | Conflict | CorruptFile | Unknown)
}

impl Place<'_> {
    fn planned(&self, mut d: Diagnosis) -> Diagnosis {
        let jars = mod_requires::scan(self.game_dir);
        d.locked = self.locked;
        let room = Room { game_dir: self.game_dir, loader: self.loader, jars: &jars, memory: self.memory, tweaked: self.tweaked, locked: self.locked };
        d.steps = room.plan(&d);
        d
    }

    fn fresh(&self) -> Option<Diagnosis> {
        let book = JarBook::open(self.game_dir);
        let finding = on_disk(self.game_dir, self.loader, self.game, &book)?;
        let mut d = describe(self.row_id, &book, &manifest_projects(self.game_dir), finding);
        if matches!(d.kind, CrashKind::MissingDependency | CrashKind::OutdatedDependency) {
            d.needs = mod_requires::check(&mod_requires::scan(self.game_dir), self.loader);
        }
        d.mods_seen = listing(self.game_dir);
        Some(self.planned(d))
    }

    fn quiet(&self) -> Option<Diagnosis> {
        let log = std::fs::read(self.game_dir.join("logs/latest.log")).map(|raw| String::from_utf8_lossy(&raw).lines().map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
        let finding = find_quiet(self.game_dir, self.game, &log)?;
        let mut d = describe(self.row_id, &JarBook { cards: Vec::new() }, &Default::default(), finding);
        if d.flaw.as_deref() == Some(COMPILE) {
            d.log = excerpt(&Story::read(&log), &d);
        }
        d.mods_seen = listing(self.game_dir);
        Some(self.planned(d))
    }

    fn culprit_gone(&self, d: &Diagnosis) -> bool {
        d.mod_file.as_deref().is_some_and(|f| !mods_dir(self.game_dir).join(f).is_file())
    }

    fn twice(&self, d: &Diagnosis) -> bool {
        d.kind == CrashKind::DuplicateMod && mod_dupes::find(self.game_dir).iter().any(|x| Some(&x.mod_id) == d.mod_id.as_ref())
    }

    fn judge(&self, old: &Diagnosis) -> (Verdict, Option<Diagnosis>) {
        if is_gone(self.game_dir, self.game, old) {
            return (Verdict::Clean, None);
        }
        if old.kind == CrashKind::BrokenConfig && old.path.as_deref().is_some_and(|p| !self.game_dir.join(p).is_file()) {
            return (Verdict::Clean, None);
        }
        if listing(self.game_dir) == old.mods_seen {
            return if seen_on_disk(old.kind) && old.kind != CrashKind::Unknown { (Verdict::Same, None) } else { (Verdict::OnlyInGame, None) };
        }
        if seen_on_disk(old.kind) {
            if let Some(new) = self.fresh() {
                return if mark_of(&new) == mark_of(old) { (Verdict::Same, None) } else { (Verdict::Found, Some(new)) };
            }
            if self.twice(old) || (old.kind == CrashKind::WrongLoader && !self.culprit_gone(old)) {
                return (Verdict::Same, None);
            }
            let elsewhere = old.kind == CrashKind::CorruptFile && old.mod_file.is_none();
            return if old.kind == CrashKind::Unknown || elsewhere { (Verdict::OnlyInGame, None) } else { (Verdict::Clean, None) };
        }
        if self.culprit_gone(old) { (Verdict::Clean, None) } else { (Verdict::OnlyInGame, None) }
    }

    pub(super) fn look(&self, old: Option<Diagnosis>) -> Checkup {
        let Some(old) = old else {
            let diagnosis = self.fresh().or_else(|| self.quiet());
            let verdict = if diagnosis.is_some() { Verdict::Found } else { Verdict::Clean };
            return Checkup { verdict, diagnosis };
        };
        let (verdict, new) = self.judge(&old);
        let diagnosis = match verdict {
            Verdict::Clean => None,
            Verdict::Found => new,
            _ => Some(self.planned(old)),
        };
        Checkup { verdict, diagnosis }
    }

    pub(super) fn refusal(&self) -> Option<Diagnosis> {
        let mut d = self.fresh().filter(|d| d.kind == CrashKind::MissingDependency)?;
        d.refused = true;
        if d.steps.len() > 1 {
            d.steps.retain(|s| s.action != Action::InstallMissing);
        }
        Some(d)
    }
}
