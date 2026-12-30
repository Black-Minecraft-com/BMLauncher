use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Serialize};

use crate::launcher::game_options::GameOptions;
use crate::launcher::{home, install_control, instances, launcher_log, paths, play_stats, server_list, whole_file};

const COMMANDS: &str = "command_history.txt";
const COMMANDS_MOST: usize = 50;
const COMMANDS_SINCE: u32 = 3463;
const TOOLBARS: &str = "hotbar.nbt";
const TOOLBARS_AGE: &str = "hotbar.age";
const PACKS: &str = "resourcepacks";
const SEEN: &str = "seen";
const OWN_OPTIONS: [&str; 6] = ["version", "resourcePacks", "incompatibleResourcePacks", "lastServer", "onboardAccessibility", "tutorialStep"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Options,
    Servers,
    Commands,
    Toolbars,
    Packs,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SyncPrefs {
    pub on: Vec<Kind>,
    pub apart: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct Seen {
    servers: Vec<String>,
    commands: Vec<String>,
    packs: Vec<String>,
}

struct Shelf {
    dir: PathBuf,
}

struct Build<'a> {
    row: &'a str,
    dir: &'a Path,
    version: &'a str,
}

static TURN: Mutex<()> = Mutex::new(());

fn turn() -> MutexGuard<'static, ()> {
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn prefs_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("sync.json"))
}

fn load_prefs() -> SyncPrefs {
    prefs_path().ok().and_then(|p| std::fs::read(p).ok()).and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default()
}

fn save_prefs(prefs: &SyncPrefs) -> Result<(), String> {
    whole_file::write(&prefs_path()?, &serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?)
}

fn merged(shared: &[String], here: &[String], seen: &[String], same: impl Fn(&str, &str) -> bool) -> Vec<String> {
    let has = |list: &[String], x: &str| list.iter().any(|y| same(x, y));
    let mut out: Vec<String> = shared.iter().filter(|x| has(here, x) || !has(seen, x)).cloned().collect();
    for x in here {
        if !has(&out, x) && !(has(seen, x) && !has(shared, x)) {
            out.push(x.clone());
        }
    }
    out
}

fn shape(value: &str) -> u8 {
    match value {
        "true" | "false" => 0,
        v if v.parse::<f64>().is_ok() => 1,
        v if v.starts_with('"') => 2,
        v if v.starts_with("key.") => 3,
        v if v.bytes().any(|b| b.is_ascii_uppercase()) => 4,
        _ => 5,
    }
}

fn age(dir: &Path) -> Option<u32> {
    GameOptions::read(dir)?.get("version")?.trim().parse().ok()
}

fn number(version: &str) -> Option<Vec<u32>> {
    let head = version.split('-').next()?;
    let numbers = head.split('.').map(|n| n.parse().ok()).collect::<Option<Vec<u32>>>()?;
    (numbers.len() > 1).then_some(numbers)
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path).unwrap_or_default().lines().filter(|l| !l.trim().is_empty()).map(str::to_string).collect()
}

fn text(lines: &[String]) -> Vec<u8> {
    lines.iter().map(|l| format!("{l}\n")).collect::<String>().into_bytes()
}

fn write_if_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    if std::fs::read(path).is_ok_and(|old| old == bytes) {
        return Ok(());
    }
    whole_file::write(path, bytes)
}

fn zips(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|k| k.is_file()))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| n.to_ascii_lowercase().ends_with(".zip"))
        .collect()
}

