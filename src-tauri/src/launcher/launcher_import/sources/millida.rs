use std::collections::HashSet;
use std::path::{Path, PathBuf};

use sha1::{Digest, Sha1};

use super::{data_dir, dir_key, home_dir, read_json, LauncherSource};
use crate::launcher::content;
use crate::launcher::game_options::same_dir;
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{GameProfile, Loader};

const APP: &str = "net.millida.launcher";
const LIST: &str = "profiles.json";
const CYRILLIC: &str = "абвгдеёжзийклмнопрстуфхцчшщъыьэюяіїєґў";
const LATIN: [&str; 38] = [
    "a", "b", "v", "g", "d", "e", "e", "zh", "z", "i", "y", "k", "l", "m", "n", "o", "p", "r", "s", "t", "u", "f", "kh", "ts", "ch", "sh", "shch", "",
    "y", "", "e", "yu", "ya", "i", "yi", "ye", "g", "u",
];

pub struct MillidaSource;

struct Listed {
    name: String,
    profile: GameProfile,
}

struct Home {
    builds: PathBuf,
    listed: Vec<Listed>,
}

fn latin(letter: char) -> Option<String> {
    let small = letter.to_lowercase().next()?;
    let spelled = LATIN[CYRILLIC.chars().position(|c| c == small)?];
    if small == letter {
        return Some(spelled.to_string());
    }
    let (first, rest) = spelled.split_at(spelled.len().min(1));
    Some(first.to_ascii_uppercase() + rest)
}

fn latin_folder(name: &str) -> String {
    let mut out = String::new();
    let mut lost = false;
    for c in name.chars() {
        match latin(c) {
            Some(spelled) => out.push_str(&spelled),
            None if c.is_ascii_alphanumeric() || "-_".contains(c) => out.push(c),
            None => lost |= c.is_alphanumeric(),
        }
    }
    let tag = if lost { content::hex(&Sha1::digest(name.as_bytes()))[..8].to_string() } else { String::new() };
    match (out.is_empty(), lost) {
        (true, true) => tag,
        (false, true) => format!("{out}-{tag}"),
        (true, false) => "default".into(),
        (false, false) => out,
    }
}

fn plain_folder(name: &str) -> String {
    let out: String = name.chars().filter(|c| c.is_alphanumeric() || "-_".contains(*c)).collect();
    if out.is_empty() { "default".into() } else { out }
}

fn game_root(data: &Path) -> PathBuf {
    std::fs::read_to_string(data.join("game-root.txt"))
        .ok()
        .map(|raw| raw.trim_start_matches('\u{feff}').trim().to_string())
        .filter(|raw| !raw.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| data.join("minecraft"))
}

fn listed_in(data: &Path) -> Option<Vec<Listed>> {
    let rows = read_json(&data.join(LIST))?;
    let text = |row: &serde_json::Value, key: &str| row[key].as_str().map(str::to_string);
    Some(
        rows.as_array()?
            .iter()
            .filter_map(|row| {
                let loader = match row["loader"].as_str() {
                    Some(raw) => Loader::parse(raw),
                    None => row["fabric"].as_bool().unwrap_or(false).then_some(Loader::Fabric),
                };
                Some(Listed { name: text(row, "name")?, profile: GameProfile::new(text(row, "version"), loader, text(row, "loader_version")) })
            })
            .collect(),
    )
}

fn has_things(dir: &Path) -> bool {
    ["saves", "mods"].iter().any(|n| std::fs::read_dir(dir.join(n)).is_ok_and(|mut d| d.next().is_some()))
}

fn has_mark(dir: &Path) -> bool {
    std::fs::read_dir(dir).into_iter().flatten().flatten().any(|e| {
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        name.starts_with("millida-") && name.ends_with(".json")
    })
}

fn folders(dir: &Path) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
    out.sort();
    out
}

impl Home {
    fn at(root: &Path, usual: &[PathBuf]) -> Option<Self> {
        if let Some(listed) = listed_in(root) {
            return Some(Self { builds: game_root(root).join("profiles"), listed });
        }
        let builds = if root.file_name().is_some_and(|n| n == "profiles") { root.to_path_buf() } else { root.join("profiles") };
        let owner = usual.iter().find(|data| same_dir(&game_root(data).join("profiles"), &builds));
        if let Some(listed) = owner.and_then(|data| listed_in(data)) {
            return Some(Self { builds, listed });
        }
        folders(&builds).iter().any(|d| has_mark(d)).then(|| Self { builds, listed: Vec::new() })
    }

    fn folder_of(&self, name: &str) -> Option<PathBuf> {
        [plain_folder(name), latin_folder(name)].into_iter().map(|n| self.builds.join(n)).find(|p| p.is_dir())
    }

    fn instances(self) -> Vec<FoundInstance> {
        let kind = LauncherKind::Millida;
        let mut seen = HashSet::new();
        let mut out = Vec::new();
        for item in &self.listed {
            let Some(dir) = self.folder_of(&item.name) else { continue };
            let key = dir_key(&dir);
            if seen.insert(key.to_lowercase()) {
                out.push(FoundInstance::new(kind, &key, &item.name, &dir, item.profile.clone()));
            }
        }
        for dir in folders(&self.builds).into_iter().filter(|d| has_things(d)) {
            let key = dir_key(&dir);
            if seen.insert(key.to_lowercase()) {
                out.push(FoundInstance::new(kind, &key, "", &dir, GameProfile::default()));
            }
        }
        out
    }
}

impl LauncherSource for MillidaSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Millida
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = data_dir().map(|d| d.join(APP)).into_iter().collect();
        if cfg!(target_os = "linux") {
            out.extend(home_dir().map(|h| h.join(".var/app").join(APP).join("data").join(APP)));
        }
        out
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        has_mark(dir).then(|| FoundInstance::new(self.kind(), &dir_key(dir), "", dir, GameProfile::default()))
    }

    fn scan(&self, root: &Path) -> Vec<FoundInstance> {
        let usual = self.default_roots();
        if let Some(home) = Home::at(root, &usual) {
            return home.instances();
        }
        let near = root.parent().and_then(|parent| Home::at(parent, &usual)).map(Home::instances).unwrap_or_default();
        near.into_iter().find(|f| same_dir(&f.game_dir, root)).or_else(|| self.read_instance(root)).into_iter().collect()
    }
}

#[cfg(test)]
#[path = "millida_tests.rs"]
mod tests;
