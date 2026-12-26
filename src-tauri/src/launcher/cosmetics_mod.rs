use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use base64::{engine::general_purpose::STANDARD, Engine};
use minisign_verify::{PublicKey, Signature};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tauri::AppHandle;

use crate::launcher::cosmetics::write_atomic;
use crate::launcher::loader_version::LoaderKind;
use crate::launcher::net::{self, Service};
use crate::launcher::{console_bus, content, jobs, launcher_log, paths};

const LIST_URL: &str = "https://playbm.app/api/mod";
const FILES_URL: &str = "https://playbm.app/files/mod";
const LAUNCHER_CONF: &str = include_str!("../../tauri.conf.json");
const LIST_FILE: &str = "list.json";
const OLD_LIST_FILE: &str = "list.old.json";
const LIST_LIMIT: u64 = 1 << 20;
const FILE_LIMIT: u64 = 64 << 20;
const FRESH_FOR: Duration = Duration::from_secs(600);
const FIRST_WAIT: Duration = Duration::from_secs(8);
const REST_AFTER_FAILURE: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModFile {
    file: String,
    loader: String,
    games: BTreeMap<String, String>,
    size: u64,
    sha256: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModList {
    version: String,
    files: Vec<ModFile>,
    signature: String,
}

#[derive(Default)]
struct Shelf {
    loaded: bool,
    list: Option<ModList>,
    old: Option<ModList>,
    asked: Option<(Instant, bool)>,
}

static SHELF: Mutex<Option<Shelf>> = Mutex::new(None);

fn public_key() -> Result<&'static PublicKey, String> {
    static KEY: OnceLock<Option<PublicKey>> = OnceLock::new();
    KEY.get_or_init(|| {
        let conf: Value = serde_json::from_str(LAUNCHER_CONF).ok()?;
        PublicKey::decode(&unwrap_base64(conf.pointer("/plugins/updater/pubkey")?.as_str()?)?).ok()
    })
    .as_ref()
    .ok_or_else(|| "в лаунчере нет ключа для проверки подписи".into())
}

fn unwrap_base64(text: &str) -> Option<String> {
    String::from_utf8(STANDARD.decode(text.trim()).ok()?).ok()
}

const LOADERS: [LoaderKind; 4] = [LoaderKind::Fabric, LoaderKind::NeoForge, LoaderKind::Forge, LoaderKind::Quilt];

pub fn split_version(version_id: &str) -> Option<(&str, LoaderKind)> {
    LOADERS.into_iter().find_map(|kind| {
        let (game, rest) = version_id.split_once(&format!("-{}", kind.id()))?;
        (rest.is_empty() || rest.starts_with('-')).then_some((game, kind))
    })
}

pub fn loader_of(version_id: &str) -> Option<LoaderKind> {
    split_version(version_id).map(|(_, kind)| kind)
}

impl ModFile {
    fn sound(&self) -> bool {
        content::safe_file_name(&self.file).is_ok()
            && self.file.ends_with(".jar")
            && self.file.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
            && (1..=FILE_LIMIT).contains(&self.size)
            && self.sha256.len() == 64
    }

    fn check(&self, bytes: &[u8]) -> Result<(), String> {
        if bytes.len() as u64 != self.size {
            return Err(format!("размер файла мода не совпал: {} вместо {}", bytes.len(), self.size));
        }
        if content::hex(&Sha256::digest(bytes)) != self.sha256 {
            return Err("хеш файла мода не совпал".into());
        }
        Ok(())
    }

    fn read(&self, dir: &Path) -> Option<Vec<u8>> {
        std::fs::read(dir.join(&self.file)).ok().filter(|bytes| self.check(bytes).is_ok())
    }
}

impl ModList {
    fn canonical(&self) -> String {
        let mut text = format!("bm-mod 1\n{}\n", self.version);
        for f in &self.files {
            let games = f.games.iter().map(|(game, loader)| format!("{game}={loader}")).collect::<Vec<_>>().join(",");
            text.push_str(&format!("{}|{}|{}|{}|{}\n", f.file, f.loader, f.size, f.sha256, games));
        }
        text
    }

