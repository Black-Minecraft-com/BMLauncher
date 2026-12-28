use std::path::Path;

use super::jar::jar_info;
use super::model::{Flavor, JarInfo, Source, Want};
use super::ranges::{is_any, minimum, want_ok};

pub(crate) struct GameFit {
    info: JarInfo,
}

impl GameFit {
    pub(crate) fn read(jar: &Path) -> Self {
        Self { info: jar_info(jar) }
    }

    pub(crate) fn known(&self) -> bool {
        !self.info.sources.is_empty()
    }

    fn game_wants(&self, source: Source) -> impl Iterator<Item = &Want> {
        self.info.wants.iter().filter(move |w| w.source == source && w.id == "minecraft")
    }

    pub(crate) fn fits(&self, loader: &str, version: &str) -> bool {
        self.info.read_by(Some(loader)).is_some_and(|source| self.game_wants(source).all(|w| want_ok(w, version)))
    }

    pub(crate) fn hints(&self) -> Vec<(&'static str, String)> {
        let name = |s: Source| match s {
            Source::Fabric => "fabric",
            Source::Quilt => "quilt",
            Source::Forge => "forge",
            Source::NeoForge => "neoforge",
        };
        let mut out = Vec::new();
        for source in &self.info.sources {
            for want in self.game_wants(*source).filter(|w| !is_any(w)) {
                for range in &want.any_of {
                    let plain = range.trim().trim_start_matches(['=', '[']).trim_end_matches(']').to_string();
                    let low = minimum(range, want.flavor == Flavor::Maven).unwrap_or(plain);
                    let clean = low.trim_end_matches('-');
                    if clean.contains('.') && clean.chars().all(|c| c.is_ascii_digit() || c == '.') {
                        out.push((name(*source), clean.to_string()));
                    }
                }
            }
        }
        out
    }
}
