use serde::{Deserialize, Serialize};

use crate::launcher::java_resolve::JavaSource;
use crate::launcher::mod_requires::DepNeed;

use super::excerpt::LogLine;
use super::steps::Step;

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Debug)]
#[serde(rename_all = "camelCase")]
pub enum CrashKind {
    MissingDependency,
    OutdatedDependency,
    WrongVersion,
    WrongLoader,
    DuplicateMod,
    Conflict,
    ModError,
    CorruptFile,
    BrokenConfig,
    BrokenWorld,
    WorldPack,
    WorldNeeds,
    SilentPack,
    ResourcePack,
    OutOfMemory,
    TooMuchMemory,
    SystemMemory,
    Java,
    JavaTooNew,
    BadJava,
    LaunchArgs,
    Graphics,
    Overlay,
    Shaders,
    FileBusy,
    NoAccess,
    DiskFull,
    Antivirus,
    Sandbox,
    ServerVersion,
    ServerMods,
    LoginStale,
    Unknown,
}

impl CrashKind {
    pub(super) fn is_about_server(self) -> bool {
        matches!(self, Self::ServerVersion | Self::ServerMods | Self::LoginStale)
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
#[serde(rename_all = "camelCase")]
pub enum Sure {
    #[default]
    Guess,
    Likely,
    Sure,
}

#[derive(Clone, Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Diagnosis {
    pub row_id: String,
    pub kind: CrashKind,
    pub sure: Sure,
    pub others: usize,
    pub locked: bool,
    pub mod_file: Option<String>,
    pub mod_name: Option<String>,
    pub project_id: Option<String>,
    pub dependency_id: Option<String>,
    pub dependency_name: Option<String>,
    pub mod_id: Option<String>,
    pub need: Option<String>,
    pub have: Option<String>,
    pub path: Option<String>,
    pub world: Option<String>,
    pub flaw: Option<String>,
    pub java: Option<u32>,
    pub java_source: Option<JavaSource>,
    pub java_path: Option<String>,
    pub needs: Vec<DepNeed>,
    pub steps: Vec<Step>,
    pub tried: usize,
    pub refused: bool,
    pub log: Vec<LogLine>,
    #[serde(skip)]
    pub(super) mods_seen: Vec<String>,
}

impl Diagnosis {
    pub(super) fn label(&self) -> String {
        self.mod_name
            .clone()
            .or_else(|| self.mod_id.clone())
            .or_else(|| self.mod_file.clone())
            .or_else(|| self.path.clone())
            .or_else(|| self.world.clone())
            .or_else(|| self.dependency_name.clone())
            .unwrap_or_default()
    }
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Finding {
    pub(super) kind: Option<CrashKind>,
    pub(super) sure: Sure,
    pub(super) mod_id: Option<String>,
    pub(super) mod_name: Option<String>,
    pub(super) mod_file: Option<String>,
    pub(super) dep_id: Option<String>,
    pub(super) dep_name: Option<String>,
    pub(super) need: Option<String>,
    pub(super) have: Option<String>,
    pub(super) path: Option<String>,
    pub(super) world: Option<String>,
    pub(super) flaw: Option<String>,
    pub(super) java: Option<u32>,
}

impl Finding {
    pub(super) fn of(kind: CrashKind) -> Self {
        Self { kind: Some(kind), sure: Sure::Sure, ..Default::default() }
    }

    pub(super) fn with(kind: CrashKind, sure: Sure) -> Self {
        Self { kind: Some(kind), sure, ..Default::default() }
    }

    pub(super) fn by_mod(kind: CrashKind, sure: Sure, id: &str) -> Self {
        Self { mod_id: Some(id.to_string()), ..Self::with(kind, sure) }
    }

    pub(super) fn stops_loading(&self) -> bool {
        matches!(
            self.kind,
            Some(
                CrashKind::MissingDependency
                    | CrashKind::OutdatedDependency
                    | CrashKind::WrongVersion
                    | CrashKind::WrongLoader
                    | CrashKind::DuplicateMod
                    | CrashKind::Conflict
                    | CrashKind::CorruptFile
                    | CrashKind::Java
            )
        )
    }

    pub(super) fn is_about_server(&self) -> bool {
        self.kind.is_some_and(CrashKind::is_about_server)
    }
}
