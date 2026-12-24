use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use rand::RngCore;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::launcher::{launcher_log, paths};

const BOOK_FILE: &str = "world-backups.json";
const MARKS_FILE: &str = "world-backups-state.json";

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Folder,
    Sftp,
    Ftp,
    Ftps,
    Webdav,
    Google,
    Dropbox,
    Yandex,
}

impl Kind {
    pub fn is_cloud(self) -> bool {
        matches!(self, Kind::Google | Kind::Dropbox | Kind::Yandex)
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Storage {
    pub id: String,
    pub name: String,
    pub kind: Kind,
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub implicit_tls: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pin: Option<String>,
}

impl Storage {
    pub fn unencrypted(&self) -> bool {
        self.kind == Kind::Ftp || (self.kind == Kind::Webdav && self.host.trim().to_ascii_lowercase().starts_with("http://"))
    }

    pub fn port_or_default(&self) -> u16 {
        match (self.port, self.kind) {
            (0, Kind::Sftp) => 22,
            (0, Kind::Ftps) if self.implicit_tls => 990,
            (0, _) => 21,
            (p, _) => p,
        }
    }
}

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Compression {
    Fast,
    Normal,
    Max,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Rules {
    pub by_interval: bool,
    pub every_hours: u32,
    pub after_game: bool,
    pub min_gap_minutes: u32,
    pub keep_last: u32,
    pub keep_days: u32,
    pub skip_unchanged: bool,
    pub skip_caches: bool,
    pub compression: Compression,
    pub speed_limit_kb: u32,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            by_interval: false,
            every_hours: 24,
            after_game: true,
            min_gap_minutes: 30,
            keep_last: 10,
            keep_days: 0,
            skip_unchanged: true,
            skip_caches: true,
            compression: Compression::Normal,
            speed_limit_kb: 0,
        }
    }
}

impl Rules {
    pub fn cleaned(mut self) -> Self {
        self.every_hours = self.every_hours.clamp(1, 24 * 90);
        self.min_gap_minutes = self.min_gap_minutes.min(60 * 24 * 7);
        self.keep_last = self.keep_last.min(1000);
        self.keep_days = self.keep_days.min(3650);
        self.speed_limit_kb = self.speed_limit_kb.min(1024 * 1024);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RowPlan {
    pub enabled: bool,
    pub all_worlds: bool,
    pub worlds: Vec<String>,
    pub all_storages: bool,
    pub storages: Vec<String>,
    pub rules: Option<Rules>,
}

impl Default for RowPlan {
    fn default() -> Self {
        Self { enabled: false, all_worlds: true, worlds: Vec::new(), all_storages: true, storages: Vec::new(), rules: None }
    }
}

impl RowPlan {
    pub fn wants_world(&self, world: &str) -> bool {
        self.all_worlds || self.worlds.iter().any(|w| w == world)
    }

    pub fn wants_storage(&self, id: &str) -> bool {
        self.all_storages || self.storages.iter().any(|s| s == id)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Book {
    pub device: String,
    pub storages: Vec<Storage>,
    pub rules: Rules,
    pub rows: BTreeMap<String, RowPlan>,
}

impl Book {
    pub fn plan(&self, row_id: &str) -> RowPlan {
        self.rows.get(row_id).cloned().unwrap_or_default()
    }

    pub fn rules_for(&self, row_id: &str) -> Rules {
        self.rows.get(row_id).and_then(|p| p.rules.clone()).unwrap_or_else(|| self.rules.clone())
    }

    pub fn targets(&self, row_id: &str) -> Vec<Storage> {
        let plan = self.plan(row_id);
        self.storages.iter().filter(|s| s.enabled && plan.wants_storage(&s.id)).cloned().collect()
    }

    pub fn storage(&self, id: &str) -> Result<Storage, String> {
        self.storages.iter().find(|s| s.id == id).cloned().ok_or_else(|| "Такого хранилища больше нет".to_string())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Sent {
    pub fingerprint: String,
    pub name: String,
    pub at: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Marks {
    pub last_ok: Option<i64>,
    pub last_try: Option<i64>,
    pub last_error: Option<String>,
    pub pending: bool,
    pub sent: HashMap<String, Sent>,
}

pub fn sent_key(storage: &str, world: &str) -> String {
    format!("{storage}|{world}")
}

pub fn new_id() -> String {
    let mut b = [0u8; 4];
    rand::thread_rng().fill_bytes(&mut b);
    super::naming::hex(&b)
}

fn guard() -> MutexGuard<'static, ()> {
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn file(name: &str) -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(name))
}

pub fn read_json<T: DeserializeOwned + Default>(path: &Path) -> Result<T, String> {
    match std::fs::read(path) {
        Ok(raw) => serde_json::from_slice(&raw).map_err(|e| format!("файл настроек повреждён ({e})")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(T::default()),
        Err(e) => Err(e.to_string()),
    }
}

pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let tmp = path.with_extension("tmp.json");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, path).map_err(|e| e.to_string())
}

fn load_book() -> Result<Book, String> {
    let path = file(BOOK_FILE)?;
    let mut book: Book = match read_json(&path) {
        Ok(b) => b,
        Err(e) => {
            let stamp = chrono::Utc::now().format("%Y%m%d-%H%M%S");
            let _ = std::fs::rename(&path, path.with_extension(format!("broken-{stamp}.json")));
            launcher_log::append_line(&format!("Копии миров: {e}, начинаю с чистых настроек"));
            Book::default()
        }
    };
    if book.device.is_empty() {
        book.device = new_id();
        write_json(&path, &book)?;
    }
    Ok(book)
}

pub fn book() -> Result<Book, String> {
    let _g = guard();
    load_book()
}

pub fn change<T>(edit: impl FnOnce(&mut Book) -> Result<T, String>) -> Result<T, String> {
    let _g = guard();
    let mut book = load_book()?;
    let out = edit(&mut book)?;
    write_json(&file(BOOK_FILE)?, &book)?;
    Ok(out)
}

fn load_marks() -> Result<(PathBuf, BTreeMap<String, Marks>), String> {
    let path = file(MARKS_FILE)?;
    let all = read_json(&path).unwrap_or_default();
    Ok((path, all))
}

pub fn marks(row_id: &str) -> Marks {
    let _g = guard();
    load_marks().ok().and_then(|(_, mut all)| all.remove(row_id)).unwrap_or_default()
}

pub fn change_marks(row_id: &str, edit: impl FnOnce(&mut Marks)) -> Result<(), String> {
    let _g = guard();
    let (path, mut all) = load_marks()?;
    edit(all.entry(row_id.to_string()).or_default());
    write_json(&path, &all)
}

pub fn forget(row_id: &str) -> Result<(), String> {
    if book()?.rows.contains_key(row_id) {
        change(|b| {
            b.rows.remove(row_id);
            Ok(())
        })?;
    }
    let _g = guard();
    let (path, mut all) = load_marks()?;
    if all.remove(row_id).is_some() {
        write_json(&path, &all)?;
    }
    Ok(())
}
