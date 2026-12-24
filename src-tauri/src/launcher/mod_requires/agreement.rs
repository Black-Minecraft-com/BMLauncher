use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::launcher::content;
use crate::launcher::cosmetics;
use crate::launcher::launcher_log;
use crate::launcher::paths;

use super::model::DepNeed;

const DAY: u64 = 24 * 60 * 60;
const OFFLINE_PAUSE: u64 = 10 * 60;

static FILE: Mutex<()> = Mutex::new(());

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Gap {
    missing: Vec<String>,
    mods: String,
}

impl Gap {
    pub(super) fn of(game_dir: &Path, version_id: &str, needs: &[DepNeed]) -> Self {
        let mut missing: Vec<String> = needs.iter().map(|n| n.id.to_ascii_lowercase()).collect();
        missing.sort();
        missing.dedup();
        Self { missing, mods: fingerprint(&game_dir.join("mods"), version_id) }
    }
}

fn fingerprint(mods: &Path, version_id: &str) -> String {
    let mut files: Vec<String> = std::fs::read_dir(mods)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| {
            let name = e.file_name().to_str()?.to_string();
            let lower = name.to_ascii_lowercase();
            if cosmetics::is_our_mod(&name) || !(lower.ends_with(".jar") || lower.ends_with(".jar.disabled")) {
                return None;
            }
            let meta = e.metadata().ok()?;
            let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_nanos());
            Some(format!("{name}|{}|{modified}", meta.len()))
        })
        .collect();
    files.sort();
    content::hex(&Sha1::digest(format!("{version_id}\n{}", files.join("\n")).as_bytes()))
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Answer {
    gap: Gap,
    agreed: bool,
    offline: bool,
    #[serde(default)]
    found: bool,
    tried_at: u64,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Install,
    Launch { look_again: bool },
}

pub(super) struct Agreements {
    path: PathBuf,
}

impl Agreements {
    pub(super) fn open() -> Result<Self, String> {
        Ok(Self::at(paths::launcher_settings_dir()?.join("missing-mods.json")))
    }

    pub(super) fn at(path: PathBuf) -> Self {
        Self { path }
    }

    fn read(&self) -> BTreeMap<String, Answer> {
        std::fs::read(&self.path).ok().and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default()
    }

    fn change<T>(&self, work: impl FnOnce(&mut BTreeMap<String, Answer>) -> (T, bool)) -> T {
        let _guard = FILE.lock().unwrap_or_else(|p| p.into_inner());
        let mut all = self.read();
        let (out, changed) = work(&mut all);
        if changed {
            if let Err(e) = self.write(&all) {
                launcher_log::append_line(&format!("Зависимости: не запомнил ответ игрока: {e}"));
            }
        }
        out
    }

    fn write(&self, all: &BTreeMap<String, Answer>) -> Result<(), String> {
        let body = serde_json::to_vec_pretty(all).map_err(|e| e.to_string())?;
        let tmp = self.path.with_extension("part");
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &self.path).map_err(|e| e.to_string())
    }

    pub(super) fn forget(&self, row_id: &str) {
        self.change(|all| {
            let had = all.remove(row_id).is_some();
            ((), had)
        });
    }

    pub(super) fn next_step(&self, row_id: &str, gap: &Gap, now: u64) -> Step {
        self.change(|all| {
            let Some(answer) = all.get_mut(row_id).filter(|a| a.gap == *gap) else {
                return (Step::Install, false);
            };
            if answer.found || (!answer.agreed && answer.offline) {
                return (Step::Install, false);
            }
            let first = !answer.agreed;
            answer.agreed = true;
            let pause = if answer.offline { OFFLINE_PAUSE } else { DAY };
            let look_again = now.abs_diff(answer.tried_at) >= pause;
            if look_again {
                answer.tried_at = now;
            }
            (Step::Launch { look_again }, first || look_again)
        })
    }

    pub(super) fn refused(&self, row_id: &str, before: &Gap, after: Gap, offline: bool, now: u64) -> bool {
        self.change(|all| {
            let agreed = after == *before && all.get(row_id).is_some_and(|a| a.gap == after);
            all.insert(row_id.to_string(), Answer { gap: after, agreed, offline, found: false, tried_at: now });
            (agreed, true)
        })
    }

    pub(super) fn looked(&self, row_id: &str, gap: &Gap, found: bool, offline: bool) {
        self.change(|all| {
            let Some(answer) = all.get_mut(row_id).filter(|a| a.gap == *gap) else {
                return ((), false);
            };
            answer.found = found;
            answer.offline = offline;
            ((), true)
        });
    }
}
