use std::cmp::Ordering;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use super::found::Share;
use super::profile::{legacy_mod_version, version_token, GameProfile, Loader};
use super::world_age::{Played, WorldAge};
use crate::launcher::mod_requires::{cmp_version, GameFit};

const LAST_UNSIGNED: &str = "1.8.9";
const LAST_OLD_FORGE: &str = "1.12.2";

#[derive(Debug)]
pub struct Heap {
    pub profile: GameProfile,
    pub share: Share,
}

impl Heap {
    fn new(profile: GameProfile) -> Self {
        Self { profile, share: Share::default() }
    }

    fn version(&self) -> &str {
        self.profile.game_version.as_deref().unwrap_or_default()
    }

    fn at_most(&self, version: &str) -> bool {
        cmp_version(self.version(), version) != Ordering::Greater
    }
}

#[derive(Debug, Default)]
pub struct Sorted {
    pub heaps: Vec<Heap>,
    pub unsure: Share,
    pub homes: Vec<String>,
}

pub struct Pile<'a> {
    dir: &'a Path,
    out: Sorted,
    hints: BTreeSet<String>,
}

fn names_in(dir: &Path) -> Vec<(String, PathBuf)> {
    let mut out: Vec<(String, PathBuf)> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()))
        .collect();
    out.sort();
    out
}

fn is_mod_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    let lower = lower.strip_suffix(".disabled").unwrap_or(&lower);
    [".jar", ".litemod", ".zip"].iter().any(|x| lower.ends_with(x))
}

fn is_version_name(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
}

impl<'a> Pile<'a> {
    pub fn sort(dir: &'a Path, installed: Vec<GameProfile>) -> Sorted {
        let mut pile = Self { dir, out: Sorted::default(), hints: BTreeSet::new() };
        for profile in installed {
            pile.heap_for(profile);
        }
        pile.sort_worlds();
        pile.sort_mods();
        pile.finish()
    }

    fn heap_for(&mut self, profile: GameProfile) -> usize {
        let id = profile.launch_id();
        if let Some(i) = self.out.heaps.iter().position(|h| h.profile.launch_id() == id) {
            return i;
        }
        self.out.heaps.push(Heap::new(profile));
        self.out.heaps.len() - 1
    }

    fn matching(&self, keep: impl Fn(&Heap) -> bool) -> Vec<usize> {
        (0..self.out.heaps.len()).filter(|i| keep(&self.out.heaps[*i])).collect()
    }

    fn sort_worlds(&mut self) {
        for (name, path) in names_in(&self.dir.join("saves")) {
            if !path.is_dir() {
                continue;
            }
            let world = ["level.dat", "level.dat_old", "region", "dimensions"].iter().any(|n| path.join(n).exists());
            if !world {
                continue;
            }
            match WorldAge::read(&path).and_then(|age| self.home_of_world(age)) {
                Some(i) => self.out.heaps[i].share.worlds.insert(name),
                None => self.out.unsure.worlds.insert(name),
            };
        }
    }

    fn home_of_world(&mut self, age: WorldAge) -> Option<usize> {
        let Some(version) = age.version else { return self.home_of_old_world(&age.played) };
        if !is_version_name(&version) {
            return None;
        }
        let same = self.matching(|h| h.version() == version);
        let modded: Vec<usize> = same.iter().copied().filter(|i| self.out.heaps[*i].profile.loader.is_some()).collect();
        let fresh = |loader| GameProfile::new(Some(version.clone()), loader, None);
        match age.played {
            Played::With(loader) => Some(self.heap_for(fresh(Some(loader)))),
            Played::Vanilla => Some(self.heap_for(fresh(None))),
            Played::Modded if modded.len() == 1 => modded.first().copied(),
            Played::Modded => {
                self.hints.insert(version);
                None
            }
            Played::Unknown if same.len() == 1 => same.first().copied(),
            Played::Unknown if same.is_empty() => Some(self.heap_for(fresh(None))),
            Played::Unknown if modded.len() == 1 => modded.first().copied(),
            Played::Unknown => None,
        }
    }

    fn home_of_old_world(&mut self, played: &Played) -> Option<usize> {
        let old = self.matching(|h| h.at_most(LAST_UNSIGNED));
        match (old.as_slice(), played) {
            ([only], Played::Modded) if self.out.heaps[*only].profile.loader.is_none() => None,
            ([only], _) => Some(*only),
            ([], Played::Modded) => None,
            ([], _) => Some(self.heap_for(GameProfile::new(Some(LAST_UNSIGNED.into()), None, None))),
            _ => None,
        }
    }

    fn sort_mods(&mut self) {
        for (name, path) in names_in(&self.dir.join("mods")) {
            let homes = if path.is_dir() {
                match version_token(&name).filter(|v| *v == name) {
                    Some(v) => self.matching(|h| h.profile.loader.is_some() && h.version() == v),
                    None => {
                        self.for_all_modded(name);
                        continue;
                    }
                }
            } else if is_mod_file(&name) {
                self.homes_of_mod(&name, &path)
            } else {
                self.for_all_modded(name);
                continue;
            };
            if homes.is_empty() {
                self.out.unsure.mods.insert(name);
                continue;
            }
            for i in homes {
                self.out.heaps[i].share.mods.insert(name.clone());
            }
        }
    }

    fn for_all_modded(&mut self, name: String) {
        for heap in self.out.heaps.iter_mut().filter(|h| h.profile.loader.is_some()) {
            heap.share.extras.insert(name.clone());
        }
    }

    fn homes_of_mod(&mut self, name: &str, path: &Path) -> Vec<usize> {
        let fit = GameFit::read(path);
        if fit.known() {
            let homes = self.matching(|h| h.profile.loader.is_some_and(|l| fit.fits(l.as_str(), h.version())));
            if homes.is_empty() {
                self.hints.extend(fit.hints().into_iter().map(|(loader, version)| format!("{version}-{loader}")));
            }
            return homes;
        }
        let forge = |h: &Heap| h.profile.loader == Some(Loader::Forge);
        if let Some(version) = legacy_mod_version(path) {
            let homes = self.matching(|h| forge(h) && h.version() == version);
            if homes.is_empty() {
                self.hints.insert(format!("{version}-forge"));
            }
            return homes;
        }
        if let Some(version) = version_token(name) {
            let homes = self.matching(|h| h.profile.loader.is_some() && h.version() == version);
            if !homes.is_empty() {
                return homes;
            }
        }
        let old = self.matching(|h| forge(h) && h.at_most(LAST_OLD_FORGE));
        let modded = self.matching(|h| h.profile.loader.is_some());
        if modded.len() == 1 && old == modded { modded } else { Vec::new() }
    }

    fn finish(mut self) -> Sorted {
        let weight = |h: &Heap| h.share.mods.len() + h.share.worlds.len();
        self.out.heaps.sort_by(|a, b| weight(b).cmp(&weight(a)).then_with(|| cmp_version(b.version(), a.version())));
        let mut homes: Vec<String> = self.out.heaps.iter().filter_map(|h| h.profile.launch_id()).collect();
        for hint in self.hints {
            if !homes.contains(&hint) {
                homes.push(hint);
            }
        }
        if homes.is_empty() {
            homes.push(LAST_UNSIGNED.into());
        }
        self.out.homes = homes;
        self.out
    }
}
