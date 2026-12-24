use std::path::Path;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::launcher::java_resolve::JavaSource;
use crate::launcher::mod_requires::{self, ModJar};
use crate::launcher::packs;

use super::diagnosis::{CrashKind, Diagnosis, Sure};
use super::mods::mods_dir;
use super::packs::{FORMAT, NESTED};

const MEMORY_MORE_MB: u32 = 2048;
const MEMORY_FIRST_MB: u32 = 4096;
const MEMORY_LEAST_MB: u32 = 1024;
const MEMORY_STEP_MB: u32 = 512;
const NEWCOMER_GAP: Duration = Duration::from_secs(60);
const NEWEST_JAVA_8: u32 = 8;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub enum Action {
    InstallMissing,
    FixJava,
    MoreMemory,
    LessMemory,
    WithoutArgs,
    ReplaceMod,
    DisableMod,
    RemoveDuplicate,
    ResetConfig,
    CopyWorld,
    DisableShaders,
    DisablePack,
    FixPack,
    WorldWithoutPack,
}

#[derive(Clone, Serialize, PartialEq, Eq, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Step {
    pub action: Action,
    pub file: Option<String>,
    pub name: Option<String>,
    pub also: Vec<String>,
    pub version: Option<String>,
    pub mb: Option<u32>,
    #[serde(skip)]
    pub(super) also_files: Vec<String>,
    #[serde(skip)]
    pub(super) safe: bool,
}

impl Step {
    fn new(action: Action) -> Self {
        Self { action, file: None, name: None, also: Vec::new(), also_files: Vec::new(), version: None, mb: None, safe: false }
    }

    fn safely(mut self, safe: bool) -> Self {
        self.safe = safe;
        self
    }

    pub(super) fn is_change(&self) -> bool {
        !matches!(self.action, Action::CopyWorld | Action::WorldWithoutPack)
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Memory {
    pub(super) now: Option<u32>,
    pub(super) ceiling: Option<u32>,
}

impl Memory {
    fn more(self) -> Option<u32> {
        let ceiling = self.ceiling?;
        let now = self.now.unwrap_or(0);
        let next = (now + MEMORY_MORE_MB).max(MEMORY_FIRST_MB).min(ceiling) / MEMORY_STEP_MB * MEMORY_STEP_MB;
        (next > now).then_some(next)
    }

    fn less(self) -> Option<u32> {
        let now = self.now?;
        let next = (now / 2).max(MEMORY_LEAST_MB).min(self.ceiling.unwrap_or(u32::MAX)) / MEMORY_STEP_MB * MEMORY_STEP_MB;
        (next < now).then_some(next)
    }
}

pub(super) struct Room<'a> {
    pub(super) game_dir: &'a Path,
    pub(super) loader: Option<&'a str>,
    pub(super) jars: &'a [ModJar],
    pub(super) memory: Memory,
    pub(super) tweaked: bool,
    pub(super) locked: bool,
}

fn newcomer(game_dir: &Path, jars: &[ModJar]) -> Option<String> {
    let mut files: Vec<(SystemTime, String)> = std::fs::read_dir(mods_dir(game_dir))
        .ok()?
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.file_name().to_str()?.to_string())))
        .filter(|(_, n)| n.to_ascii_lowercase().ends_with(".jar"))
        .collect();
    files.sort_by_key(|(when, _)| std::cmp::Reverse(*when));
    let (when, file) = files.first()?;
    let alone = files.get(1).is_none_or(|(before, _)| when.duration_since(*before).is_ok_and(|gap| gap >= NEWCOMER_GAP));
    (alone && !mod_requires::is_fabric_api(jars, file)).then(|| file.clone())
}

