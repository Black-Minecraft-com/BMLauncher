use std::collections::HashMap;
use std::path::{Path, PathBuf};

use super::{data_dir, dir_key, read_json, LauncherSource};
use crate::launcher::launcher_import::found::{FoundInstance, LauncherKind};
use crate::launcher::launcher_import::profile::{version_token, GameDirProbe, GameProfile, Loader};

const DB_LIMIT: u64 = 64 * 1024 * 1024;
const RECORD_WINDOW: usize = 768;
const LOADER_GAP: usize = 64;
const LOADER_WORDS: &[(&str, Option<Loader>)] = &[
    ("neoforge", Some(Loader::NeoForge)),
    ("forge", Some(Loader::Forge)),
    ("fabric", Some(Loader::Fabric)),
    ("quilt", Some(Loader::Quilt)),
    ("vanilla", None),
];

pub struct ModrinthSource;

struct AppTables {
    by_folder: HashMap<String, (String, GameProfile)>,
}

impl AppTables {
    const QUERIES: &[&str] = &[
        "SELECT i.path, i.name, s.game_version, s.loader, s.loader_version FROM instances i LEFT JOIN instance_content_sets s ON s.id = i.applied_content_set_id",
        "SELECT path, name, game_version, mod_loader, mod_loader_version FROM profiles",
    ];

    fn open(app_root: &Path) -> Option<Self> {
        let path = app_root.join("app.db");
        if !path.is_file() {
            return None;
        }
        let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY | rusqlite::OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = rusqlite::Connection::open_with_flags(&path, flags).ok()?;
        let _ = conn.busy_timeout(std::time::Duration::from_secs(2));
        Self::QUERIES.iter().find_map(|q| Self::read(&conn, q))
    }

    fn read(conn: &rusqlite::Connection, query: &str) -> Option<Self> {
        let mut stmt = conn.prepare(query).ok()?;
        let text = |row: &rusqlite::Row, i: usize| row.get::<_, Option<String>>(i).ok().flatten().filter(|s| !s.trim().is_empty());
        let rows = stmt
            .query_map([], |row| {
                let folder = text(row, 0);
                let name = text(row, 1);
                let loader = text(row, 3).and_then(|l| Loader::parse(&l));
                let profile = GameProfile::new(text(row, 2), loader, loader.and(text(row, 4)));
                Ok(folder.map(|f| (f.clone(), (name.unwrap_or(f), profile))))
            })
            .ok()?;
        let by_folder: HashMap<_, _> = rows.flatten().flatten().collect();
        (!by_folder.is_empty()).then_some(Self { by_folder })
    }

    fn profile_for(&self, folder: &str) -> Option<(String, GameProfile)> {
        self.by_folder.get(folder).cloned()
    }
}

struct AppDatabase {
    bytes: Vec<u8>,
}

impl AppDatabase {
    fn open(app_root: &Path) -> Option<Self> {
        let mut bytes = Vec::new();
        for name in ["app.db-wal", "app.db"] {
            let path = app_root.join(name);
            let fits = std::fs::metadata(&path).map(|m| m.len() <= DB_LIMIT).unwrap_or(false);
            if fits {
                if let Ok(raw) = std::fs::read(&path) {
                    bytes.extend(raw);
                }
            }
        }
        (!bytes.is_empty()).then_some(Self { bytes })
    }

    fn profile_for(&self, folder: &str) -> Option<GameProfile> {
        let needle = folder.as_bytes();
        if needle.is_empty() {
            return None;
        }
        let mut from = 0;
        while let Some(pos) = find(&self.bytes[from..], needle).map(|p| p + from) {
            from = pos + needle.len();
            let end = (from + RECORD_WINDOW).min(self.bytes.len());
            if let Some(profile) = Self::read_record(&String::from_utf8_lossy(&self.bytes[from..end])) {
                return Some(profile);
            }
        }
        None
    }

    fn read_record(text: &str) -> Option<GameProfile> {
        let game = version_token(text)?;
        let after = &text[text.find(&game)? + game.len()..];
        let (at, loader) = LOADER_WORDS
            .iter()
            .filter_map(|(word, loader)| after.find(word).map(|p| (p, *loader)))
            .min_by_key(|(p, _)| *p)?;
        (at <= LOADER_GAP).then(|| GameProfile::new(Some(game), loader, None))
    }
}

fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