fn lend(from: &Path, to: &Path) -> Result<(), String> {
    if to.exists() {
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::hard_link(from, to).or_else(|_| whole_file::copy(from, to).map_err(std::io::Error::other)).map_err(|e| e.to_string())
}

impl Shelf {
    fn open() -> Result<Self, String> {
        let h = home::load_home()?;
        Ok(Self { dir: paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref())?.join("sync") })
    }

    fn seen_path(&self, row: &str) -> PathBuf {
        use sha1::{Digest, Sha1};
        self.dir.join(SEEN).join(format!("{:x}.json", Sha1::digest(row.as_bytes())))
    }

    fn seen(&self, row: &str) -> Seen {
        std::fs::read(self.seen_path(row)).ok().and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default()
    }

    fn remember(&self, row: &str, seen: &Seen) -> Result<(), String> {
        write_if_new(&self.seen_path(row), &serde_json::to_vec(seen).map_err(|e| e.to_string())?)
    }

    fn push(&self, build: &Build, on: &[Kind]) -> Vec<String> {
        let mut seen = self.seen(build.row);
        let mut bad = Vec::new();
        for kind in on {
            let done = match kind {
                Kind::Options => self.push_options(build),
                Kind::Servers => self.push_servers(build, &mut seen),
                Kind::Commands => self.push_commands(build, &mut seen),
                Kind::Toolbars => self.push_toolbars(build),
                Kind::Packs => self.push_packs(build, &mut seen),
            };
            bad.extend(done.err().map(|e| format!("{kind:?}: {e}")));
        }
        bad.extend(self.remember(build.row, &seen).err());
        bad
    }

    fn pull(&self, build: &Build, on: &[Kind]) -> Vec<String> {
        let mut seen = self.seen(build.row);
        let mut bad = Vec::new();
        for kind in on {
            let done = match kind {
                Kind::Options => self.pull_options(build),
                Kind::Servers => self.pull_servers(build, &mut seen),
                Kind::Commands => self.pull_commands(build, &mut seen),
                Kind::Toolbars => self.pull_toolbars(build),
                Kind::Packs => self.pull_packs(build, &mut seen),
            };
            bad.extend(done.err().map(|e| format!("{kind:?}: {e}")));
        }
        bad.extend(self.remember(build.row, &seen).err());
        bad
    }

    fn push_options(&self, build: &Build) -> Result<(), String> {
        let Some(options) = GameOptions::read(build.dir) else { return Ok(()) };
        options.write(&self.dir)?;
        write_if_new(&self.dir.join("options.from"), build.version.as_bytes())
    }

    fn pull_options(&self, build: &Build) -> Result<(), String> {
        let Some(shared) = GameOptions::read(&self.dir) else { return Ok(()) };
        let Some(mut mine) = GameOptions::read(build.dir) else {
            let from = std::fs::read_to_string(self.dir.join("options.from")).unwrap_or_default();
            let (Some(from), Some(here)) = (number(&from), number(build.version)) else { return Ok(()) };
            if from > here {
                return Ok(());
            }
            return GameOptions::only(&shared, |k| !OWN_OPTIONS.contains(&k)).write(build.dir);
        };
        let mut touched = false;
        for (key, value) in shared.pairs().filter(|(k, _)| !OWN_OPTIONS.contains(k)) {
            let fits = mine.get(key).is_some_and(|old| old != value && shape(old) == shape(value));
            if fits {
                mine.put(key, value.to_string());
                touched = true;
            }
        }
        if touched { mine.write(build.dir) } else { Ok(()) }
    }

    fn push_servers(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        let here = server_list::addresses(build.dir);
        if here.is_empty() && !build.dir.join("servers.dat").is_file() {
            return Ok(());
        }
        let shared = server_list::addresses(&self.dir);
        let next = merged(&shared, &here, &seen.servers, server_list::same_server);
        server_list::arrange(&self.dir, &next, build.dir)?;
        seen.servers = here;
        Ok(())
    }

    fn pull_servers(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        let shared = server_list::addresses(&self.dir);
        if shared.is_empty() && !self.dir.join("servers.dat").is_file() {
            return Ok(());
        }
        let here = server_list::addresses(build.dir);
        let next = merged(&shared, &here, &seen.servers, server_list::same_server);
        server_list::arrange(build.dir, &next, &self.dir)?;
        seen.servers = next;
        Ok(())
    }

    fn push_commands(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        let here = lines(&build.dir.join(COMMANDS));
        if here.is_empty() {
            return Ok(());
        }
        let shared = lines(&self.dir.join(COMMANDS));
        let mut next: Vec<String> = shared.into_iter().filter(|l| !here.contains(l)).collect();
        next.extend(here.iter().cloned());
        let skip = next.len().saturating_sub(COMMANDS_MOST);
        write_if_new(&self.dir.join(COMMANDS), &text(&next[skip..]))?;
        seen.commands = here;
        Ok(())
    }

    fn pull_commands(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        let shared = lines(&self.dir.join(COMMANDS));
        if shared.is_empty() || age(build.dir).is_none_or(|a| a < COMMANDS_SINCE) {
            return Ok(());
        }
        let path = build.dir.join(COMMANDS);
        let mut next: Vec<String> = lines(&path).into_iter().filter(|l| !shared.contains(l) && !seen.commands.contains(l)).collect();
        next.extend(shared);
        let skip = next.len().saturating_sub(COMMANDS_MOST);
        write_if_new(&path, &text(&next[skip..]))?;
        seen.commands = next[skip..].to_vec();
        Ok(())
    }

    fn push_toolbars(&self, build: &Build) -> Result<(), String> {
        let (Ok(bytes), Some(age)) = (std::fs::read(build.dir.join(TOOLBARS)), age(build.dir)) else { return Ok(()) };
        let shared = std::fs::read(self.dir.join(TOOLBARS)).unwrap_or_default();
        if bytes.is_empty() || bytes == shared {
            return Ok(());
        }
        write_if_new(&self.dir.join(TOOLBARS), &bytes)?;
        write_if_new(&self.dir.join(TOOLBARS_AGE), age.to_string().as_bytes())
    }

    fn pull_toolbars(&self, build: &Build) -> Result<(), String> {
        let (Ok(bytes), Some(here)) = (std::fs::read(self.dir.join(TOOLBARS)), age(build.dir)) else { return Ok(()) };
        let from = std::fs::read_to_string(self.dir.join(TOOLBARS_AGE)).ok().and_then(|t| t.trim().parse::<u32>().ok());
        if from.is_none_or(|from| from > here) {
            return Ok(());
        }
        let path = build.dir.join(TOOLBARS);
        if path.is_file() && !build.dir.join("hotbar.nbt.before-sync").exists() {
            whole_file::copy(&path, &build.dir.join("hotbar.nbt.before-sync"))?;
        }
        write_if_new(&path, &bytes)
    }

    fn push_packs(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        let here = zips(&build.dir.join(PACKS));
        let shared = zips(&self.dir.join(PACKS));
        for name in &here {
            if !shared.contains(name) && !seen.packs.contains(name) {
                lend(&build.dir.join(PACKS).join(name), &self.dir.join(PACKS).join(name))?;
            }
        }
        for name in seen.packs.iter().filter(|n| shared.contains(n) && !here.contains(n)) {
            std::fs::remove_file(self.dir.join(PACKS).join(name)).map_err(|e| e.to_string())?;
        }
        seen.packs = here;
        Ok(())
    }

    fn pull_packs(&self, build: &Build, seen: &mut Seen) -> Result<(), String> {
        for name in zips(&self.dir.join(PACKS)) {
            lend(&self.dir.join(PACKS).join(&name), &build.dir.join(PACKS).join(&name))?;
        }
        seen.packs = zips(&build.dir.join(PACKS));
        Ok(())
    }
}

