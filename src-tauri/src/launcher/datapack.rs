use std::collections::BTreeMap;
use std::fs::File;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::launcher::world_backup::WorldBackup;

const ABOUT: &str = "pack.mcmeta";
const FUNCTION: &str = ".mcfunction";
const MOST_FILES: usize = 6000;
const MOST_BYTES: usize = 8 * 1024 * 1024;
const FOREIGN: &str = "В этом мире уже есть чужой датапак с таким же именем, я его не трогаю";
pub const OPEN: &str = "Этот мир сейчас открыт в игре. Выйди из него в главное меню и попробуй ещё раз.";

pub struct Kind {
    pack: &'static str,
    book: &'static str,
    fresh: &'static str,
    stale: &'static str,
}

pub const RECIPES: Kind = Kind { pack: "bm-recipes", book: "bm-recipes.json", fresh: ".bm-recipes-new", stale: ".bm-recipes-old" };
pub const BOSSES: Kind = Kind { pack: "bm-bosses", book: "bm-bosses.json", fresh: ".bm-bosses-new", stale: ".bm-bosses-old" };
pub const SONGS: Kind = Kind { pack: "bm-songs", book: "bm-songs.json", fresh: ".bm-songs-new", stale: ".bm-songs-old" };

pub type Pages = BTreeMap<String, String>;

fn safe(kind: &Kind, path: &str) -> bool {
    let known = path == ABOUT || path == kind.book || path.starts_with("data/") || path.starts_with("here/data/");
    let plain = |part: &str| !part.is_empty() && !part.starts_with('.') && !part.ends_with('.') && part.bytes().all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'_' | b'-' | b'.'));
    known && path.split('/').all(plain)
}

pub fn check(kind: &Kind, pages: &Pages) -> Result<(), String> {
    if pages.is_empty() {
        return Ok(());
    }
    let bytes: usize = pages.values().map(String::len).sum();
    if pages.len() > MOST_FILES || bytes > MOST_BYTES {
        return Err("Слишком много всего для одного мира".into());
    }
    if !pages.contains_key(ABOUT) || !pages.contains_key(kind.book) || !pages.keys().all(|p| safe(kind, p)) {
        return Err("Непонятный датапак".into());
    }
    if pages.iter().filter(|(path, _)| !path.ends_with(FUNCTION)).any(|(_, text)| serde_json::from_str::<Value>(text).is_err()) {
        return Err("Датапак записан с ошибкой".into());
    }
    Ok(())
}

#[cfg(windows)]
fn held(lock: &Path) -> bool {
    use std::io::Read;
    const SHARING: i32 = 32;
    const LOCKED: i32 = 33;
    let tried = File::open(lock).and_then(|mut f| f.read(&mut [0u8; 1]));
    tried.is_err_and(|e| matches!(e.raw_os_error(), Some(SHARING | LOCKED)))
}

#[cfg(unix)]
fn held(lock: &Path) -> bool {
    use std::os::fd::AsRawFd;
    let Ok(file) = File::options().read(true).write(true).open(lock) else { return false };
    let mut ask: libc::flock = unsafe { std::mem::zeroed() };
    ask.l_type = libc::F_WRLCK as _;
    ask.l_whence = libc::SEEK_SET as _;
    let told = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_GETLK, &mut ask) };
    told == 0 && ask.l_type != libc::F_UNLCK as libc::c_short
}

pub struct Shelf {
    kind: &'static Kind,
    game_dir: PathBuf,
    name: String,
    dir: PathBuf,
}

impl Shelf {
    pub fn new(kind: &'static Kind, game_dir: &Path, world: &str) -> Result<Self, String> {
        let name = world.trim();
        if name.is_empty() || name == "." || name == ".." || name.contains(['/', '\\']) {
            return Err("Непонятное имя мира".into());
        }
        let dir = game_dir.join("saves").join(name);
        if !dir.join("level.dat").is_file() {
            return Err(format!("Мира «{name}» нет"));
        }
        Ok(Self { kind, game_dir: game_dir.into(), name: name.into(), dir })
    }

    fn place(&self) -> PathBuf {
        self.dir.join("datapacks").join(self.kind.pack)
    }

