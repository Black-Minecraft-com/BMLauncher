use std::collections::{HashMap, HashSet};
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use sha1::{Digest, Sha1};

use crate::launcher::content;
use crate::launcher::cosmetics;
use crate::launcher::curseforge::watch::{fingerprint, CfWatch};
use crate::launcher::launcher_log;
use crate::launcher::modpack;
use crate::launcher::pack_export::hashes::FileHashes;
use crate::launcher::pack_export::exporter::RowInfo;
use crate::launcher::pack_export::loader::GameStack;
use crate::launcher::pack_export::lookup::Catalog;

use super::gifts::{self, Gift};
use super::pack_settings::known_id;
use super::refresh;

const MODRINTH: &str = "https://cdn.modrinth.com/";
const SOURCES: [&str; 3] = [MODRINTH, "https://edge.forgecdn.net/", "https://mediafilez.forgecdn.net/"];
const MAX_MODS: usize = 1000;
pub const MAX_NAME: usize = 60;
const BAD: &str = "Друг прислал непонятный список модов, ничего не ставлю";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecipeMod {
    pub file: String,
    pub sha1: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Recipe {
    pub name: String,
    pub minecraft: String,
    pub loader: Option<String>,
    pub loader_version: Option<String>,
    pub mods: Vec<RecipeMod>,
    pub missing: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pack: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gifts: Vec<Gift>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
}

fn dependency_key(loader: &str) -> Option<&'static str> {
    match loader {
        "fabric" => Some("fabric-loader"),
        "quilt" => Some("quilt-loader"),
        "forge" => Some("forge"),
        "neoforge" => Some("neoforge"),
        _ => None,
    }
}

pub(super) fn known_source(url: &str) -> bool {
    SOURCES.iter().any(|s| url.starts_with(s))
}

fn version_like(text: &str) -> bool {
    text.len() <= 64
        && text.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
        && !text.contains("..")
        && text.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b'+'))
}

fn plain_jar(name: &str) -> bool {
    name.len() <= 200
        && name.to_ascii_lowercase().ends_with(".jar")
        && !name.starts_with('.')
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
}

pub fn plain_text(text: &str, limit: usize) -> String {
    let kept: String = text.chars().filter(|c| !c.is_control() && !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).take(limit).collect();
    kept.trim().to_string()
}

pub(super) struct LocalMod {
    pub(super) file: String,
    pub(super) sha1: String,
    size: u64,
}

pub(super) fn local_mods(dir: &Path) -> Result<Vec<LocalMod>, String> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let Ok(file) = entry.file_name().into_string() else { continue };
        let path = entry.path();
        if !path.is_file() || !file.to_ascii_lowercase().ends_with(".jar") || cosmetics::is_our_mod(&file) {
            continue;
        }
        let hashes = FileHashes::of_file(&path).map_err(|e| format!("Не прочитался мод {file}: {e}"))?;
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        out.push(LocalMod { file, sha1: hashes.sha1, size });
    }
    out.sort_by(|a, b| a.file.cmp(&b.file));
    Ok(out)
}

async fn on_curseforge(dir: &Path, mods: &[&LocalMod]) -> HashMap<String, String> {
    if mods.is_empty() {
        return HashMap::new();
    }
    let files: Vec<_> = mods.iter().map(|m| (dir.join(&m.file), m.sha1.clone())).collect();
    let prints = tokio::task::spawn_blocking(move || {
        files.into_iter().filter_map(|(path, sha1)| Some((fingerprint(&std::fs::read(path).ok()?), sha1))).collect::<Vec<_>>()
    })
    .await
    .unwrap_or_default();
    let found = match CfWatch::new() {
        Ok(watch) => watch.known(&prints).await,
        Err(e) => Err(e),
    };
    match found {
        Ok(list) => list.into_iter().filter_map(|(sha1, f)| Some((sha1.to_lowercase(), f.url.filter(|u| known_source(u))?))).collect(),
        Err(e) => {
            launcher_log::append_line(&format!("Мир для друзей: CurseForge не ответил — {e}"));
            HashMap::new()
        }
    }
}

impl Recipe {
    pub async fn of_row(row_id: &str) -> Result<Self, String> {
        let row = RowInfo::resolve(row_id)?;
        let stack = GameStack::for_version(&row.version_id);
        stack.dependencies()?;
        let dir = row.game_dir.join("mods");
        let local = if stack.loader.is_some() {
            let from = dir.clone();
            tokio::task::spawn_blocking(move || local_mods(&from)).await.map_err(|e| e.to_string())??
        } else {
            Vec::new()
        };
        let sums: Vec<String> = local.iter().map(|m| m.sha1.clone()).collect();
        let catalog = Catalog::fetch(&sums).await;
        if !catalog.online {
            return Err("Modrinth не ответил, список модов собрать не вышло".into());
        }
        let modrinth = |m: &LocalMod| catalog.file(&m.sha1).map(|r| r.url.clone()).filter(|u| u.starts_with(MODRINTH));
        let rest: Vec<&LocalMod> = local.iter().filter(|m| modrinth(m).is_none()).collect();
        let spare = on_curseforge(&dir, &rest).await;
        let mut mods = Vec::new();
        let mut missing = Vec::new();
        let mut gifts = Vec::new();
        for m in local {
            let url = modrinth(&m).or_else(|| spare.get(&m.sha1.to_lowercase()).cloned());
            match url.filter(|_| plain_jar(&m.file)) {
                Some(url) => mods.push(RecipeMod { file: m.file, sha1: m.sha1, url, size: m.size }),
                None => {
                    missing.push(plain_text(&m.file, 200));
                    gifts.push(Gift { file: m.file, sha1: m.sha1, size: m.size });
                }
            }
        }
        Self {
            name: plain_text(&row.label, MAX_NAME),
            minecraft: stack.minecraft,
            loader: stack.loader,
            loader_version: stack.loader_version,
            mods,
            missing,
            pack: modpack::installed_version(&row.game_dir),
            gifts,
            origin: refresh::origin_of(&row.game_dir, row_id),
        }
        .checked()
    }