impl ModrinthSource {
    fn legacy_profile(dir: &Path) -> Option<(String, GameProfile)> {
        let json = read_json(&dir.join("profile.json"))?;
        let meta = &json["metadata"];
        let loader = meta["loader"].as_str().and_then(Loader::parse);
        let loader_version = meta["loader_version"]["id"].as_str().map(str::to_string);
        let profile = GameProfile::new(meta["game_version"].as_str().map(str::to_string), loader, loader_version);
        Some((meta["name"].as_str().unwrap_or_default().to_string(), profile))
    }

    fn build(&self, dir: &Path, tables: Option<&AppTables>, db: Option<&AppDatabase>) -> Option<FoundInstance> {
        let folder = dir.file_name()?.to_string_lossy().into_owned();
        let (name, profile) = Self::legacy_profile(dir)
            .or_else(|| tables.and_then(|t| t.profile_for(&folder)))
            .or_else(|| db.and_then(|db| db.profile_for(&folder)).map(|p| (folder.clone(), p)))
            .or_else(|| GameDirProbe::looks_like_game_dir(dir).then(|| (folder.clone(), GameProfile::default())))?;
        Some(FoundInstance::new(self.kind(), &dir_key(dir), &name, dir, profile))
    }

    fn profiles_dir(root: &Path) -> Option<PathBuf> {
        let p = root.join("profiles");
        p.is_dir().then_some(p)
    }
}

impl LauncherSource for ModrinthSource {
    fn kind(&self) -> LauncherKind {
        LauncherKind::Modrinth
    }

    fn default_roots(&self) -> Vec<PathBuf> {
        let Some(data) = data_dir() else { return Vec::new() };
        vec![data.join("ModrinthApp"), data.join("com.modrinth.theseus")]
    }

    fn read_instance(&self, dir: &Path) -> Option<FoundInstance> {
        let parent = dir.parent()?;
        if parent.file_name()?.to_string_lossy() != "profiles" {
            return None;
        }
        let root = parent.parent()?;
        let tables = AppTables::open(root);
        let db = if tables.is_some() { None } else { AppDatabase::open(root) };
        self.build(dir, tables.as_ref(), db.as_ref())
    }

    fn scan(&self, root: &Path) -> Vec<FoundInstance> {
        if let Some(single) = self.read_instance(root) {
            return vec![single];
        }
        let (app_root, profiles) = match Self::profiles_dir(root) {
            Some(p) => (root.to_path_buf(), p),
            None if root.file_name().is_some_and(|n| n == "profiles") => match root.parent() {
                Some(parent) => (parent.to_path_buf(), root.to_path_buf()),
                None => return Vec::new(),
            },
            None => return Vec::new(),
        };
        let tables = AppTables::open(&app_root);
        let db = if tables.is_some() { None } else { AppDatabase::open(&app_root) };
        let Ok(entries) = std::fs::read_dir(&profiles) else { return Vec::new() };
        let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).collect();
        dirs.sort();
        dirs.iter().filter_map(|d| self.build(d, tables.as_ref(), db.as_ref())).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_profile_in_database_bytes() {
        let mut bytes = b"\x00\x01junk My Pack\x00\x1binstalled\x17My Pack\x00\x00".to_vec();
        bytes.extend(b"\x0f1.20.1\x00\x0dfabric\x090.15.7");
        let db = AppDatabase { bytes };
        let p = db.profile_for("My Pack").unwrap();
        assert_eq!(p.launch_id().as_deref(), Some("1.20.1-fabric"));
    }

    #[test]
    fn reads_version_from_new_app_tables() {
        let root = std::env::temp_dir().join(format!("bm-modrinth-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("profiles").join("Fabric 26.4.1").join("mods")).unwrap();
        let conn = rusqlite::Connection::open(root.join("app.db")).unwrap();
        conn.execute_batch(
            "CREATE TABLE instances (id TEXT, path TEXT, name TEXT, applied_content_set_id TEXT);
             CREATE TABLE instance_content_sets (id TEXT, instance_id TEXT, game_version TEXT, loader TEXT, loader_version TEXT);
             INSERT INTO instances VALUES ('local:1', 'Fabric 26.4.1', 'Моя сборка', 'set:1');
             INSERT INTO instance_content_sets VALUES ('set:1', 'local:1', '26.4.1', 'fabric', '0.20.1');",
        )
        .unwrap();
        drop(conn);
        let found = ModrinthSource.scan(&root);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].name, "Моя сборка");
        assert_eq!(found[0].game_version.as_deref(), Some("26.4.1"));
        assert_eq!(found[0].loader_version.as_deref(), Some("0.20.1"));
        assert_eq!(found[0].launch_id.as_deref(), Some("26.4.1-fabric"));
    }
}
