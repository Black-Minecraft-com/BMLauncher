use std::collections::HashSet;
use std::fs::File;
use std::io::{Cursor, Read, Seek};
use std::path::Path;

use serde_json::Value;

use crate::launcher::mod_dupes;

use super::mods::mods_dir;

const NESTED: u8 = 2;

#[derive(Default)]
pub(super) struct JarCard {
    pub(super) file: String,
    pub(super) mods: Vec<(String, Option<String>)>,
    versions: Vec<(String, String)>,
    inner_ids: HashSet<String>,
    mixins: HashSet<String>,
    packages: HashSet<String>,
    pub(super) readable: bool,
}

impl JarCard {
    pub(super) fn id(&self) -> Option<&str> {
        self.mods.first().map(|(id, _)| id.as_str())
    }

    pub(super) fn name(&self) -> Option<String> {
        self.mods.first().map(|(id, name)| name.clone().unwrap_or_else(|| id.clone())).or_else(|| {
            let stem = self.file.trim_end_matches(".jar");
            Some(stem.split(['_', '-']).next().unwrap_or(stem).to_string())
        })
    }

    fn has_id(&self, id: &str) -> bool {
        self.mods.iter().any(|(m, _)| m.eq_ignore_ascii_case(id)) || self.inner_ids.contains(&id.to_ascii_lowercase())
    }
}

pub(super) struct JarBook {
    pub(super) cards: Vec<JarCard>,
}

fn read_text<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<String> {
    let mut s = String::new();
    zip.by_name(name).ok()?.read_to_string(&mut s).ok()?;
    Some(s)
}

fn declared_mixins(manifest: &Value) -> Vec<String> {
    let list = if manifest["mixins"].is_null() { &manifest["mixin"] } else { &manifest["mixins"] };
    let one = |v: &Value| v.as_str().or_else(|| v["config"].as_str()).map(str::to_string);
    match list {
        Value::Array(a) => a.iter().filter_map(one).collect(),
        other => one(other).into_iter().collect(),
    }
}

fn toml_mixins(text: &str) -> Vec<String> {
    let mut inside = false;
    let mut out = Vec::new();
    for l in text.lines().map(str::trim) {
        if l.starts_with('[') {
            inside = l.starts_with("[[mixins]]");
        } else if inside && l.starts_with("config") {
            out.extend(l.split(['"', '\'']).nth(1).map(str::to_string));
        }
    }
    out
}

fn look_inside<R: Read + Seek>(mut zip: zip::ZipArchive<R>, card: &mut JarCard, depth: u8) {
    let names: Vec<String> = zip.file_names().filter_map(|n| n.ok().map(|c| c.to_string())).collect();
    let mut nested = Vec::new();
    for n in &names {
        if let Some((dir, _)) = n.strip_suffix(".class").and_then(|c| c.rsplit_once('/')) {
            card.packages.insert(dir.replace('/', "."));
        } else if n.ends_with(".jar") && n.starts_with("META-INF/") {
            nested.push(n.clone());
        } else if n.ends_with(".json") && !n.contains('/') && n.contains("mixin") {
            card.mixins.insert(n.clone());
        }
    }
    for manifest in ["fabric.mod.json", "quilt.mod.json"] {
        let Some(v) = read_text(&mut zip, manifest).and_then(|s| serde_json::from_str::<Value>(&s).ok()) else { continue };
        card.mixins.extend(declared_mixins(&v));
        if let Some(id) = v["id"].as_str().or_else(|| v["quilt_loader"]["id"].as_str()) {
            card.inner_ids.insert(id.to_ascii_lowercase());
        }
    }
    for toml in ["META-INF/neoforge.mods.toml", "META-INF/mods.toml"] {
        let Some(text) = read_text(&mut zip, toml) else { continue };
        card.mixins.extend(toml_mixins(&text));
        for l in text.lines().map(str::trim).filter(|l| l.starts_with("modId")).take(1) {
            card.inner_ids.extend(l.split(['"', '\'']).nth(1).map(str::to_ascii_lowercase));
        }
    }
    if let Some(m) = read_text(&mut zip, "META-INF/MANIFEST.MF") {
        let list = m.replace("\r\n", "\n").replace("\n ", "");
        let configs = list.lines().find_map(|l| l.strip_prefix("MixinConfigs:"));
        card.mixins.extend(configs.into_iter().flat_map(|c| c.split(',')).map(|c| c.trim().to_string()));
    }
    if depth == 0 {
        return;
    }
    for n in nested {
        let mut bytes = Vec::new();
        let read = zip.by_name(&n).ok().and_then(|mut e| e.read_to_end(&mut bytes).ok());
        if read.is_some() {
            if let Ok(inner) = zip::ZipArchive::new(Cursor::new(bytes)) {
                look_inside(inner, card, depth - 1);
            }
        }
    }
}

impl JarBook {
    pub(super) fn open(game_dir: &Path) -> Self {
        let mut files: Vec<String> = std::fs::read_dir(mods_dir(game_dir))
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().is_file())
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .filter(|n| n.to_ascii_lowercase().ends_with(".jar"))
            .collect();
        files.sort();
        let cards = files
            .into_iter()
            .map(|file| {
                let path = mods_dir(game_dir).join(&file);
                let mods = mod_dupes::jar_mods(&path);
                let versions = mods.iter().filter_map(|m| Some((m.id.clone(), m.version.clone()?))).collect();
                let mut card = JarCard { file, versions, mods: mods.into_iter().map(|m| (m.id, m.name)).collect(), ..JarCard::default() };
                if let Some(zip) = File::open(&path).ok().and_then(|f| zip::ZipArchive::new(f).ok()) {
                    card.readable = true;
                    look_inside(zip, &mut card, NESTED);
                }
                card
            })
            .collect();
        Self { cards }
    }

    pub(super) fn by_id(&self, id: &str) -> Option<&JarCard> {
        self.cards
            .iter()
            .find(|c| c.mods.iter().any(|(m, _)| m.eq_ignore_ascii_case(id)))
            .or_else(|| self.cards.iter().find(|c| c.has_id(id)))
    }

    pub(super) fn version_of(&self, id: &str) -> Option<String> {
        self.cards.iter().flat_map(|c| &c.versions).find(|(m, _)| m.eq_ignore_ascii_case(id)).map(|(_, v)| v.clone())
    }

    pub(super) fn by_file(&self, file: &str) -> Option<&JarCard> {
        self.cards.iter().find(|c| c.file.eq_ignore_ascii_case(file))
    }

    pub(super) fn by_label(&self, label: &str) -> Option<&JarCard> {
        self.cards.iter().find(|c| c.mods.iter().any(|(id, name)| id == label || name.as_deref() == Some(label)))
    }

    pub(super) fn named(&self, id: &str) -> Option<&JarCard> {
        self.by_id(id).or_else(|| self.cards.iter().find(|c| c.mods.is_empty() && c.file.to_ascii_lowercase().contains(id)))
    }

    pub(super) fn by_mixin(&self, config: &str) -> Option<&JarCard> {
        only(self.cards.iter().filter(|c| c.mixins.contains(config)))
    }

    pub(super) fn by_class(&self, class: &str) -> Option<&JarCard> {
        let package = class.rsplit_once('.')?.0;
        only(self.cards.iter().filter(|c| c.packages.contains(package)))
    }
}

fn only<'a>(mut found: impl Iterator<Item = &'a JarCard>) -> Option<&'a JarCard> {
    let first = found.next()?;
    found.next().is_none().then_some(first)
}
