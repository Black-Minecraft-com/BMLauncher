use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::launcher::{home, install_control, instances, jobs, launcher_log, old_logs, paths};

const YOUNG: Duration = Duration::from_secs(24 * 3600);
const BUSY: &str = "Сначала закрой игру и дождись конца загрузок";
const KEEPSAKES: [&str; 3] = ["saves", "backups", "screenshots"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Junk {
    Assets,
    Installers,
    Logs,
    ServerPacks,
    Unfinished,
    CosmeticsMod,
}

impl Junk {
    const ALL: [Junk; 6] = [Junk::Assets, Junk::Installers, Junk::Logs, Junk::ServerPacks, Junk::Unfinished, Junk::CosmeticsMod];

    fn part(self) -> Part {
        match self {
            Junk::Assets | Junk::Installers => Part::Game,
            Junk::Logs | Junk::ServerPacks | Junk::Unfinished => Part::Builds,
            Junk::CosmeticsMod => Part::Launcher,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Part {
    Worlds,
    Copies,
    Builds,
    Game,
    Java,
    Launcher,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Slice {
    pub id: Part,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Heap {
    pub id: Junk,
    pub bytes: u64,
    pub files: usize,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildSize {
    pub row_id: String,
    pub label: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceReport {
    pub total: u64,
    pub parts: Vec<Slice>,
    pub junk: Vec<Heap>,
    pub builds: Vec<BuildSize>,
}

struct Yard {
    root: PathBuf,
    games: Vec<PathBuf>,
    cache: PathBuf,
    java: PathBuf,
    launcher: PathBuf,
}

fn plain_dir(dir: &Path) -> bool {
    dir.symlink_metadata().is_ok_and(|m| m.is_dir())
}

fn files_in(dir: &Path, out: &mut Vec<(PathBuf, u64)>) {
    if !plain_dir(dir) {
        return;
    }
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        match entry.file_type() {
            Ok(kind) if kind.is_dir() => files_in(&entry.path(), out),
            Ok(kind) if kind.is_file() => out.push((entry.path(), entry.metadata().map(|m| m.len()).unwrap_or(0))),
            _ => {}
        }
    }
}

fn weigh(dir: &Path) -> u64 {
    if !plain_dir(dir) {
        return 0;
    }
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => weigh(&entry.path()),
            Ok(kind) if kind.is_file() => entry.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

fn rested(path: &Path) -> bool {
    path.metadata().and_then(|m| m.modified()).ok().and_then(|t| SystemTime::now().duration_since(t).ok()).is_some_and(|age| age > YOUNG)
}

fn children(dir: &Path) -> Vec<PathBuf> {
    if !plain_dir(dir) {
        return Vec::new();
    }
    std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()).collect()
}

fn read_json(path: &Path) -> Option<Value> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

fn mod_version(name: &str) -> Option<(Vec<u32>, String)> {
    let rest = name.strip_prefix("bm-cosmetics-")?.strip_suffix(".jar")?;
    let (version, target) = rest.split_once('-')?;
    let numbers = version.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<u32>>>()?;
    Some((numbers, target.to_string()))
}

impl Yard {
    fn here() -> Result<Self, String> {
        let h = home::load_home()?;
        let root = paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref())?;
        let mut games: Vec<PathBuf> = children(&root.join("home"))
            .into_iter()
            .filter(|p| plain_dir(p) && p.file_name().and_then(|n| n.to_str()).is_some_and(|n| !n.starts_with('_')))
            .collect();
        games.extend(instances::copy_dirs().into_iter().filter(|p| plain_dir(p)));
        games.sort();
        games.dedup();
        Ok(Self { root, games, cache: paths::launcher_cache_dir()?, java: paths::launcher_java_vers_root()?, launcher: paths::launcher_dir()? })
    }

    fn wanted_objects(&self) -> Option<HashSet<String>> {
        let mut indexes = HashSet::new();
        for dir in children(&self.root.join("versions")) {
            let name = dir.file_name()?.to_str()?.to_string();
            if !plain_dir(&dir) || name.starts_with('.') {
                continue;
            }
            let file = dir.join(format!("{name}.json"));
            if !file.is_file() {
                if children(&dir).is_empty() {
                    continue;
                }
                return None;
            }
            let json = read_json(&file)?;
            match json["assetIndex"]["id"].as_str().or_else(|| json["assets"].as_str()) {
                Some(id) => {
                    indexes.insert(id.to_string());
                }
                None => {
                    let base = json["inheritsFrom"].as_str()?;
                    self.root.join("versions").join(base).join(format!("{base}.json")).is_file().then_some(())?;
                }
            }
        }
        if indexes.is_empty() {
            return None;
        }
        let mut wanted = HashSet::new();
        for id in indexes {
            let index = read_json(&self.root.join("assets").join("indexes").join(format!("{id}.json")))?;
            for object in index["objects"].as_object()?.values() {
                wanted.insert(object["hash"].as_str()?.to_ascii_lowercase());
            }
        }
        Some(wanted)
    }

    fn spare_assets(&self) -> Vec<(PathBuf, u64)> {
        let Some(wanted) = self.wanted_objects() else { return Vec::new() };
        let mut all = Vec::new();
        files_in(&self.root.join("assets").join("objects"), &mut all);
        all.retain(|(path, _)| {
            path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.len() == 40 && n.bytes().all(|b| b.is_ascii_hexdigit()) && !wanted.contains(&n.to_ascii_lowercase()))
        });
        all
    }

    fn old_mods(&self) -> Vec<(PathBuf, u64)> {
        let mut found: Vec<(PathBuf, u64)> = Vec::new();
        files_in(&self.cache.join("cosmetics-mod"), &mut found);
        let known: Vec<(PathBuf, u64, Vec<u32>, String)> = found
            .into_iter()
            .filter_map(|(path, size)| {
                let (version, target) = mod_version(path.file_name()?.to_str()?)?;
                Some((path, size, version, target))
            })
            .collect();
        let mut newest: HashMap<&str, &Vec<u32>> = HashMap::new();
        for (_, _, version, target) in &known {
            let best = newest.entry(target).or_insert(version);
            if version > *best {
                *best = version;
            }
        }
        known.iter().filter(|(_, _, version, target)| newest[target.as_str()] != version).map(|(path, size, ..)| (path.clone(), *size)).collect()
    }

    fn find(&self, kind: Junk) -> Vec<(PathBuf, u64)> {
        let mut out = Vec::new();
        match kind {
            Junk::Assets => out = self.spare_assets(),
            Junk::Installers => {
                for name in [".forge-cache", ".neoforge-cache"] {
                    files_in(&self.root.join("versions").join(name), &mut out);
                }
            }
            Junk::Logs => {
                for game in &self.games {
                    out.extend(old_logs::spare(game));
                }
                out.retain(|(path, _)| rested(path));
            }
            Junk::ServerPacks => {
                for game in &self.games {
                    files_in(&game.join("downloads"), &mut out);
                    files_in(&game.join("server-resource-packs"), &mut out);
                }
                out.retain(|(path, _)| rested(path));
            }
            Junk::Unfinished => {
                for stage in children(&self.root.join("home").join("_unfinished")).into_iter().filter(|p| rested(p)) {
                    files_in(&stage, &mut out);
                }
                let mut parts = Vec::new();
                files_in(&self.cache.join("parts"), &mut parts);
                out.extend(parts.into_iter().filter(|(path, _)| rested(path)));
            }
            Junk::CosmeticsMod => out = self.old_mods(),
        }
        out.retain(|(path, _)| self.may_go(path, kind));
        out
    }

    fn may_go(&self, path: &Path, kind: Junk) -> bool {
        let Ok(inside) = path.strip_prefix(&self.root).or_else(|_| path.strip_prefix(&self.cache)) else {
            return self.games.iter().any(|g| path.strip_prefix(g).is_ok_and(|rest| !holds_keepsake(rest)));
        };
        kind == Junk::Unfinished || !holds_keepsake(inside)
    }

    fn report(&self) -> SpaceReport {
        let mut parts: HashMap<Part, u64> = HashMap::new();
        let mut add = |part: Part, bytes: u64| *parts.entry(part).or_default() += bytes;
        let labels: HashMap<PathBuf, (String, String)> = instances::library_snapshot()
            .map(|s| s.rows.into_iter().filter_map(|r| instances::existing_game_dir(&r.row_id).map(|d| (d, (r.row_id, r.label)))).collect())
            .unwrap_or_default();
        let mut builds = Vec::new();
        for game in &self.games {
            let mut own = 0;
            for path in children(game) {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
                let bytes = if plain_dir(&path) { weigh(&path) } else { path.symlink_metadata().map(|m| m.len()).unwrap_or(0) };
                match name.as_str() {
                    "saves" => add(Part::Worlds, bytes),
                    "backups" => add(Part::Copies, bytes),
                    "libraries" | "natives" => {
                        add(Part::Game, bytes);
                        continue;
                    }
                    _ => add(Part::Builds, bytes),
                }
                own += bytes;
            }
            if let Some((row_id, label)) = labels.get(game) {
                builds.push(BuildSize { row_id: row_id.clone(), label: label.clone(), bytes: own });
            }
        }
        add(Part::Builds, weigh(&self.root.join("home").join("_unfinished")));
        add(Part::Copies, weigh(&self.root.join("backups")));
        add(Part::Game, weigh(&self.root.join("versions")) + weigh(&self.root.join("assets")));
        let java = weigh(&self.java);
        add(Part::Java, java);
        let inner_java = if self.java.starts_with(&self.launcher) { java } else { 0 };
        add(Part::Launcher, weigh(&self.launcher).saturating_sub(inner_java));
        let mut junk = Vec::new();
        for id in Junk::ALL {
            let found = self.find(id);
            let bytes = found.iter().map(|(_, size)| size).sum();
            if let Some(part) = parts.get_mut(&id.part()) {
                *part = part.saturating_sub(bytes);
            }
            junk.push(Heap { id, bytes, files: found.len() });
        }
        builds.sort_by_key(|b| std::cmp::Reverse(b.bytes));
        let order = [Part::Worlds, Part::Copies, Part::Builds, Part::Game, Part::Java, Part::Launcher];
        let slices: Vec<Slice> = order.iter().map(|id| Slice { id: *id, bytes: parts.get(id).copied().unwrap_or(0) }).collect();
        let total = slices.iter().map(|s| s.bytes).sum::<u64>() + junk.iter().map(|j| j.bytes).sum::<u64>();
        SpaceReport { total, parts: slices, junk, builds }
    }

    fn clean(&self, kinds: &[Junk]) -> u64 {
        let mut freed = 0;
        for kind in kinds {
            for (path, size) in self.find(*kind) {
                if std::fs::remove_file(&path).is_ok() {
                    freed += size;
                }
            }
            if *kind == Junk::Unfinished {
                for stage in children(&self.root.join("home").join("_unfinished")) {
                    drop_empty(&stage);
                }
            }
        }
        freed
    }
}

fn holds_keepsake(inside: &Path) -> bool {
    inside.components().any(|c| c.as_os_str().to_str().is_some_and(|name| KEEPSAKES.iter().any(|k| name.eq_ignore_ascii_case(k))))
}

fn drop_empty(dir: &Path) {
    for child in children(dir).into_iter().filter(|c| plain_dir(c)) {
        drop_empty(&child);
    }
    let _ = std::fs::remove_dir(dir);
}

#[tauri::command]
pub async fn space_report() -> Result<SpaceReport, String> {
    tokio::task::spawn_blocking(|| Yard::here().map(|yard| yard.report())).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn space_clean(kinds: Vec<Junk>) -> Result<u64, String> {
    if install_control::game_running() || jobs::unfinished() {
        return Err(BUSY.into());
    }
    tokio::task::spawn_blocking(move || {
        let freed = Yard::here()?.clean(&kinds);
        launcher_log::append_line(&format!("Ресурсы: удалено лишнего {:.1} МБ ({kinds:?})", freed as f64 / 1_048_576.0));
        Ok(freed)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Tmp(PathBuf);

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn put(path: &Path, body: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
        let old = SystemTime::now() - Duration::from_secs(3 * 24 * 3600);
        std::fs::File::options().write(true).open(path).unwrap().set_modified(old).unwrap();
    }

    fn yard(name: &str) -> (Tmp, Yard) {
        let base = std::env::temp_dir().join(format!("bm-space-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("minecraft");
        let game = root.join("home").join("1.21");
        std::fs::create_dir_all(&game).unwrap();
        let yard = Yard { games: vec![game], cache: base.join("launcher/cache"), java: base.join("launcher/java"), launcher: base.join("launcher"), root };
        (Tmp(base), yard)
    }

    fn hash(c: char) -> String {
        c.to_string().repeat(40)
    }

    fn assets(yard: &Yard) {
        let used = hash('a');
        put(&yard.root.join("versions/1.21/1.21.json"), r#"{"assetIndex":{"id":"17"}}"#);
        put(&yard.root.join("versions/1.21-fabric/1.21-fabric.json"), r#"{"inheritsFrom":"1.21"}"#);
        put(&yard.root.join("assets/indexes/17.json"), &format!(r#"{{"objects":{{"x":{{"hash":"{used}","size":1}}}}}}"#));
        put(&yard.root.join("assets/objects/aa").join(&used), "used");
        put(&yard.root.join("assets/objects/bb").join(hash('b')), "spare");
    }

    #[test]
    fn worlds_copies_and_screenshots_survive_every_cleaning() {
        let (_tmp, yard) = yard("worlds");
        assets(&yard);
        let game = yard.games[0].clone();
        let dear = ["saves/Дом/level.dat", "saves/Дом/logs/2024-01-01-1.log.gz", "saves/Дом/downloads/a.bin", "backups/Дом.zip", "screenshots/1.png", "mods/a.jar", "options.txt", "logs/latest.log"];
        for file in dear {
            put(&game.join(file), "мир");
        }
        put(&yard.root.join("backups/full.zip"), "копия");
        put(&game.join("downloads/pack.bin"), "12345");
        assert_eq!(yard.clean(&Junk::ALL), 5 + 5);
        for file in dear {
            assert!(game.join(file).is_file(), "{file}");
        }
        assert!(yard.root.join("backups/full.zip").is_file());
        assert!(!game.join("downloads/pack.bin").exists());
    }

    #[test]
    fn only_sounds_nobody_needs_are_spare() {
        let (_tmp, yard) = yard("assets");
        assets(&yard);
        let found = yard.find(Junk::Assets);
        assert_eq!(found.len(), 1);
        assert!(found[0].0.ends_with(hash('b')));
        put(&yard.root.join("versions/broken/broken.json"), "{");
        assert!(yard.find(Junk::Assets).is_empty());
    }

    #[test]
    fn an_unfinished_download_goes_and_a_fresh_one_stays() {
        let (_tmp, yard) = yard("unfinished");
        put(&yard.cache.join("parts/old.part"), "1234");
        let fresh = yard.cache.join("parts/fresh.part");
        std::fs::write(&fresh, "12").unwrap();
        assert_eq!(yard.clean(&[Junk::Unfinished]), 4);
        assert!(fresh.is_file());
    }

    #[test]
    fn the_newest_mod_of_every_game_stays() {
        let (_tmp, yard) = yard("mods");
        let dir = yard.cache.join("cosmetics-mod");
        for name in ["bm-cosmetics-0.9.0-fabric-26.4.jar", "bm-cosmetics-0.12.0-fabric-26.4.jar", "bm-cosmetics-0.12.1-fabric-26.4.jar", "bm-cosmetics-0.12.0-fabric-1.20.1.jar", "list.json"] {
            put(&dir.join(name), "x");
        }
        let mut gone: Vec<String> = yard.find(Junk::CosmeticsMod).iter().map(|(p, _)| p.file_name().unwrap().to_string_lossy().to_string()).collect();
        gone.sort();
        assert_eq!(gone, ["bm-cosmetics-0.12.0-fabric-26.4.jar", "bm-cosmetics-0.9.0-fabric-26.4.jar"]);
    }

    #[test]
    fn the_parts_add_up_to_the_total() {
        let (_tmp, yard) = yard("sum");
        assets(&yard);
        put(&yard.games[0].join("saves/A/level.dat"), "12345");
        put(&yard.games[0].join("mods/a.jar"), "123");
        put(&yard.java.join("21/bin/java"), "1234567");
        let report = yard.report();
        let size = |id: Part| report.parts.iter().find(|p| p.id == id).unwrap().bytes;
        assert_eq!((size(Part::Worlds), size(Part::Builds), size(Part::Java)), (5, 3, 7));
        assert_eq!(report.total, weigh(&yard.root) + weigh(&yard.launcher));
    }
}