    fn parse(raw: &[u8]) -> Result<Self, String> {
        let list: Self = serde_json::from_slice(raw).map_err(|e| format!("список мода не читается: {e}"))?;
        let signature = unwrap_base64(&list.signature).and_then(|text| Signature::decode(&text).ok()).ok_or("у списка мода нет подписи")?;
        public_key()?.verify(list.canonical().as_bytes(), &signature, false).map_err(|_| "подпись списка мода не сошлась")?;
        if !list.files.iter().all(ModFile::sound) {
            return Err("в списке мода странный файл".into());
        }
        Ok(list)
    }

    fn load(file: &Path) -> Option<Self> {
        Self::parse(&std::fs::read(file).ok()?).ok()
    }

    fn pick(&self, version_id: &str) -> Option<(&ModFile, &str)> {
        let (game, loader) = split_version(version_id)?;
        self.files.iter().filter(|f| f.loader == loader.id()).find_map(|f| Some((f, f.games.get(game)?.as_str())))
    }
}

impl Shelf {
    fn lists(&self) -> impl Iterator<Item = &ModList> {
        self.list.iter().chain(&self.old)
    }

    fn stored(&self, dir: &Path, version_id: &str) -> Option<(Vec<u8>, String)> {
        self.lists().find_map(|list| {
            let (file, min_loader) = list.pick(version_id)?;
            Some((file.read(dir)?, min_loader.to_string()))
        })
    }

    fn genuine(&self, version_id: &str, bytes: &[u8]) -> bool {
        self.lists().filter_map(|list| list.pick(version_id)).any(|(file, _)| file.check(bytes).is_ok())
    }

    fn accept(&mut self, dir: &Path, list: ModList) -> Result<(), String> {
        if self.list.as_ref() == Some(&list) {
            return Ok(());
        }
        if let Some(before) = self.list.take() {
            write_list(&dir.join(OLD_LIST_FILE), &before)?;
            self.old = Some(before);
        }
        write_list(&dir.join(LIST_FILE), &list)?;
        self.list = Some(list);
        Ok(())
    }

    fn sweep(&self, dir: &Path) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.ends_with(".jar") && !self.lists().flat_map(|list| &list.files).any(|f| f.file == name) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
    }
}

fn write_list(file: &Path, list: &ModList) -> Result<(), String> {
    write_atomic(file, serde_json::to_string_pretty(list).map_err(|e| e.to_string())?.as_bytes())
}

fn folder() -> Result<PathBuf, String> {
    let dir = paths::launcher_cache_dir()?.join("cosmetics-mod");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    Ok(dir)
}

fn lock() -> MutexGuard<'static, Option<Shelf>> {
    SHELF.lock().unwrap_or_else(|e| e.into_inner())
}

fn shelf<T>(work: impl FnOnce(&mut Shelf, &Path) -> T) -> Result<T, String> {
    let dir = folder()?;
    let mut guard = lock();
    let shelf = guard.get_or_insert_with(Shelf::default);
    if !shelf.loaded {
        shelf.loaded = true;
        shelf.list = ModList::load(&dir.join(LIST_FILE));
        shelf.old = ModList::load(&dir.join(OLD_LIST_FILE));
    }
    Ok(work(shelf, &dir))
}

fn http() -> Result<reqwest::Client, String> {
    net::client_builder_as(Service::Minecraft, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?
        .connect_timeout(Duration::from_secs(8))
        .read_timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())
}