    pub fn open(&self) -> bool {
        held(&self.dir.join("session.lock"))
    }

    pub fn book(&self) -> Result<Value, String> {
        let place = self.place();
        let stale = self.dir.join(self.kind.stale);
        let place = if place.exists() || !stale.exists() { place } else { stale };
        match std::fs::read(place.join(self.kind.book)) {
            Ok(bytes) => serde_json::from_slice(&bytes).map_err(|_| "Список нашего датапака в этом мире повреждён, я его не трогаю".into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && place.exists() => Err(FOREIGN.into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(json!([])),
            Err(e) => Err(e.to_string()),
        }
    }

    fn copied(&self, backup: &WorldBackup) -> bool {
        let played = std::fs::metadata(self.dir.join("level.dat")).and_then(|m| m.modified()).ok();
        let played = played.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs() as i64);
        let last = backup.copies(&self.name).into_iter().map(|c| c.created).max();
        matches!((played, last), (Some(played), Some(last)) if last > played)
    }

    fn tidy(&self) -> Result<(), String> {
        let (place, fresh, stale) = (self.place(), self.dir.join(self.kind.fresh), self.dir.join(self.kind.stale));
        if stale.exists() && !place.exists() {
            std::fs::rename(&stale, &place).map_err(|e| e.to_string())?;
        }
        for left in [fresh, stale] {
            if left.exists() {
                std::fs::remove_dir_all(&left).map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    pub fn put(&self, pages: &Pages) -> Result<(), String> {
        check(self.kind, pages)?;
        if self.open() {
            return Err(OPEN.into());
        }
        self.book()?;
        let backup = WorldBackup::new(&self.game_dir);
        if !self.copied(&backup) {
            backup.copy_world(&self.name)?;
        }
        self.tidy()?;
        let (place, fresh, stale) = (self.place(), self.dir.join(self.kind.fresh), self.dir.join(self.kind.stale));
        if !pages.is_empty() {
            let laid = lay(&fresh, pages).and_then(|()| std::fs::create_dir_all(self.dir.join("datapacks")).map_err(|e| e.to_string()));
            if let Err(e) = laid {
                let _ = std::fs::remove_dir_all(&fresh);
                return Err(e);
            }
        }
        if place.exists() {
            std::fs::rename(&place, &stale).map_err(|e| e.to_string())?;
        }
        if !pages.is_empty() {
            if let Err(e) = std::fs::rename(&fresh, &place) {
                let _ = std::fs::rename(&stale, &place);
                let _ = std::fs::remove_dir_all(&fresh);
                return Err(e.to_string());
            }
        }
        let _ = std::fs::remove_dir_all(&stale);
        Ok(())
    }
}

fn lay(root: &Path, pages: &Pages) -> Result<(), String> {
    for (name, text) in pages {
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::write(&path, text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn zipped(kind: &Kind, pages: &Pages) -> Result<Vec<u8>, String> {
    use std::io::Write;
    check(kind, pages)?;
    if pages.is_empty() {
        return Err("Датапак пустой".into());
    }
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default();
    for (name, text) in pages {
        zip.start_file(name.as_str(), options).map_err(|e| e.to_string())?;
        zip.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn world(test: &str) -> (PathBuf, Shelf) {
        let game = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&game);
        std::fs::create_dir_all(game.join("saves/Мой мир/datapacks/other")).unwrap();
        std::fs::write(game.join("saves/Мой мир/level.dat"), b"level").unwrap();
        std::fs::write(game.join("saves/Мой мир/datapacks/other/pack.mcmeta"), b"{}").unwrap();
        let shelf = Shelf::new(&RECIPES, &game, "Мой мир").unwrap();
        (game, shelf)
    }

    fn pages(names: &[&str]) -> Pages {
        let mut pages: Pages = names.iter().map(|n| (format!("data/bm_workshop/recipe/{n}.json"), "{}".to_owned())).collect();
        pages.insert(ABOUT.into(), "{}".into());
        pages.insert(RECIPES.book.into(), serde_json::to_string(names).unwrap());
        pages
    }

    fn age(path: &Path, seconds: u64) {
        let when = std::time::SystemTime::now() - std::time::Duration::from_secs(seconds);
        File::options().write(true).open(path).unwrap().set_modified(when).unwrap();
    }

    #[test]
    fn recipes_come_change_and_leave_without_touching_the_rest() {
        let (game, shelf) = world("recipes-world");
        let level = game.join("saves/Мой мир/level.dat");
        age(&level, 100);
        let backup = WorldBackup::new(&game);
        assert_eq!(shelf.book().unwrap(), json!([]));
        shelf.put(&pages(&["a", "b"])).unwrap();
        assert_eq!(backup.copies("Мой мир").len(), 1);
        assert_eq!(shelf.book().unwrap(), json!(["a", "b"]));
        shelf.put(&pages(&["b"])).unwrap();
        assert_eq!(backup.copies("Мой мир").len(), 1);
        assert!(!shelf.place().join("data/bm_workshop/recipe/a.json").exists());
        assert!(shelf.place().join("data/bm_workshop/recipe/b.json").exists());
        File::options().write(true).open(&level).unwrap().set_modified(std::time::SystemTime::now() + std::time::Duration::from_secs(5)).unwrap();
        shelf.put(&Pages::new()).unwrap();
        assert_eq!(backup.copies("Мой мир").len(), 2);
        assert!(!shelf.place().exists() && !shelf.dir.join(RECIPES.fresh).exists() && !shelf.dir.join(RECIPES.stale).exists());
        assert!(game.join("saves/Мой мир/datapacks/other/pack.mcmeta").exists());
        assert_eq!(std::fs::read(&level).unwrap(), b"level");
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn broken_swap_heals_and_foreign_pack_stays() {
        let (game, shelf) = world("recipes-heal");
        shelf.put(&pages(&["a"])).unwrap();
        std::fs::rename(shelf.place(), shelf.dir.join(RECIPES.stale)).unwrap();
        assert_eq!(shelf.book().unwrap(), json!(["a"]));
        shelf.tidy().unwrap();
        assert_eq!(shelf.book().unwrap(), json!(["a"]));
        std::fs::remove_file(shelf.place().join(RECIPES.book)).unwrap();
        assert_eq!(shelf.book().unwrap_err(), FOREIGN);
        assert_eq!(shelf.put(&pages(&["b"])).unwrap_err(), FOREIGN);
        assert!(shelf.place().join("data/bm_workshop/recipe/a.json").exists());
        let _ = std::fs::remove_dir_all(&game);
    }

    #[test]
    fn only_plain_names_and_real_json_pass() {
        for bad in ["../x.json", "data/../x.json", "data/A.json", "data//x", "level.dat", "data/a:b.json", "C:/x", "data/x\\y", "data/.x"] {
            let mut list = pages(&["a"]);
            list.insert(bad.into(), "{}".into());
            assert!(check(&RECIPES, &list).is_err(), "{bad}");
        }
        let mut list = pages(&["a"]);
        list.insert("data/x.json".into(), "{oops".into());
        assert!(check(&RECIPES, &list).is_err());
        assert!(Shelf::new(&RECIPES, Path::new("x"), "../y").is_err());
        assert!(zipped(&RECIPES, &pages(&["a"])).unwrap().starts_with(b"PK"));
        assert!(zipped(&RECIPES, &Pages::new()).is_err());
        assert!(check(&BOSSES, &pages(&["a"])).is_err());
        let mut list = pages(&["a"]);
        list.insert("data/bm_bosses/function/a.mcfunction".into(), "say hi".into());
        assert!(check(&RECIPES, &list).is_ok());
    }

    #[cfg(windows)]
    #[test]
    fn world_open_in_the_game_is_refused() {
        use std::os::windows::fs::OpenOptionsExt;
        let (game, shelf) = world("recipes-open");
        let lock = game.join("saves/Мой мир/session.lock");
        std::fs::write(&lock, "☃").unwrap();
        assert!(!shelf.open());
        let game_holds = File::options().write(true).share_mode(0).open(&lock).unwrap();
        assert!(shelf.open());
        assert_eq!(shelf.put(&pages(&["a"])).unwrap_err(), OPEN);
        assert!(!shelf.place().exists() && WorldBackup::new(&game).copies("Мой мир").is_empty());
        drop(game_holds);
        let _ = std::fs::remove_dir_all(&game);
    }
}
