use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::SystemTime;

use serde::Serialize;
use serde_json::Value;

use super::art::{self, Abilities};

type Stamp = (Option<SystemTime>, u64);

static KNOWN: Mutex<BTreeMap<PathBuf, (Stamp, Abilities)>> = Mutex::new(BTreeMap::new());

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct BannerVersion {
    pub id: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub game: String,
    pub jar: PathBuf,
    pub asset_index: Option<String>,
    released: String,
    plain: bool,
}

#[cfg(test)]
impl Source {
    pub fn bare(game: &str, jar: &Path) -> Self {
        Self { game: game.into(), jar: jar.into(), asset_index: None, released: String::new(), plain: true }
    }
}

fn abilities(jar: &Path) -> Abilities {
    let Ok(about) = std::fs::metadata(jar) else { return Abilities::default() };
    let stamp = (about.modified().ok(), about.len());
    let known = |map: &BTreeMap<PathBuf, (Stamp, Abilities)>| map.get(jar).filter(|(s, _)| *s == stamp).map(|(_, a)| *a);
    if let Some(ready) = KNOWN.lock().ok().and_then(|map| known(&map)) {
        return ready;
    }
    let Some(found) = art::abilities(jar) else { return Abilities::default() };
    if let Ok(mut map) = KNOWN.lock() {
        map.insert(jar.into(), (stamp, found));
    }
    found
}

fn profile(dir: &Path) -> Option<(PathBuf, Value)> {
    let id = dir.file_name()?.to_str()?;
    let jar = dir.join(format!("{id}.jar"));
    let json = std::fs::read(dir.join(format!("{id}.json"))).ok()?;
    if !jar.is_file() {
        return None;
    }
    Some((jar, serde_json::from_slice(&json).ok()?))
}

fn source(dir: &Path) -> Option<Source> {
    let (jar, json) = profile(dir)?;
    let text = |key: &str| json.get(key).and_then(Value::as_str).map(str::to_owned);
    let parent = text("inheritsFrom");
    let plain = parent.is_none();
    let game = match parent {
        Some(id) => id,
        None => dir.file_name()?.to_str()?.to_owned(),
    };
    Some(Source {
        game,
        jar,
        asset_index: json.pointer("/assetIndex/id").and_then(Value::as_str).map(str::to_owned),
        released: text("releaseTime").unwrap_or_default(),
        plain,
    })
}

fn best(root: &Path) -> BTreeMap<String, Source> {
    let Ok(entries) = std::fs::read_dir(root.join("versions")) else { return BTreeMap::new() };
    let mut best: BTreeMap<String, Source> = BTreeMap::new();
    for found in entries.flatten().filter_map(|e| source(&e.path())) {
        let better = best.get(&found.game).is_none_or(|old| found.plain && !old.plain);
        if better {
            best.insert(found.game.clone(), found);
        }
    }
    best
}

fn able(root: &Path, fits: impl Fn(Abilities) -> bool) -> Vec<BannerVersion> {
    let mut list: Vec<Source> = best(root).into_values().filter(|s| fits(abilities(&s.jar))).collect();
    list.sort_by(|a, b| numbers(&b.game).cmp(&numbers(&a.game)).then_with(|| b.released.cmp(&a.released)));
    list.into_iter().map(|s| BannerVersion { id: s.game }).collect()
}

fn numbers(id: &str) -> Vec<u32> {
    let head = id.split(['-', ' ']).next().unwrap_or_default();
    head.split('.').map_while(|p| p.parse().ok()).collect()
}

pub fn list(root: &Path) -> Vec<BannerVersion> {
    able(root, |a| a.banners)
}

pub fn with_recipes(root: &Path) -> Vec<BannerVersion> {
    able(root, |a| a.banners && a.recipes)
}

pub fn with_paintings(root: &Path) -> Vec<BannerVersion> {
    able(root, |a| a.banners && a.paintings)
}

pub fn with_bosses(root: &Path) -> Vec<BannerVersion> {
    able(root, |a| a.banners && a.bosses)
}

pub fn find(root: &Path, game: &str) -> Option<Source> {
    best(root).remove(game).filter(|s| abilities(&s.jar).banners)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;

    fn install(root: &Path, id: &str, json: &str, files: &[(&str, &[u8])]) {
        let dir = root.join("versions").join(id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(format!("{id}.json")), json).unwrap();
        write_jar(&dir.join(format!("{id}.jar")), files);
    }

    #[test]
    fn loader_and_plain_versions_become_one_game_version() {
        let root = std::env::temp_dir().join("bm-launcher-tests").join("banner-versions");
        let _ = std::fs::remove_dir_all(&root);
        let cloth: &[(&str, &[u8])] = &[("assets/minecraft/textures/entity/banner/base.png", b"x")];
        install(&root, "1.9.4", r#"{"releaseTime":"2016"}"#, cloth);
        install(&root, "1.21.1", r#"{"assetIndex":{"id":"17"}}"#, cloth);
        install(&root, "1.21.1-neoforge", r#"{"inheritsFrom":"1.21.1"}"#, cloth);
        install(&root, "26.3-fabric", r#"{"inheritsFrom":"26.3"}"#, cloth);
        install(&root, "1.7.10", "{}", &[("a", b"x")]);
        let ids: Vec<String> = list(&root).into_iter().map(|v| v.id).collect();
        assert_eq!(ids, ["26.3", "1.21.1", "1.9.4"]);
        let plain = find(&root, "1.21.1").unwrap();
        assert!(plain.jar.ends_with("1.21.1.jar"));
        assert_eq!(plain.asset_index.as_deref(), Some("17"));
        assert!(find(&root, "../x").is_none());
        assert!(find(&root, "1.7.10").is_none());
        assert!(with_recipes(&root).is_empty());
        let grid = ("data/minecraft/recipe/crafting_table.json", &b"{}"[..]);
        install(&root, "1.21.1", "{}", &[cloth[0], grid]);
        assert_eq!(with_recipes(&root), [BannerVersion { id: "1.21.1".into() }]);
        let _ = std::fs::remove_dir_all(&root);
    }
}