async fn fetch(url: &str, limit: u64) -> Result<Vec<u8>, String> {
    let mut reply = jobs::or_cancel(http()?.get(url).send()).await?.map_err(|e| content::describe_error(&e))?;
    if !reply.status().is_success() {
        return Err(format!("playbm.app ответил {}", reply.status().as_u16()));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = jobs::or_cancel(reply.chunk()).await?.map_err(|e| content::describe_error(&e))? {
        console_bus::count_bytes(chunk.len() as u64);
        bytes.extend_from_slice(&chunk);
        if bytes.len() as u64 > limit {
            return Err(format!("файл больше обещанного: ждал {limit} байт"));
        }
    }
    Ok(bytes)
}

async fn download(file: &ModFile) -> Result<Vec<u8>, String> {
    let url = format!("{FILES_URL}/{}", file.file);
    let mut problem = String::new();
    for _ in 0..2 {
        match fetch(&url, file.size).await.and_then(|bytes| file.check(&bytes).map(|()| bytes)) {
            Ok(bytes) => return Ok(bytes),
            Err(e) => problem = e,
        }
    }
    Err(problem)
}

pub async fn refresh(retry: bool) -> Result<(), String> {
    let (known, asked) = shelf(|s, _| (s.list.is_some(), s.asked))?;
    match asked {
        Some((at, true)) if at.elapsed() < FRESH_FOR => return Ok(()),
        Some((at, false)) if !retry && at.elapsed() < REST_AFTER_FAILURE => return if known { Ok(()) } else { Err("списка мода ещё нет".into()) },
        _ => {}
    }
    let mut got = fetch(LIST_URL, LIST_LIMIT).await.and_then(|raw| ModList::parse(&raw));
    if got.is_err() && !known {
        got = fetch(LIST_URL, LIST_LIMIT).await.and_then(|raw| ModList::parse(&raw));
    }
    let outcome = match got {
        Ok(list) => shelf(|s, dir| s.accept(dir, list))?,
        Err(e) => Err(e),
    };
    shelf(|s, _| s.asked = Some((Instant::now(), outcome.is_ok())))?;
    match outcome {
        Err(e) if known => {
            launcher_log::append_line(&format!("Косметика: список мода не обновился, беру сохранённый — {e}"));
            Ok(())
        }
        other => other,
    }
}

pub async fn bring(app: &AppHandle, version_id: &str) -> Result<(), String> {
    let Some(file) = shelf(|s, _| s.list.as_ref().and_then(|list| list.pick(version_id)).map(|(file, _)| file.clone()))? else {
        return Ok(());
    };
    let dir = folder()?;
    if file.read(&dir).is_some() {
        return Ok(());
    }
    console_bus::download_begin(app, "costume", console_bus::tr("progress.costume", json!({})), file.size);
    let got = download(&file).await;
    console_bus::download_end();
    match got.and_then(|bytes| write_atomic(&dir.join(&file.file), &bytes)) {
        Ok(()) => {
            launcher_log::append_line(&format!("Косметика: скачал {}, размер и хеш сошлись", file.file));
            shelf(|s, dir| s.sweep(dir))
        }
        Err(e) if stored(version_id).is_some() => {
            launcher_log::append_line(&format!("Косметика: {} не скачался, беру прошлую версию — {e}", file.file));
            Ok(())
        }
        Err(e) => Err(e),
    }
}

pub async fn stock(version_id: &str) {
    if loader_of(version_id).is_none() || stored(version_id).is_some() {
        return;
    }
    let got = async {
        refresh(false).await?;
        let Some(file) = shelf(|s, _| s.list.as_ref().and_then(|list| list.pick(version_id)).map(|(file, _)| file.clone()))? else {
            return Ok(false);
        };
        let bytes = download(&file).await?;
        write_atomic(&folder()?.join(&file.file), &bytes).map(|()| true)
    }
    .await;
    match got {
        Ok(true) => launcher_log::append_line(&format!("Косметика: мод для {version_id} скачан заранее, скин будет и без интернета")),
        Ok(false) => {}
        Err::<bool, String>(e) => launcher_log::append_line(&format!("Косметика: мод для {version_id} заранее не скачался — {e}")),
    }
}

pub fn stock_installed() {
    tauri::async_runtime::spawn(async {
        tokio::time::sleep(Duration::from_secs(20)).await;
        let Ok(home) = crate::launcher::home::load_home() else { return };
        let Ok(root) = crate::launcher::paths::resolve_minecraft_data_root(home.minecraft_directory.as_deref()) else { return };
        let Ok(entries) = std::fs::read_dir(root.join("versions")) else { return };
        let versions: Vec<String> = entries.flatten().filter_map(|entry| entry.file_name().into_string().ok()).collect();
        for version in versions {
            stock(&version).await;
        }
    });
}

pub fn stored(version_id: &str) -> Option<(Vec<u8>, String)> {
    let listed = shelf(|s, dir| s.stored(dir, version_id)).ok().flatten();
    #[cfg(debug_assertions)]
    if let Some(trial) = trial(version_id) {
        return Some((trial, min_loader(version_id)?));
    }
    listed
}

#[cfg(debug_assertions)]
fn trial(version_id: &str) -> Option<Vec<u8>> {
    let (game, kind) = split_version(version_id)?;
    let name = format!("{}-{game}.jar", format!("{kind:?}").to_lowercase());
    std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("target").join("dev-mod").join(name)).ok()
}

