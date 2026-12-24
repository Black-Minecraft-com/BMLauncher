use std::collections::HashMap;
use std::fs;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::launcher::content::hex;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ContentKind {
    Mod,
    Resourcepack,
    Shader,
    Datapack,
}

#[derive(Debug, Clone)]
pub struct ContentFile {
    pub rel: String,
    pub kind: ContentKind,
    pub world: Option<String>,
    pub enabled: bool,
    pub sha1: String,
}

impl ContentFile {
    pub fn file_name(&self) -> &str {
        self.rel.rsplit('/').next().unwrap_or(&self.rel)
    }

    pub fn folder(&self) -> &str {
        self.rel.rsplit_once('/').map(|(dir, _)| dir).unwrap_or("")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct HashEntry {
    size: u64,
    modified: u64,
    sha1: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
struct HashCache {
    #[serde(default)]
    files: HashMap<String, HashEntry>,
}

pub struct ContentScanner {
    game_dir: PathBuf,
    cache: HashCache,
    seen: HashMap<String, HashEntry>,
}

const FOLDERS: &[(&str, ContentKind, &[&str])] = &[
    ("mods", ContentKind::Mod, &["jar"]),
    ("resourcepacks", ContentKind::Resourcepack, &["zip"]),
    ("shaderpacks", ContentKind::Shader, &["zip"]),
];

impl ContentScanner {
    pub fn new(game_dir: &Path) -> Self {
        let cache = fs::read_to_string(Self::cache_path(game_dir))
            .ok()
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default();
        Self {
            game_dir: game_dir.to_path_buf(),
            cache,
            seen: HashMap::new(),
        }
    }

    fn cache_path(game_dir: &Path) -> PathBuf {
        game_dir.join(".blau").join("hashes.json")
    }

    pub fn scan_all(mut self) -> Vec<ContentFile> {
        let mut out = Vec::new();
        for (folder, kind, exts) in FOLDERS {
            self.scan_folder(folder, *kind, exts, None, &mut out);
        }
        let saves = self.game_dir.join("saves");
        let mut worlds: Vec<String> = fs::read_dir(&saves)
            .into_iter()
            .flatten()
            .flatten()
            .filter(|e| e.path().join("datapacks").is_dir())
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .collect();
        worlds.sort();
        for world in worlds {
            let folder = format!("saves/{world}/datapacks");
            self.scan_folder(&folder, ContentKind::Datapack, &["zip", "jar"], Some(&world), &mut out);
        }
        self.persist();
        out
    }

    pub fn scan_some(mut self, rels: &[String]) -> Vec<ContentFile> {
        let out: Vec<ContentFile> = rels.iter().filter_map(|rel| self.scan_one(rel)).collect();
        for (k, v) in std::mem::take(&mut self.seen) {
            self.cache.files.insert(k, v);
        }
        let _ = self.save_cache();
        out
    }

    fn scan_one(&mut self, rel: &str) -> Option<ContentFile> {
        let (folder, name) = rel.rsplit_once('/')?;
        let (kind, world, exts): (ContentKind, Option<String>, &[&str]) = match FOLDERS.iter().find(|(f, _, _)| *f == folder) {
            Some((_, kind, exts)) => (*kind, None, exts),
            None => {
                let world = folder.strip_prefix("saves/")?.strip_suffix("/datapacks")?;
                if world.is_empty() || world.contains(['/', '\\', ':']) || world == "." || world == ".." {
                    return None;
                }
                (ContentKind::Datapack, Some(world.to_string()), &["zip", "jar"])
            }
        };
        if name.is_empty() || name.contains('\\') || name == ".." {
            return None;
        }
        let path = self.game_dir.join(folder).join(name);
        self.describe(&path, folder, name, kind, exts, world.as_deref())
    }

    fn scan_folder(&mut self, folder: &str, kind: ContentKind, exts: &[&str], world: Option<&str>, out: &mut Vec<ContentFile>) {
        let dir = self.game_dir.join(folder);
        let Ok(read) = fs::read_dir(&dir) else {
            return;
        };
        let mut names: Vec<String> = read
            .flatten()
            .filter_map(|e| e.file_name().to_str().map(str::to_string))
            .collect();
        names.sort();
        for name in names {
            if let Some(file) = self.describe(&dir.join(&name), folder, &name, kind, exts, world) {
                out.push(file);
            }
        }
    }

    fn describe(&mut self, path: &Path, folder: &str, name: &str, kind: ContentKind, exts: &[&str], world: Option<&str>) -> Option<ContentFile> {
        let lower = name.to_ascii_lowercase();
        let (base, enabled) = match lower.strip_suffix(".disabled") {
            Some(base) => (base.to_string(), false),
            None => (lower.clone(), true),
        };
        if !exts.iter().any(|ext| base.ends_with(&format!(".{ext}"))) {
            return None;
        }
        let meta = fs::metadata(path).ok().filter(|m| m.is_file())?;
        let rel = format!("{folder}/{name}");
        let sha1 = self.hash(&rel, path, &meta)?;
        Some(ContentFile {
            rel,
            kind,
            world: world.map(str::to_string),
            enabled,
            sha1,
        })
    }

    fn hash(&mut self, rel: &str, path: &Path, meta: &fs::Metadata) -> Option<String> {
        let modified = meta
            .modified()
            .ok()
            .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
        if let Some(hit) = self.cache.files.get(rel).filter(|e| e.size == meta.len() && e.modified == modified) {
            let hit = hit.clone();
            self.seen.insert(rel.to_string(), hit.clone());
            return Some(hit.sha1);
        }
        let sha1 = sha1_file(path)?;
        self.seen.insert(
            rel.to_string(),
            HashEntry {
                size: meta.len(),
                modified,
                sha1: sha1.clone(),
            },
        );
        Some(sha1)
    }

    fn persist(&mut self) {
        self.cache.files = std::mem::take(&mut self.seen);
        let _ = self.save_cache();
    }

    fn save_cache(&self) -> Result<(), String> {
        let path = Self::cache_path(&self.game_dir);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let body = serde_json::to_vec(&self.cache).map_err(|e| e.to_string())?;
        fs::write(path, body).map_err(|e| e.to_string())
    }
}

fn sha1_file(path: &Path) -> Option<String> {
    let mut reader = BufReader::new(fs::File::open(path).ok()?);
    let mut hasher = Sha1::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = reader.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Some(hex(&hasher.finalize()))
}
