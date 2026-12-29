use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use serde_json::{json, Value};

use crate::launcher::cosmetics::{self, AccountRef, Owner};
use crate::launcher::launcher_log;
use crate::launcher::skins;

const SKIN_FILE: &str = "pseudo-skin.png";
const KEY: &str = "pseudoSkin";
const LENT: &str = "lent";
const LICENSED: &str = "licensed";
const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_SIDE: u32 = 4096;
const SHARE_SIDE: u32 = 1024;
const LIBRARY_DIR: &str = "pseudo-skins";
const LIBRARY_INDEX: &str = "index.json";
const LIBRARY_MAX: usize = 200;
const GREETER: &[u8] = include_bytes!("../../../static/skins/wide/claw.png");
const OFFICIAL: [&[u8]; 4] = [
    GREETER,
    include_bytes!("../../../static/skins/slim/claw.png"),
    include_bytes!("../../../static/skins/wide/scratch.png"),
    include_bytes!("../../../static/skins/slim/scratch.png"),
];

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct LibrarySkinDto {
    pub id: String,
    pub data_url: String,
    pub variant: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
struct LibraryEntry {
    id: String,
    slim: bool,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PseudoSkinDto {
    pub data_url: Option<String>,
    pub variant: String,
    pub shared: bool,
    pub shareable: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct SharedSkin {
    pub hash: String,
    pub slim: bool,
    pub bytes: Vec<u8>,
}

fn variant_of(slim: bool) -> String {
    if slim { "slim" } else { "classic" }.to_string()
}

fn is_slim(variant: &str) -> bool {
    variant.eq_ignore_ascii_case("slim")
}

fn png_beside(config: &Path) -> PathBuf {
    config.with_file_name(SKIN_FILE)
}

fn slim_in(config: &Value) -> Option<bool> {
    let entry = config.get(KEY)?;
    (entry.get("file")?.as_str()? == SKIN_FILE).then(|| entry.get("slim").and_then(Value::as_bool).unwrap_or(false))
}

fn shared_in(config: &Value) -> bool {
    config.get(KEY).and_then(|entry| entry.get("share")).and_then(Value::as_bool).unwrap_or(true)
}

fn shareable(bytes: &[u8]) -> bool {
    bytes.len() <= 1024 * 1024 && skins::png_size(bytes).is_some_and(|(w, h)| w <= SHARE_SIDE && fits(w, h))
}

pub fn shared(owner: &Owner) -> Option<SharedSkin> {
    shared_at(&cosmetics::config_path(owner).ok()?)
}

fn shared_at(file: &Path) -> Option<SharedSkin> {
    let config = cosmetics::read_config(file);
    let slim = slim_in(&config)?;
    if !shared_in(&config) {
        return None;
    }
    let bytes = std::fs::read(png_beside(file)).ok().filter(|bytes| shareable(bytes))?;
    let hash = Sha256::digest(&bytes).iter().map(|b| format!("{b:02x}")).collect();
    Some(SharedSkin { hash, slim, bytes })
}

pub fn present(config_file: &Path) -> bool {
    let config = std::fs::read_to_string(config_file)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .unwrap_or(Value::Null);
    slim_in(&config).is_some() && png_beside(config_file).is_file()
}

pub fn fits(width: u32, height: u32) -> bool {
    (64..=MAX_SIDE).contains(&width) && width % 64 == 0 && (height == width || height * 2 == width)
}

fn decode(png_base64: &str) -> Result<Vec<u8>, String> {
    let raw = png_base64.split_once("base64,").map(|(_, rest)| rest).unwrap_or(png_base64);
    let bytes = STANDARD.decode(raw.trim()).map_err(|_| "Файл не похож на картинку PNG".to_string())?;
    if bytes.len() > MAX_BYTES {
        return Err("Файл скина слишком большой".into());
    }
    match skins::png_size(&bytes) {
        Some((w, h)) if fits(w, h) => Ok(bytes),
        Some((w, h)) => Err(format!("Скин должен быть 64×64, 64×32 или в целое число раз больше, а этот {w}×{h}")),
        None => Err("Файл не похож на картинку PNG".into()),
    }
}

fn takes(account: &AccountRef) -> Result<(), String> {
    if account.is_offline() || account.is_ely() {
        return Ok(());
    }
    Err("Псевдоскин есть только у офлайн-аккаунтов и Ely.by".into())
}

fn account_file(account: &AccountRef) -> Result<PathBuf, String> {
    takes(account)?;
    cosmetics::config_path(&Owner::of_account(account)?)
}

pub fn chosen(file: &Path) -> bool {
    present(file) && cosmetics::read_config(file).get(KEY).is_some_and(|entry| entry.get(LICENSED).is_none() && entry.get(LENT).is_none())
}

pub fn shared_chosen(owner: &Owner) -> Option<SharedSkin> {
    let file = cosmetics::config_path(owner).ok()?;
    chosen(&file).then(|| shared_at(&file)).flatten()
}

fn mine(account: &AccountRef, file: &Path) -> bool {
    account.is_offline() || chosen(file)
}

fn blank() -> PseudoSkinDto {
    PseudoSkinDto { data_url: None, variant: variant_of(false), shared: false, shareable: false }
}

fn own_variant(account: &AccountRef, file: &Path, slim: bool) -> Result<PseudoSkinDto, String> {
    if !mine(account, file) {
        return Err("Сначала выбери скин".into());
    }
    set_variant(file, slim)
}

fn own_share(account: &AccountRef, file: &Path, share: bool) -> Result<PseudoSkinDto, String> {
    if !mine(account, file) {
        return Err("Сначала выбери скин".into());
    }
    set_share(file, share)
}

fn own_clear(account: &AccountRef, file: &Path) -> Result<(), String> {
    if !mine(account, file) {
        return Ok(());
    }
    drop_skin(file)
}

fn read(file: &Path) -> PseudoSkinDto {
    let config = cosmetics::read_config(file);
    let slim = slim_in(&config);
    let bytes = slim.and_then(|_| std::fs::read(png_beside(file)).ok());
    PseudoSkinDto {
        variant: variant_of(slim.unwrap_or(false)),
        shared: bytes.is_some() && shared_in(&config),
        shareable: bytes.as_deref().is_some_and(shareable),
        data_url: bytes.map(|bytes| format!("data:image/png;base64,{}", STANDARD.encode(bytes))),
    }
}

fn content_hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn library_dir() -> Result<PathBuf, String> {
    Ok(crate::launcher::paths::launcher_settings_dir()?.join(LIBRARY_DIR))
}

fn library_ok(id: &str) -> bool {
    id.len() == 64 && id.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn library_index(dir: &Path) -> Vec<LibraryEntry> {
    std::fs::read(dir.join(LIBRARY_INDEX))
        .ok()
        .and_then(|raw| serde_json::from_slice::<Vec<LibraryEntry>>(&raw).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|e| library_ok(&e.id) && dir.join(format!("{}.png", e.id)).is_file())
        .collect()
}

fn library_save(dir: &Path, list: &[LibraryEntry]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(list).map_err(|e| e.to_string())?;
    cosmetics::write_atomic(&dir.join(LIBRARY_INDEX), text.as_bytes())
}

fn remember(dir: &Path, bytes: &[u8], slim: bool) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let id = content_hash(bytes);
    let mut list = library_index(dir);
    if let Some(entry) = list.iter_mut().find(|e| e.id == id) {
        if entry.slim == slim {
            return Ok(());
        }
        entry.slim = slim;
        return library_save(dir, &list);
    }
    let png = dir.join(format!("{id}.png"));
    if !png.is_file() {
        cosmetics::write_atomic(&png, bytes)?;
    }
    list.insert(0, LibraryEntry { id, slim });
    for gone in list.drain(LIBRARY_MAX.min(list.len())..) {
        let _ = std::fs::remove_file(dir.join(format!("{}.png", gone.id)));
    }
    library_save(dir, &list)
}

fn library(dir: &Path) -> Vec<LibrarySkinDto> {
    library_index(dir)
        .into_iter()
        .filter_map(|e| {
            let bytes = std::fs::read(dir.join(format!("{}.png", e.id))).ok()?;
            Some(LibrarySkinDto { data_url: format!("data:image/png;base64,{}", STANDARD.encode(bytes)), variant: variant_of(e.slim), id: e.id })
        })
        .collect()
}

fn forget(dir: &Path, id: &str) -> Result<(), String> {
    if !library_ok(id) {
        return Err("Скин не найден".into());
    }
    let mut list = library_index(dir);
    list.retain(|e| e.id != id);
    library_save(dir, &list)?;
    let _ = std::fs::remove_file(dir.join(format!("{id}.png")));
    Ok(())
}

fn remember_current(dir: &Path, file: &Path) {
    let config = cosmetics::read_config(file);
    if let (Some(slim), Ok(bytes)) = (slim_in(&config), std::fs::read(png_beside(file))) {
        let _ = remember(dir, &bytes, slim);
    }
}

fn store(file: &Path, config: Value) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    cosmetics::write_atomic(file, text.as_bytes())
}

fn put(file: &Path, bytes: &[u8], slim: bool) -> Result<PseudoSkinDto, String> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    cosmetics::write_atomic(&png_beside(file), bytes)?;
    let mut config = cosmetics::read_config(file);
    let share = shared_in(&config);
    if let Some(map) = config.as_object_mut() {
        map.insert(KEY.into(), json!({ "file": SKIN_FILE, "slim": slim, "share": share }));
    }
    store(file, config)?;
    Ok(read(file))
}

fn drop_skin(file: &Path) -> Result<(), String> {
    let mut config = cosmetics::read_config(file);
    let had = config.as_object_mut().is_some_and(|map| map.remove(KEY).is_some());
    if had {
        store(file, config)?;
    }
    match std::fs::remove_file(png_beside(file)) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

fn set_variant(file: &Path, slim: bool) -> Result<PseudoSkinDto, String> {
    let mut config = cosmetics::read_config(file);
    if slim_in(&config).is_none() {
        return Err("Сначала выбери скин".into());
    }
    if let Some(entry) = config.get_mut(KEY).and_then(Value::as_object_mut) {
        entry.insert("slim".into(), Value::Bool(slim));
    }
    store(file, config)?;
    Ok(read(file))
}

fn set_share(file: &Path, share: bool) -> Result<PseudoSkinDto, String> {
    let mut config = cosmetics::read_config(file);
    if slim_in(&config).is_none() {
        return Err("Сначала выбери скин".into());
    }
    if let Some(entry) = config.get_mut(KEY).and_then(Value::as_object_mut) {
        entry.insert("share".into(), Value::Bool(share));
    }
    store(file, config)?;
    Ok(read(file))
}

#[tauri::command]
pub fn pseudo_skin_share(account: AccountRef, share: bool) -> Result<PseudoSkinDto, String> {
    own_share(&account, &account_file(&account)?, share)
}

fn lost(file: &Path) -> bool {
    if matches!(file.try_exists(), Ok(false)) {
        return true;
    }
    if slim_in(&cosmetics::read_config(file)).is_none() {
        return false;
    }
    match std::fs::read(png_beside(file)) {
        Ok(bytes) => !skins::png_size(&bytes).is_some_and(|(w, h)| fits(w, h)),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

pub fn ensure(file: &Path) -> Result<bool, String> {
    if !lost(file) {
        return Ok(false);
    }
    put(file, GREETER, false).map(|_| true)
}

pub fn lend(file: &Path, bytes: &[u8], slim: bool, unplugged: bool) -> Result<(), String> {
    if !skins::png_size(bytes).is_some_and(|(w, h)| fits(w, h)) {
        return Err("сохранённый скин не того размера".into());
    }
    let wanted = json!({ "file": SKIN_FILE, "slim": slim, "share": true, LENT: unplugged, LICENSED: true });
    let mut config = cosmetics::read_config(file);
    let same_picture = std::fs::read(png_beside(file)).is_ok_and(|kept| kept == bytes);
    if same_picture && config.get(KEY) == Some(&wanted) {
        return Ok(());
    }
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if !same_picture {
        cosmetics::write_atomic(&png_beside(file), bytes)?;
    }
    if let Some(map) = config.as_object_mut() {
        map.insert(KEY.into(), wanted);
    }
    store(file, config)
}

pub fn is_lent(file: &Path) -> bool {
    cosmetics::read_config(file).get(KEY).and_then(|entry| entry.get(LENT)).and_then(Value::as_bool).unwrap_or(false)
}

pub fn take_back(file: &Path) -> Result<(), String> {
    if file.exists() { drop_skin(file) } else { Ok(()) }
}

pub fn stock(game: &Path) -> Result<(), String> {
    let dir = game.join("bm-cosmetics").join("skins");
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for bytes in OFFICIAL {
        let file = dir.join(format!("{}.png", content_hash(bytes)));
        if std::fs::read(&file).ok().as_deref() != Some(bytes) {
            cosmetics::write_atomic(&file, bytes)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub fn pseudo_skin_state(account: AccountRef) -> Result<PseudoSkinDto, String> {
    let file = account_file(&account)?;
    if account.is_offline() {
        if let Err(e) = ensure(&file) {
            launcher_log::append_line(&format!("Скин: «Коготь» не надет — {e}"));
        }
    }
    if !mine(&account, &file) {
        return Ok(blank());
    }
    if let Ok(dir) = library_dir() {
        remember_current(&dir, &file);
    }
    Ok(read(&file))
}

#[tauri::command]
pub fn pseudo_skin_library() -> Result<Vec<LibrarySkinDto>, String> {
    Ok(library(&library_dir()?))
}

#[tauri::command]
pub fn pseudo_skin_forget(id: String) -> Result<Vec<LibrarySkinDto>, String> {
    let dir = library_dir()?;
    forget(&dir, &id)?;
    Ok(library(&dir))
}

#[tauri::command]
pub fn pseudo_skin_set(account: AccountRef, png_base64: String, variant: String) -> Result<PseudoSkinDto, String> {
    let bytes = decode(&png_base64)?;
    let slim = is_slim(&variant);
    let dto = put(&account_file(&account)?, &bytes, slim)?;
    if let Ok(dir) = library_dir() {
        let _ = remember(&dir, &bytes, slim);
    }
    Ok(dto)
}

#[tauri::command]
pub fn pseudo_skin_variant(account: AccountRef, variant: String) -> Result<PseudoSkinDto, String> {
    own_variant(&account, &account_file(&account)?, is_slim(&variant))
}

#[tauri::command]
pub fn pseudo_skin_clear(account: AccountRef) -> Result<(), String> {
    own_clear(&account, &account_file(&account)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-pseudo-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn header(w: u32, h: u32) -> Vec<u8> {
        let mut bytes = b"\x89PNG\r\n\x1a\n\0\0\0\rIHDR".to_vec();
        bytes.extend_from_slice(&w.to_be_bytes());
        bytes.extend_from_slice(&h.to_be_bytes());
        bytes.extend_from_slice(&[8, 6, 0, 0, 0]);
        bytes
    }

    #[test]
    fn a_nick_without_a_skin_gets_the_claw_and_keeps_its_own_choice() {
        let file = folder("ensure").join("offline-new").join("cosmetics.json");
        assert!(ensure(&file).unwrap());
        assert!(present(&file));
        assert_eq!(std::fs::read(png_beside(&file)).unwrap(), GREETER);
        assert!(!ensure(&file).unwrap());
        let own = header(128, 128);
        put(&file, &own, true).unwrap();
        assert!(!ensure(&file).unwrap());
        assert_eq!(std::fs::read(png_beside(&file)).unwrap(), own);
        drop_skin(&file).unwrap();
        assert!(!ensure(&file).unwrap());
        assert!(!present(&file));
    }

    #[test]
    fn the_mod_knows_the_given_skin_by_its_hash() {
        assert_eq!(content_hash(GREETER), "189b3ec590cb15b87614c5baca98408246e49cb54fe130e3a85b1beef5d7fc79", "новый «Коготь» допиши в GivenSkin.java мода");
        let file = folder("given").join("cosmetics.json");
        ensure(&file).unwrap();
        let seen = shared_at(&file).unwrap();
        assert_eq!((seen.hash, seen.slim), (content_hash(GREETER), false));
    }

    #[test]
    fn a_missing_or_broken_picture_is_put_back() {
        let file = folder("repair").join("offline-old").join("cosmetics.json");
        for broken in [None, Some(&b""[..]), Some(&b"not a picture"[..])] {
            put(&file, &header(64, 64), true).unwrap();
            match broken {
                Some(bytes) => std::fs::write(png_beside(&file), bytes).unwrap(),
                None => std::fs::remove_file(png_beside(&file)).unwrap(),
            }
            assert!(ensure(&file).unwrap());
            assert_eq!(std::fs::read(png_beside(&file)).unwrap(), GREETER);
        }
    }

    #[test]
    fn a_licensed_skin_reaches_the_mod_and_other_players() {
        let file = folder("lend").join("ms-one").join("cosmetics.json");
        take_back(&file).unwrap();
        assert!(!file.exists());
        assert!(lend(&file, &header(50, 50), true, true).is_err());
        assert!(!present(&file));
        for unplugged in [true, false] {
            lend(&file, &header(64, 64), true, unplugged).unwrap();
            assert!(present(&file));
            assert_eq!(is_lent(&file), unplugged);
            let config = cosmetics::read_config(&file);
            let seen = shared_at(&file).unwrap();
            assert_eq!((seen.bytes, seen.slim, seen.hash), (header(64, 64), true, content_hash(&header(64, 64))));
            assert_eq!(config[KEY][LICENSED], true);
            assert_eq!(config[KEY]["slim"], true);
        }
        lend(&file, &header(64, 32), false, false).unwrap();
        assert_eq!(std::fs::read(png_beside(&file)).unwrap(), header(64, 32));
        assert_eq!(slim_in(&cosmetics::read_config(&file)), Some(false));
        take_back(&file).unwrap();
        assert!(!present(&file));
        assert!(shared_at(&file).is_none());
    }

    #[test]
    fn the_same_licensed_skin_is_not_written_twice() {
        let file = folder("lend-twice").join("cosmetics.json");
        std::fs::write(&file, r#"{"wearing":{"hat":"crown"}}"#).unwrap();
        lend(&file, &header(64, 64), false, false).unwrap();
        let written = std::fs::metadata(&file).unwrap().modified().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
        lend(&file, &header(64, 64), false, false).unwrap();
        assert_eq!(std::fs::metadata(&file).unwrap().modified().unwrap(), written);
        assert_eq!(cosmetics::read_config(&file)["wearing"]["hat"], "crown");
    }

    #[test]
    fn official_skins_wait_in_the_game_without_the_network() {
        let game = folder("stock");
        stock(&game).unwrap();
        let dir = game.join("bm-cosmetics").join("skins");
        for bytes in OFFICIAL {
            assert!(shareable(bytes));
            let file = dir.join(format!("{}.png", content_hash(bytes)));
            assert_eq!(std::fs::read(&file).unwrap(), bytes);
            std::fs::write(&file, b"broken").unwrap();
        }
        stock(&game).unwrap();
        for bytes in OFFICIAL {
            assert_eq!(std::fs::read(dir.join(format!("{}.png", content_hash(bytes)))).unwrap(), bytes);
        }
    }

    #[test]
    fn accepts_only_skin_shapes() {
        for (w, h) in [(64, 64), (64, 32), (128, 128), (128, 64), (512, 512)] {
            assert!(fits(w, h), "{w}x{h}");
        }
        for (w, h) in [(32, 32), (100, 100), (64, 48), (8192, 8192), (0, 0), (128, 32)] {
            assert!(!fits(w, h), "{w}x{h}");
        }
    }

    #[test]
    fn decodes_only_real_pngs() {
        let ok = STANDARD.encode(header(128, 128));
        assert!(decode(&ok).is_ok());
        assert!(decode(&format!("data:image/png;base64,{ok}")).is_ok());
        assert!(decode(&STANDARD.encode(header(70, 70))).is_err());
        assert!(decode(&STANDARD.encode(b"not a png at all, really not")).is_err());
        assert!(decode("%%%").is_err());
    }

    #[test]
    fn keeps_skin_and_other_settings_together() {
        let dir = folder("keep");
        let file = dir.join("cosmetics.json");
        std::fs::write(&file, r#"{"registryUrl":"https://example.test/x.json","wearing":{"hat":"crown"}}"#).unwrap();
        assert!(!present(&file));
        let saved = put(&file, &header(64, 64), true).unwrap();
        assert_eq!(saved.variant, "slim");
        assert!(saved.data_url.is_some());
        assert!(present(&file));
        let config = cosmetics::read_config(&file);
        assert_eq!(config["registryUrl"], "https://example.test/x.json");
        assert_eq!(config["wearing"]["hat"], "crown");
        assert_eq!(config[KEY]["file"], SKIN_FILE);
        assert_eq!(set_variant(&file, false).unwrap().variant, "classic");
        drop_skin(&file).unwrap();
        assert!(!present(&file));
        assert!(!png_beside(&file).exists());
        assert_eq!(read(&file), PseudoSkinDto { data_url: None, variant: "classic".into(), shared: false, shareable: false });
        assert_eq!(cosmetics::read_config(&file)["wearing"]["hat"], "crown");
        assert!(set_variant(&file, true).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn sharing_survives_a_new_skin_and_stops_at_big_ones() {
        let dir = folder("share");
        let file = dir.join("cosmetics.json");
        let fresh = put(&file, &header(64, 64), false).unwrap();
        assert!(fresh.shared && fresh.shareable);
        assert!(!set_share(&file, false).unwrap().shared);
        assert!(!put(&file, &header(64, 64), true).unwrap().shared);
        let on = set_share(&file, true).unwrap();
        assert!(on.shared && on.shareable);
        assert!(put(&file, &header(1024, 1024), true).unwrap().shared);
        let big = put(&file, &header(2048, 2048), true).unwrap();
        assert!(big.shared && !big.shareable);
        assert!(!set_share(&file, false).unwrap().shared);
        drop_skin(&file).unwrap();
        assert!(set_share(&file, true).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn library_keeps_every_skin_once() {
        let dir = folder("library");
        remember(&dir, &header(64, 64), false).unwrap();
        let mut other = header(128, 128);
        other.push(1);
        remember(&dir, &other, true).unwrap();
        remember(&dir, &header(64, 64), true).unwrap();
        let list = library(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].variant, "slim");
        assert_eq!(list[1].variant, "slim");
        assert!(list[1].data_url.starts_with("data:image/png;base64,"));
        forget(&dir, &list[0].id.clone()).unwrap();
        assert_eq!(library(&dir).len(), 1);
        assert!(forget(&dir, "../config").is_err());
        assert_eq!(library(&dir).len(), 1);
    }

    fn account(kind: &str) -> AccountRef {
        serde_json::from_value(json!({ "kind": kind, "name": "Vasya", "uuid": "069a79f4-44e9-4726-a5be-fca90e38aaf5" })).unwrap()
    }

    #[test]
    fn ely_takes_a_pseudo_skin_and_microsoft_does_not() {
        assert!(takes(&account("offline")).is_ok());
        assert!(takes(&account("ely")).is_ok());
        assert!(takes(&account("microsoft")).is_err());
        assert!(account_file(&account("microsoft")).is_err());
        assert_ne!(Owner::of_account(&account("ely")).unwrap(), Owner::of_account(&account("offline")).unwrap());
    }

    #[test]
    fn an_account_skin_is_not_taken_for_a_chosen_one() {
        let file = folder("chosen").join("ely-one").join("cosmetics.json");
        let ely = account("ely");
        lend(&file, &header(64, 64), false, false).unwrap();
        assert!(!chosen(&file));
        assert!(own_variant(&ely, &file, true).is_err());
        assert!(own_share(&ely, &file, false).is_err());
        own_clear(&ely, &file).unwrap();
        assert!(present(&file));
        put(&file, &header(128, 128), true).unwrap();
        assert!(chosen(&file));
        assert!(cosmetics::read_config(&file)[KEY].get(LICENSED).is_none());
        assert!(!own_share(&ely, &file, false).unwrap().shared);
        assert_eq!(own_variant(&ely, &file, false).unwrap().variant, "classic");
        own_clear(&ely, &file).unwrap();
        assert!(!present(&file));
    }

    #[test]
    fn missing_picture_means_no_skin() {
        let dir = folder("gone");
        let file = dir.join("cosmetics.json");
        put(&file, &header(64, 64), false).unwrap();
        std::fs::remove_file(png_beside(&file)).unwrap();
        assert!(!present(&file));
        assert!(read(&file).data_url.is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