impl Room<'_> {
    fn on_file(&self, action: Action, file: &str) -> Option<Step> {
        if !mods_dir(self.game_dir).join(file).is_file() {
            return None;
        }
        let mut step = Step::new(action);
        step.name = mod_requires::name_in(self.jars, file);
        step.file = Some(file.to_string());
        Some(step)
    }

    fn disable(&self, file: Option<&str>) -> Option<Step> {
        let file = file?;
        if mod_requires::is_fabric_api(self.jars, file) {
            return None;
        }
        let mut step = self.on_file(Action::DisableMod, file)?;
        step.also_files = mod_requires::dependents(self.jars, self.loader, file);
        step.also = step.also_files.iter().map(|f| mod_requires::name_in(self.jars, f).unwrap_or_else(|| f.clone())).collect();
        Some(step)
    }

    fn replace(&self, file: Option<&str>) -> Option<Step> {
        self.on_file(Action::ReplaceMod, file?)
    }

    fn memory(&self, action: Action, mb: Option<u32>, safe: bool) -> Option<Step> {
        let mut step = Step::new(action).safely(safe);
        step.mb = Some(mb?);
        Some(step)
    }

    fn without_args(&self) -> Option<Step> {
        self.tweaked.then(|| Step::new(Action::WithoutArgs))
    }

    fn java(&self, d: &Diagnosis) -> Step {
        let own = d.java_source == Some(JavaSource::Chosen);
        let helps = match d.kind {
            CrashKind::Java => own || d.java.is_some_and(|v| v > NEWEST_JAVA_8),
            CrashKind::JavaTooNew => own,
            _ => false,
        };
        Step::new(Action::FixJava).safely(helps)
    }

    fn world(&self, d: &Diagnosis) -> Option<Step> {
        let mut step = Step::new(Action::CopyWorld);
        step.name = Some(d.world.clone()?);
        Some(step)
    }

    fn on_pack(&self, action: Action, d: &Diagnosis) -> Option<Step> {
        let mut step = Step::new(action);
        step.file = Some(d.path.clone()?);
        step.name = step.file.clone();
        Some(step)
    }

    fn twin(&self, d: &Diagnosis) -> Option<Step> {
        let home = self.game_dir.join("saves").join(d.world.as_deref()?);
        let pack = home.join("datapacks").join(d.path.as_deref()?);
        let helps = pack.exists() && !packs::baked_into(&home, &pack);
        helps.then(|| self.on_pack(Action::WorldWithoutPack, d)).flatten().map(|s| Step { name: d.world.clone(), ..s })
    }

    fn resource_pack(&self, d: &Diagnosis) -> Vec<Option<Step>> {
        let file = d.path.as_deref().is_some_and(|p| self.game_dir.join("resourcepacks").join(p).is_file());
        let mendable = matches!(d.flaw.as_deref(), Some(FORMAT)) || file && d.flaw.as_deref() == Some(NESTED);
        let fix = mendable.then(|| self.on_pack(Action::FixPack, d)).flatten();
        vec![fix, self.on_pack(Action::DisablePack, d).map(|s| s.safely(d.sure != Sure::Guess))]
    }

    pub(super) fn plan(&self, d: &Diagnosis) -> Vec<Step> {
        if self.locked {
            return matches!(d.kind, CrashKind::BrokenWorld | CrashKind::WorldPack | CrashKind::WorldNeeds).then(|| self.world(d)).flatten().into_iter().collect();
        }
        let file = d.mod_file.as_deref();
        let list: Vec<Option<Step>> = match d.kind {
            CrashKind::MissingDependency | CrashKind::OutdatedDependency => {
                let safe = d.kind == CrashKind::MissingDependency && d.sure != Sure::Guess && d.needs.iter().all(|n| !n.outdated());
                let install = (!d.needs.is_empty()).then(|| Step::new(Action::InstallMissing).safely(safe));
                vec![install, self.disable(file)]
            }
            CrashKind::WrongVersion | CrashKind::WrongLoader | CrashKind::CorruptFile | CrashKind::ModError | CrashKind::Conflict => vec![self.replace(file), self.disable(file)],
            CrashKind::DuplicateMod => vec![d.mod_id.clone().map(|id| {
                let mut step = Step::new(Action::RemoveDuplicate);
                step.name = d.mod_name.clone();
                step.file = Some(id);
                step
            })],
            CrashKind::BrokenConfig => {
                let reset = d.path.clone().filter(|p| self.game_dir.join(p).is_file()).map(|p| {
                    let mut step = Step::new(Action::ResetConfig);
                    step.file = Some(p);
                    step
                });
                vec![reset, self.disable(file)]
            }
            CrashKind::BrokenWorld | CrashKind::WorldNeeds => vec![self.world(d)],
            CrashKind::WorldPack => vec![self.twin(d).or_else(|| self.world(d))],
            CrashKind::ResourcePack => self.resource_pack(d),
            CrashKind::OutOfMemory => vec![self.memory(Action::MoreMemory, self.memory.more(), true)],
            CrashKind::TooMuchMemory => vec![self.memory(Action::LessMemory, self.memory.less(), !self.tweaked), self.without_args()],
            CrashKind::SystemMemory => vec![self.memory(Action::LessMemory, self.memory.less(), false)],
            CrashKind::Java | CrashKind::JavaTooNew | CrashKind::BadJava => vec![Some(self.java(d))],
            CrashKind::LaunchArgs => vec![self.without_args()],
            CrashKind::Shaders => vec![super::repairs::shader_switch(self.game_dir).map(|_| Step::new(Action::DisableShaders))],
            CrashKind::Unknown => vec![self.disable(newcomer(self.game_dir, self.jars).as_deref())],
            _ => Vec::new(),
        };
        list.into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_grows_and_shrinks_within_reason() {
        let m = |now, ceiling| Memory { now, ceiling };
        assert_eq!(m(Some(2048), Some(12288)).more(), Some(4096));
        assert_eq!(m(Some(11264), Some(12288)).more(), Some(12288));
        assert_eq!(m(Some(12288), Some(12288)).more(), None);
        assert_eq!(m(None, Some(2048)).more(), Some(2048));
        assert_eq!(m(Some(4096), None).more(), None);
        assert_eq!(m(Some(8192), Some(12288)).less(), Some(4096));
        assert_eq!(m(Some(1024), Some(12288)).less(), None);
        assert_eq!(m(None, Some(12288)).less(), None);
    }
}