    pub fn checked(mut self) -> Result<Self, String> {
        self.name = plain_text(&self.name, MAX_NAME);
        self.missing = self.missing.iter().take(MAX_MODS).map(|m| plain_text(m, 200)).collect();
        self.pack = self.pack.filter(|id| known_id(id));
        self.origin = self.origin.filter(|id| id.len() == 40 && id.bytes().all(|b| b.is_ascii_hexdigit()));
        let loader_ok = match (&self.loader, &self.loader_version) {
            (None, _) => self.mods.is_empty(),
            (Some(l), Some(v)) => dependency_key(l).is_some() && version_like(v),
            (Some(_), None) => false,
        };
        let mut names = HashSet::new();
        let mods_ok = self.mods.len() <= MAX_MODS
            && self.mods.iter().all(|m| {
                plain_jar(&m.file)
                    && names.insert(m.file.to_lowercase())
                    && m.sha1.len() == 40
                    && m.sha1.bytes().all(|b| b.is_ascii_hexdigit())
                    && known_source(&m.url)
            });
        let fair = |g: &Gift| {
            plain_jar(&g.file)
                && !cosmetics::is_our_mod(&g.file)
                && g.sha1.len() == 40
                && g.sha1.bytes().all(|b| b.is_ascii_hexdigit())
                && (1..=gifts::MAX_SIZE).contains(&g.size)
        };
        self.gifts.truncate(MAX_MODS);
        self.gifts.retain(|g| fair(g) && names.insert(g.file.to_lowercase()));
        if self.loader.is_none() {
            self.gifts.clear();
        }
        if version_like(&self.minecraft) && loader_ok && mods_ok {
            Ok(self)
        } else {
            Err(BAD.into())
        }
    }

    pub fn hopeless(&self) -> Vec<String> {
        self.missing.iter().filter(|m| !self.gifts.iter().any(|g| g.file == **m)).cloned().collect()
    }

    pub fn index(&self) -> Value {
        let mut deps = Map::new();
        deps.insert("minecraft".into(), json!(self.minecraft));
        if let (Some(key), Some(version)) = (self.loader.as_deref().and_then(dependency_key), &self.loader_version) {
            deps.insert(key.into(), json!(version));
        }
        let files: Vec<Value> = self
            .mods
            .iter()
            .map(|m| {
                json!({
                    "path": format!("mods/{}", m.file),
                    "hashes": { "sha1": m.sha1 },
                    "env": { "client": "required", "server": "required" },
                    "downloads": [m.url],
                    "fileSize": m.size,
                })
            })
            .collect();
        json!({ "formatVersion": 1, "game": "minecraft", "versionId": "1", "name": self.name, "files": files, "dependencies": deps })
    }

    pub fn lies_whole_in(&self, mods: &Path) -> bool {
        let Ok(entries) = std::fs::read_dir(mods) else { return false };
        let jars = entries
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| Some((e.file_name().into_string().ok()?, e.metadata().ok()?.len())))
            .filter(|(file, _)| file.to_ascii_lowercase().ends_with(".jar") && !cosmetics::is_our_mod(file));
        let mut sizes: Vec<u64> = jars.map(|(_, size)| size).collect();
        let mut wanted: Vec<(String, u64)> =
            self.mods.iter().map(|m| (m.sha1.to_lowercase(), m.size)).chain(self.gifts.iter().map(|g| (g.sha1.to_lowercase(), g.size))).collect();
        let mut expected: Vec<u64> = wanted.iter().map(|(_, size)| *size).collect();
        sizes.sort_unstable();
        expected.sort_unstable();
        if sizes != expected {
            return false;
        }
        let Ok(here) = local_mods(mods) else { return false };
        let mut here: Vec<(String, u64)> = here.into_iter().map(|m| (m.sha1.to_lowercase(), m.size)).collect();
        here.sort();
        wanted.sort();
        here == wanted
    }

    pub fn stack(&self) -> String {
        format!("{}|{:?}|{:?}", self.minecraft, self.loader, self.loader_version)
    }

    pub fn digest(&self) -> String {
        let mut lines: Vec<String> = self.mods.iter().map(|m| format!("{}={}", m.file, m.sha1.to_lowercase())).collect();
        lines.sort();
        let head = self.stack();
        content::hex(&Sha1::digest(format!("{head}\n{}", lines.join("\n")).as_bytes()))
    }
}