fn ready(row: &str) -> Option<(Shelf, Vec<Kind>)> {
    let prefs = load_prefs();
    if prefs.on.is_empty() || prefs.apart.iter().any(|r| r == row) {
        return None;
    }
    Some((Shelf::open().ok()?, prefs.on))
}

fn tell(row: &str, bad: Vec<String>) {
    for e in bad {
        launcher_log::append_line(&format!("Синхронизация, сборка {row}: {e}"));
    }
}

pub fn before_game(row: &str, dir: &Path, version: &str) {
    if install_control::running_in(dir) {
        return;
    }
    let _turn = turn();
    if let Some((shelf, on)) = ready(row) {
        tell(row, shelf.pull(&Build { row, dir, version }, &on));
    }
}

pub fn after_game(row: &str, dir: &Path, version: &str) {
    let _turn = turn();
    if let Some((shelf, on)) = ready(row) {
        tell(row, shelf.push(&Build { row, dir, version }, &on));
    }
}

fn gather(shelf: &Shelf, kind: Kind, apart: &[String]) {
    let mut played: Vec<_> = play_stats::load_all().into_iter().filter(|(row, s)| s.last_played > 0 && !apart.contains(row)).collect();
    played.sort_by_key(|(_, s)| s.last_played);
    for (row, _) in played {
        let Ok((version, dir)) = instances::resolve_launch_target(&row) else { continue };
        tell(&row, shelf.push(&Build { row: &row, dir: &dir, version: &version }, &[kind]));
    }
}

#[tauri::command]
pub fn sync_prefs() -> SyncPrefs {
    load_prefs()
}

