use serde::{Deserialize, Serialize};

pub(super) const BUILT_IN: &[&str] = &[
    "minecraft",
    "java",
    "fabricloader",
    "fabric-loader",
    "quilt_loader",
    "quilt_base",
    "forge",
    "neoforge",
    "fml",
    "javafml",
    "lowcodefml",
    "mixinextras",
    "mixin",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Flavor {
    Semver,
    Maven,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Source {
    Fabric,
    Quilt,
    Forge,
    NeoForge,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) struct Want {
    pub(super) id: String,
    pub(super) any_of: Vec<String>,
    pub(super) flavor: Flavor,
    pub(super) source: Source,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct Provided {
    pub(super) id: String,
    pub(super) name: Option<String>,
    pub(super) version: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub(super) struct JarInfo {
    pub(super) own: Vec<Provided>,
    pub(super) nested: Vec<Provided>,
    pub(super) wants: Vec<Want>,
    pub(super) breaks: Vec<Want>,
    pub(super) sources: Vec<Source>,
}

impl JarInfo {
    pub(super) fn read_by(&self, loader: Option<&str>) -> Option<Source> {
        let order: &[Source] = match loader {
            Some("fabric") => &[Source::Fabric],
            Some("quilt") => &[Source::Quilt, Source::Fabric],
            Some("forge") => &[Source::Forge],
            Some("neoforge") => &[Source::NeoForge, Source::Forge],
            _ => &[],
        };
        order.iter().copied().find(|s| self.sources.contains(s))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DepNeed {
    pub id: String,
    pub name: Option<String>,
    pub need: Option<String>,
    pub min: Option<String>,
    pub have: Option<String>,
    pub have_file: Option<String>,
    pub by: Vec<String>,
    #[serde(skip)]
    pub(crate) by_files: Vec<String>,
    #[serde(skip)]
    pub(super) ranges: Vec<(String, bool)>,
}

impl DepNeed {
    pub fn outdated(&self) -> bool {
        self.have.is_some()
    }
}