pub fn genuine(version_id: &str, bytes: &[u8]) -> bool {
    shelf(|s, _| s.genuine(version_id, bytes)).unwrap_or(false)
}

pub fn min_loader(version_id: &str) -> Option<String> {
    shelf(|s, _| s.list.as_ref().and_then(|list| list.pick(version_id)).map(|(_, min)| min.to_string())).ok().flatten()
}

pub async fn loaders() -> Vec<String> {
    let _ = refresh(false).await;
    shelf(|s, _| {
        let mut out: Vec<String> = Vec::new();
        for file in s.list.iter().flat_map(|list| &list.files) {
            if !out.contains(&file.loader) {
                out.push(file.loader.clone());
            }
        }
        out
    })
    .unwrap_or_default()
}

pub async fn first_version(game: &str) -> String {
    let _ = tokio::time::timeout(FIRST_WAIT, refresh(true)).await;
    let dressed = format!("{game}-{}", LoaderKind::Fabric.id());
    if supports(&dressed) {
        dressed
    } else {
        game.to_string()
    }
}

pub fn supports(version_id: &str) -> bool {
    min_loader(version_id).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIGNED: &str = include_str!("../../tests/cosmetics-mod-list.json");

    fn list() -> ModList {
        ModList::parse(SIGNED.as_bytes()).unwrap()
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-mod-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn made(version: &str, body: &[u8]) -> ModList {
        let file = ModFile {
            file: format!("bm-cosmetics-{version}-fabric-1.21.1.jar"),
            loader: "fabric".into(),
            games: BTreeMap::from([("1.21".into(), "0.16.0".into()), ("1.21.1".into(), "0.16.0".into())]),
            size: body.len() as u64,
            sha256: content::hex(&Sha256::digest(body)),
        };
        ModList { version: version.into(), files: vec![file], signature: String::new() }
    }

    #[test]
    fn one_small_file_for_every_minecraft() {
        let list = list();
        for (id, min) in [("1.16.5-fabric", "0.16.0"), ("1.20.1-fabric", "0.16.0"), ("1.21-fabric", "0.16.0"), ("1.21.1-fabric-0.16.14", "0.16.0"), ("26.4-fabric", "0.20.0")] {
            assert_eq!(list.pick(id).unwrap().1, min, "{id}");
        }
        for id in ["1.21.1", "1.21.1-neoforge", "1.21.1-fabricish", "1.16.4-fabric", "1.12.2-fabric", "my-1.21.1-fabric"] {
            assert!(list.pick(id).is_none(), "{id}");
        }
    }

    #[test]
    fn every_loader_gets_its_own_file() {
        assert_eq!(split_version("1.20.1-forge"), Some(("1.20.1", LoaderKind::Forge)));
        assert_eq!(split_version("1.20.1-forge-47.4.0"), Some(("1.20.1", LoaderKind::Forge)));
        assert_eq!(split_version("1.21.1-neoforge"), Some(("1.21.1", LoaderKind::NeoForge)));
        assert_eq!(split_version("1.21.1-fabric"), Some(("1.21.1", LoaderKind::Fabric)));
        assert_eq!(split_version("1.20.1-quilt"), Some(("1.20.1", LoaderKind::Quilt)));
        for id in ["1.20.1", "1.20.1-quilted", "1.20.1-forgery"] {
            assert_eq!(split_version(id), None, "{id}");
        }
        let mut list = made("1", b"fabric");
        let forge = ModFile { file: "bm-cosmetics-1-forge-1.20.1.jar".into(), loader: "forge".into(), games: BTreeMap::from([("1.20.1".into(), "47.1.0".into())]), ..list.files[0].clone() };
        list.files.push(forge);
        assert_eq!(list.pick("1.20.1-forge").unwrap().0.loader, "forge");
        assert_eq!(list.pick("1.21.1-fabric").unwrap().0.loader, "fabric");
        assert!(list.pick("1.21.1-forge").is_none());
        assert!(list.pick("1.20.1-fabric").is_none());
    }

    #[test]
    fn touched_list_is_refused() {
        let touch = |change: fn(&mut ModList)| {
            let mut list = list();
            change(&mut list);
            ModList::parse(&serde_json::to_vec(&list).unwrap())
        };
        assert!(touch(|_| {}).is_ok());
        assert!(touch(|l| l.version = "9.9.9".into()).is_err());
        assert!(touch(|l| l.files[0].size += 1).is_err());
        assert!(touch(|l| l.files[0].sha256 = "0".repeat(64)).is_err());
        assert!(touch(|l| l.files[0].file = "evil.jar".into()).is_err());
        assert!(touch(|l| l.files[0].loader = "forge".into()).is_err());
        assert!(touch(|l| drop(l.files[0].games.insert("1.12.2".into(), "0.1".into()))).is_err());
        assert!(touch(|l| l.signature.clear()).is_err());
    }

    #[test]
    fn size_and_hash_must_match() {
        let list = made("1", b"good mod");
        let file = &list.files[0];
        assert!(file.check(b"good mod").is_ok());
        assert!(file.check(b"good mo").unwrap_err().contains("размер"));
        assert!(file.check(b"evil mod").unwrap_err().contains("хеш"));
        assert!(!ModFile { file: "../evil.jar".into(), ..file.clone() }.sound());
        assert!(!ModFile { size: FILE_LIMIT + 1, ..file.clone() }.sound());
    }

    #[test]
    fn previous_version_serves_until_the_new_one_arrives() {
        let dir = folder("shelf");
        let (first, second, third) = (made("1", b"one"), made("2", b"two"), made("3", b"three"));
        let path = |list: &ModList| dir.join(&list.files[0].file);
        let mut shelf = Shelf::default();
        shelf.accept(&dir, first.clone()).unwrap();
        assert!(shelf.stored(&dir, "1.21-fabric").is_none());
        assert!(shelf.genuine("1.21-fabric", b"one"));
        assert!(!shelf.genuine("1.21-fabric", b"0ne"));
        assert!(!shelf.genuine("1.20.1-fabric", b"one"));
        std::fs::write(path(&first), b"one").unwrap();
        shelf.accept(&dir, second.clone()).unwrap();
        assert_eq!(shelf.stored(&dir, "1.21-fabric").unwrap().0, b"one");
        std::fs::write(path(&second), b"tw0").unwrap();
        assert_eq!(shelf.stored(&dir, "1.21-fabric").unwrap().0, b"one");
        std::fs::write(path(&second), b"two").unwrap();
        assert_eq!(shelf.stored(&dir, "1.21-fabric").unwrap().0, b"two");
        shelf.accept(&dir, third).unwrap();
        shelf.sweep(&dir);
        assert!(!path(&first).exists());
        assert!(path(&second).exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[tokio::test]
    #[ignore]
    async fn live_site_gives_every_file() {
        let list = ModList::parse(&fetch(LIST_URL, LIST_LIMIT).await.unwrap()).unwrap();
        assert!(!list.files.is_empty());
        for file in &list.files {
            download(file).await.unwrap_or_else(|e| panic!("{}: {e}", file.file));
        }
    }
}