#[tauri::command]
pub async fn sync_set(kind: Kind, on: bool) -> Result<SyncPrefs, String> {
    tokio::task::spawn_blocking(move || {
        let _turn = turn();
        let mut prefs = load_prefs();
        let was = prefs.on.contains(&kind);
        prefs.on.retain(|k| *k != kind);
        if on {
            prefs.on.push(kind);
            if !was {
                let shelf = Shelf::open()?;
                std::fs::create_dir_all(&shelf.dir).map_err(|e| e.to_string())?;
                gather(&shelf, kind, &prefs.apart);
            }
        }
        save_prefs(&prefs)?;
        launcher_log::append_line(&format!("Синхронизация: {kind:?} {}", if on { "включена" } else { "выключена" }));
        Ok(prefs)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn sync_apart(row_id: String, apart: bool) -> Result<SyncPrefs, String> {
    let _turn = turn();
    let mut prefs = load_prefs();
    let mut list: HashSet<String> = prefs.apart.drain(..).collect();
    if apart {
        list.insert(row_id);
    } else {
        list.remove(&row_id);
    }
    prefs.apart = list.into_iter().collect();
    prefs.apart.sort();
    save_prefs(&prefs)?;
    Ok(prefs)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Yard(PathBuf);

    impl Drop for Yard {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Yard {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("bm-sync-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn shelf(&self) -> Shelf {
            Shelf { dir: self.0.join("sync") }
        }

        fn dir(&self, name: &str, options: &str) -> PathBuf {
            let dir = self.0.join(name);
            std::fs::create_dir_all(&dir).unwrap();
            if !options.is_empty() {
                std::fs::write(dir.join("options.txt"), options).unwrap();
            }
            dir
        }
    }

    fn build<'a>(row: &'a str, dir: &'a Path, version: &'a str) -> Build<'a> {
        Build { row, dir, version }
    }

    fn none(bad: Vec<String>) {
        assert!(bad.is_empty(), "{bad:?}");
    }

    #[test]
    fn settings_travel_but_never_break_another_version() {
        let yard = Yard::new("options");
        let shelf = yard.shelf();
        let new = yard.dir("new", "version:4000\nfov:0.5\nlang:ru_ru\nkey_key.jump:key.keyboard.space\nresourcePacks:[\"a\"]\nfresh:true\ngraphicsMode:1\n");
        let old = yard.dir("old", "version:1343\nfov:0.0\nlang:en_US\nkey_key.jump:57\nresourcePacks:[]\ngraphicsMode:true\n");
        none(shelf.push(&build("new", &new, "1.21.4"), &[Kind::Options]));
        none(shelf.pull(&build("old", &old, "1.12.2"), &[Kind::Options]));
        let got = GameOptions::read(&old).unwrap();
        assert_eq!(got.get("fov"), Some("0.5"));
        for (key, value) in [("version", "1343"), ("lang", "en_US"), ("key_key.jump", "57"), ("resourcePacks", "[]"), ("graphicsMode", "true")] {
            assert_eq!(got.get(key), Some(value), "{key}");
        }
        assert_eq!(got.get("fresh"), None);
    }

    #[test]
    fn a_new_build_starts_with_shared_settings_only_if_it_is_not_older() {
        let yard = Yard::new("fresh");
        let shelf = yard.shelf();
        let from = yard.dir("from", "version:4000\nfov:0.5\nresourcePacks:[\"a\"]\n");
        none(shelf.push(&build("from", &from, "1.21.4-fabric"), &[Kind::Options]));
        let (older, newer) = (yard.dir("older", ""), yard.dir("newer", ""));
        none(shelf.pull(&build("older", &older, "1.8.9"), &[Kind::Options]));
        none(shelf.pull(&build("newer", &newer, "26.4"), &[Kind::Options]));
        assert!(GameOptions::read(&older).is_none());
        let got = GameOptions::read(&newer).unwrap();
        assert_eq!((got.get("fov"), got.get("version"), got.get("resourcePacks")), (Some("0.5"), Some("4000"), None));
    }

    #[test]
    fn a_server_added_or_removed_in_one_build_follows_to_the_others() {
        let yard = Yard::new("servers");
        let shelf = yard.shelf();
        let (a, b) = (yard.dir("a", ""), yard.dir("b", ""));
        server_list::remember(&a, "Один", "one.example").unwrap();
        server_list::remember(&b, "Два", "two.example").unwrap();
        let on = [Kind::Servers];
        none(shelf.push(&build("a", &a, "1.21"), &on));
        none(shelf.push(&build("b", &b, "1.21"), &on));
        none(shelf.pull(&build("a", &a, "1.21"), &on));
        let mut both = server_list::addresses(&a);
        both.sort();
        assert_eq!(both, ["one.example", "two.example"]);
        assert!(server_list::entries(&a).iter().any(|(name, _)| name == "Два"));
        server_list::forget(&a, |_, ip| ip == "one.example").unwrap();
        none(shelf.push(&build("a", &a, "1.21"), &on));
        server_list::remember(&b, "Три", "three.example").unwrap();
        none(shelf.pull(&build("b", &b, "1.21"), &on));
        let mut left = server_list::addresses(&b);
        left.sort();
        assert_eq!(left, ["three.example", "two.example"]);
    }

    #[test]
    fn a_build_without_a_list_wipes_nobody() {
        let yard = Yard::new("empty");
        let shelf = yard.shelf();
        let (a, empty) = (yard.dir("a", ""), yard.dir("empty", ""));
        server_list::remember(&a, "Один", "one.example").unwrap();
        none(shelf.push(&build("a", &a, "1.21"), &[Kind::Servers]));
        none(shelf.push(&build("empty", &empty, "1.21"), &[Kind::Servers]));
        assert_eq!(server_list::addresses(&shelf.dir), ["one.example"]);
    }

    #[test]
    fn commands_join_and_old_games_get_no_strange_files() {
        let yard = Yard::new("commands");
        let shelf = yard.shelf();
        let a = yard.dir("a", "version:4000\n");
        let b = yard.dir("b", "version:4000\n");
        let old = yard.dir("old", "version:1343\n");
        std::fs::write(a.join(COMMANDS), "/time set day\n/home\n").unwrap();
        std::fs::write(b.join(COMMANDS), "/home\n/fly\n").unwrap();
        none(shelf.push(&build("a", &a, "1.21"), &[Kind::Commands]));
        none(shelf.push(&build("b", &b, "1.21"), &[Kind::Commands]));
        none(shelf.pull(&build("a", &a, "1.21"), &[Kind::Commands]));
        none(shelf.pull(&build("old", &old, "1.12.2"), &[Kind::Commands]));
        assert_eq!(lines(&a.join(COMMANDS)), ["/time set day", "/home", "/fly"]);
        assert!(!old.join(COMMANDS).exists());
    }

    #[test]
    fn toolbars_never_go_back_in_time() {
        let yard = Yard::new("toolbars");
        let shelf = yard.shelf();
        let new = yard.dir("new", "version:4000\n");
        let old = yard.dir("old", "version:1343\n");
        let next = yard.dir("next", "version:4200\n");
        std::fs::write(new.join(TOOLBARS), b"new").unwrap();
        std::fs::write(old.join(TOOLBARS), b"old").unwrap();
        std::fs::write(next.join(TOOLBARS), b"mine").unwrap();
        none(shelf.push(&build("new", &new, "1.21"), &[Kind::Toolbars]));
        none(shelf.pull(&build("old", &old, "1.12.2"), &[Kind::Toolbars]));
        none(shelf.pull(&build("next", &next, "26.4"), &[Kind::Toolbars]));
        assert_eq!(std::fs::read(old.join(TOOLBARS)).unwrap(), b"old");
        assert_eq!(std::fs::read(next.join(TOOLBARS)).unwrap(), b"new");
        assert_eq!(std::fs::read(next.join("hotbar.nbt.before-sync")).unwrap(), b"mine");
    }

    #[test]
    fn packs_are_shared_and_never_deleted_from_a_build() {
        let yard = Yard::new("packs");
        let shelf = yard.shelf();
        let (a, b) = (yard.dir("a", ""), yard.dir("b", ""));
        std::fs::create_dir_all(a.join(PACKS)).unwrap();
        std::fs::write(a.join(PACKS).join("one.zip"), b"1").unwrap();
        std::fs::write(a.join(PACKS).join("note.txt"), b"1").unwrap();
        let on = [Kind::Packs];
        none(shelf.push(&build("a", &a, "1.21"), &on));
        none(shelf.pull(&build("b", &b, "1.21"), &on));
        assert_eq!(zips(&b.join(PACKS)), ["one.zip"]);
        assert!(!b.join(PACKS).join("note.txt").exists());
        std::fs::remove_file(a.join(PACKS).join("one.zip")).unwrap();
        none(shelf.push(&build("a", &a, "1.21"), &on));
        assert!(zips(&shelf.dir.join(PACKS)).is_empty());
        none(shelf.pull(&build("b", &b, "1.21"), &on));
        none(shelf.push(&build("b", &b, "1.21"), &on));
        assert_eq!(zips(&b.join(PACKS)), ["one.zip"]);
        assert!(zips(&shelf.dir.join(PACKS)).is_empty());
    }
}
