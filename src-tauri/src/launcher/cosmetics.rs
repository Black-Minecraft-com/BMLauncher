use std::cmp::Ordering;
use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tauri::AppHandle;

use crate::launcher::home::{self, HomePersist};
use crate::launcher::loader_version;
use crate::launcher::vanilla_launch::LaunchAuth;
use crate::launcher::{account_store, capes, cosmetics_mod, costume, launcher_log, offline_uuid, paths, pseudo_skin, skins};

const MOD_FILE: &str = "bm-cosmetics.jar";
const MOD_OFF_FILE: &str = "bm-cosmetics.jar.disabled";
const MOD_PREFIXES: [&str; 2] = ["bm-cosmetics", "blau-cosmetics"];
const CONFIG_PROPERTY: &str = "blau.cosmetics.config";
pub const SLOTS: [&str; 9] = ["hat", "hair", "ears", "face", "shoulder", "back", "tail", "wrist", "aura"];

fn yes() -> bool {
    true
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CosmeticsPrefs {
    #[serde(default = "yes")]
    pub enabled: bool,
    #[serde(default = "yes")]
    pub show_mine: bool,
    #[serde(default = "yes")]
    pub show_others: bool,
    #[serde(default)]
    pub wearing: BTreeMap<String, String>,
    #[serde(default)]
    pub cape: Option<String>,
    #[serde(default)]
    pub hide_drawings: bool,
}

impl CosmeticsPrefs {
    fn drawn_cape(self) -> Option<String> {
        self.cape.filter(|cape| self.enabled && self.show_mine && is_cape(cape))
    }
}

fn is_cape(cape: &str) -> bool {
    capes::optifine_nick(cape).is_some() || matches!(cape.len(), 64 | 960) && cape.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

impl Default for CosmeticsPrefs {
    fn default() -> Self {
        Self { enabled: true, show_mine: true, show_others: true, wearing: BTreeMap::new(), cape: None, hide_drawings: false }
    }
}

#[derive(Debug, PartialEq)]
pub enum Placed {
    Ready,
    Skipped,
    Missing,
    LoaderTooOld(String),
}

const CONFIG_FILE: &str = "cosmetics.json";

static ADOPTING: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner(String);

#[derive(Debug, Clone, Deserialize)]
pub struct AccountRef {
    kind: String,
    name: String,
    #[serde(default)]
    uuid: Option<String>,
}

impl AccountRef {
    pub fn is_offline(&self) -> bool {
        self.kind == "offline"
    }

    pub fn is_ely(&self) -> bool {
        self.kind == "ely"
    }
}

impl Owner {
    fn is_offline(&self) -> bool {
        self.0.starts_with("offline-")
    }

    fn is_ely(&self) -> bool {
        self.0.starts_with("ely-")
    }

    fn new(kind: &str, uuid: &str) -> Result<Self, String> {
        let id: String = uuid.chars().filter(|c| *c != '-').collect::<String>().to_ascii_lowercase();
        if id.len() != 32 || !id.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err("Не понял, чей это костюм: у аккаунта странный идентификатор".into());
        }
        Ok(Self(format!("{kind}-{id}")))
    }

    fn offline(nick: &str) -> Self {
        Self(format!("offline-{}", offline_uuid::offline_player_uuid(nick.trim()).replace('-', "")))
    }

    pub fn of_auth(auth: &LaunchAuth) -> Result<Self, String> {
        match &auth.uuid {
            Some(uuid) => Self::new(if auth.ely { "ely" } else { "ms" }, uuid),
            None => Ok(Self::offline(&auth.name)),
        }
    }

    pub fn of_launch(home: &HomePersist, nick: &str) -> Result<Self, String> {
        match home.selected_account.as_deref().filter(|uuid| !uuid.is_empty()) {
            Some(uuid) => Self::new(if account_store::get(uuid).is_some_and(|a| a.is_ely()) { "ely" } else { "ms" }, uuid),
            None => Ok(Self::offline(nick)),
        }
    }

    pub(crate) fn of_account(account: &AccountRef) -> Result<Self, String> {
        match (account.kind.as_str(), &account.uuid) {
            ("microsoft", Some(uuid)) => Self::new("ms", uuid),
            ("ely", Some(uuid)) => Self::new("ely", uuid),
            ("offline", _) => Ok(Self::offline(&account.name)),
            _ => Err("Не понял, чей это костюм".into()),
        }
    }

    fn active() -> Option<Self> {
        let home = home::load_home().ok()?;
        if let Some(stored) = home.selected_account.as_deref().and_then(account_store::get) {
            return Self::new(if stored.is_ely() { "ely" } else { "ms" }, &stored.uuid).ok();
        }
        if option_env!("BLAU_NO_OFFLINE").is_some() {
            return None;
        }
        let nick = home.selected_nick.as_deref().map(str::trim).filter(|nick| !nick.is_empty());
        nick.or(home.nicks.first().map(String::as_str)).map(Self::offline)
    }
}

fn file_of(settings: &Path, owner: &Owner) -> PathBuf {
    settings.join("cosmetics").join(&owner.0).join(CONFIG_FILE)
}

fn split_already(settings: &Path) -> bool {
    std::fs::read_dir(settings.join("cosmetics")).is_ok_and(|closets| closets.flatten().any(|closet| closet.path().join(CONFIG_FILE).is_file()))
}

fn adopt_shared(settings: &Path, active: impl FnOnce() -> Option<Owner>) -> Result<(), String> {
    let _guard = ADOPTING.lock().unwrap_or_else(|e| e.into_inner());
    let shared = settings.join(CONFIG_FILE);
    if !shared.is_file() || split_already(settings) {
        return Ok(());
    }
    let Some(owner) = active() else {
        return Ok(());
    };
    let target = file_of(settings, &owner);
    std::fs::create_dir_all(target.parent().unwrap_or(settings)).map_err(|e| e.to_string())?;
    std::fs::rename(&shared, &target).map_err(|e| format!("Не вышло перенести костюм в аккаунт: {e}"))?;
    launcher_log::append_line("Костюм: общий костюм теперь у выбранного аккаунта, у остальных свои");
    Ok(())
}

pub(crate) fn config_path(owner: &Owner) -> Result<PathBuf, String> {
    let settings = paths::launcher_settings_dir()?;
    adopt_shared(&settings, Owner::active)?;
    Ok(file_of(&settings, owner))
}

fn is_item_id(id: &str) -> bool {
    (1..=64).contains(&id.chars().count()) && id.chars().all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | 'а'..='я' | 'ё'))
}

pub(crate) fn read_config(file: &Path) -> Value {
    std::fs::read_to_string(file)
        .ok()
        .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}))
}

fn read_prefs(file: &Path) -> CosmeticsPrefs {
    serde_json::from_value(read_config(file)).unwrap_or_default()
}

pub fn write_atomic(file: &Path, data: &[u8]) -> Result<(), String> {
    let mut name = file.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let tmp = file.with_file_name(name);
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, file).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        e.to_string()
    })
}

fn write_prefs(file: &Path, mut prefs: CosmeticsPrefs) -> Result<CosmeticsPrefs, String> {
    prefs.wearing.retain(|slot, id| SLOTS.contains(&slot.as_str()) && is_item_id(id));
    prefs.cape = prefs.cape.filter(|cape| is_cape(cape));
    let mut config = read_config(file);
    let fresh = serde_json::to_value(&prefs).map_err(|e| e.to_string())?;
    if let (Some(config), Value::Object(fresh)) = (config.as_object_mut(), fresh) {
        config.extend(fresh);
    }
    let text = serde_json::to_string_pretty(&config).map_err(|e| e.to_string())?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    write_atomic(file, text.as_bytes())?;
    Ok(prefs)
}

pub(crate) fn is_our_mod(file_name: &str) -> bool {
    let name = file_name.to_lowercase();
    let name = name.strip_suffix(".disabled").unwrap_or(&name);
    name.ends_with(".jar") && MOD_PREFIXES.iter().any(|prefix| name.starts_with(prefix))
}

fn our_jars(mods: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(mods) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
            name.ends_with(".jar") && is_our_mod(&name)
        })
        .collect()
}

fn remove(path: &Path) -> Result<(), String> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => Err(e.to_string()),
        _ => Ok(()),
    }
}

pub fn loader_too_old(version_id: &str, loader: &str) -> bool {
    cosmetics_mod::min_loader(version_id).is_some_and(|min| loader_version::compare(loader, &min) == Ordering::Less)
}

pub fn shown(owner: &Owner) -> BTreeMap<String, String> {
    let prefs = config_path(owner).map(|file| read_prefs(&file)).unwrap_or_default();
    if prefs.enabled && prefs.show_mine {
        prefs.wearing
    } else {
        BTreeMap::new()
    }
}

pub fn cape(owner: &Owner) -> Option<String> {
    config_path(owner).ok().and_then(|file| read_prefs(&file).drawn_cape())
}

pub fn visible(owner: &Owner) -> bool {
    !shown(owner).is_empty()
}

fn pseudo_wanted(file: &Path, owner: &Owner) -> bool {
    pseudo_skin::present(file) && (owner.is_offline() || pseudo_skin::is_lent(file) || owner.is_ely() && pseudo_skin::chosen(file))
}

pub fn ensure_skin(owner: &Owner) -> Result<bool, String> {
    if !owner.is_offline() {
        return Ok(false);
    }
    pseudo_skin::ensure(&config_path(owner)?)
}

pub fn lend_skin(owner: &Owner, auth: &LaunchAuth) -> Result<bool, String> {
    let Some(uuid) = auth.uuid.as_deref() else { return Ok(false) };
    lend_account_skin(owner, uuid, &auth.name, auth.ely, Some(auth.unplugged))
}

pub fn lend_account_skin(owner: &Owner, uuid: &str, name: &str, ely: bool, unplugged: Option<bool>) -> Result<bool, String> {
    let file = config_path(owner)?;
    let unplugged = unplugged.unwrap_or_else(|| pseudo_skin::is_lent(&file));
    let kept = if ely { skins::kept_ely_skin(name) } else { skins::kept_skin(uuid) };
    lend_into(&file, kept, ely, unplugged)
}

fn lend_into(file: &Path, kept: Option<(Vec<u8>, bool)>, ely: bool, unplugged: bool) -> Result<bool, String> {
    if ely && pseudo_skin::chosen(file) {
        return Ok(unplugged);
    }
    match kept {
        Some((bytes, slim)) => pseudo_skin::lend(file, &bytes, slim, unplugged).map(|()| unplugged),
        None if unplugged => Ok(false),
        None => pseudo_skin::take_back(file).map(|()| false),
    }
}

pub fn dressed(owner: &Owner) -> bool {
    visible(owner) || cape(owner).is_some() || config_path(owner).is_ok_and(|file| pseudo_wanted(&file, owner))
}

fn wanted(mods: &Path, prefs: &CosmeticsPrefs, pseudo: bool) -> bool {
    !mods.join(MOD_OFF_FILE).exists() && (pseudo || prefs.enabled && (!prefs.wearing.is_empty() || prefs.cape.is_some() || !our_jars(mods).is_empty()))
}

pub async fn bring(app: &AppHandle, version_id: &str, mods: &Path, owner: &Owner) -> Result<(), String> {
    let file = config_path(owner)?;
    if cosmetics_mod::loader_of(version_id).is_none() || !wanted(mods, &read_prefs(&file), pseudo_wanted(&file, owner)) {
        return Ok(());
    }
    cosmetics_mod::refresh(false).await?;
    cosmetics_mod::bring(app, version_id).await
}

fn place_into(mods: &Path, prefs: &CosmeticsPrefs, pseudo: bool, loader: Option<&str>, min_loader: &str, jar: Option<&[u8]>) -> Result<Placed, String> {
    let found = our_jars(mods);
    let wanted = wanted(mods, prefs, pseudo);
    let old_loader = loader.filter(|v| loader_version::compare(v, min_loader) == Ordering::Less);
    if !wanted || old_loader.is_some() {
        for jar in &found {
            remove(jar)?;
        }
        return Ok(match old_loader {
            Some(v) if wanted => Placed::LoaderTooOld(v.to_string()),
            _ => Placed::Skipped,
        });
    }
    let Some(bytes) = jar else {
        for jar in &found {
            remove(jar)?;
        }
        return Ok(Placed::Missing);
    };
    let target = mods.join(MOD_FILE);
    for jar in found.iter().filter(|jar| **jar != target) {
        remove(jar)?;
    }
    if std::fs::read(&target).ok().as_deref() != Some(bytes) {
        std::fs::create_dir_all(mods).map_err(|e| e.to_string())?;
        write_atomic(&target, bytes)?;
    }
    Ok(Placed::Ready)
}

pub fn prepare(version_id: &str, mods: &Path, profile: &Value, owner: &Owner) -> Result<(Placed, Option<String>), String> {
    let (jar, min_loader) = match (cosmetics_mod::stored(version_id), cosmetics_mod::min_loader(version_id)) {
        (Some((jar, min)), _) => (Some(jar), min),
        (None, Some(min)) => (std::fs::read(mods.join(MOD_FILE)).ok().filter(|bytes| cosmetics_mod::genuine(version_id, bytes)), min),
        (None, None) => {
            if cosmetics_mod::loader_of(version_id).is_some() {
                for jar in our_jars(mods) {
                    remove(&jar)?;
                }
            }
            return Ok((Placed::Skipped, None));
        }
    };
    let file = config_path(owner)?;
    let loader = cosmetics_mod::loader_of(version_id).and_then(|kind| kind.installed_version(profile));
    let placed = place_into(mods, &read_prefs(&file), pseudo_wanted(&file, owner), loader.as_deref(), &min_loader, jar.as_deref())?;
    let argument = (placed == Placed::Ready).then(|| format!("-D{}={}", CONFIG_PROPERTY, paths::path_for_display(&file)));
    Ok((placed, argument))
}

#[tauri::command]
pub fn kid_mod_installed(row_id: String) -> bool {
    let Some(game) = crate::launcher::instances::existing_game_dir(row_id.trim()) else {
        return false;
    };
    [false, true].into_iter().any(|over| !our_jars(&costume::mods_dir(&game, over)).is_empty())
}

#[tauri::command]
pub fn cosmetics_state(account: AccountRef) -> Result<CosmeticsPrefs, String> {
    Ok(read_prefs(&config_path(&Owner::of_account(&account)?)?))
}

#[tauri::command]
pub async fn cosmetics_loaders() -> Vec<String> {
    cosmetics_mod::loaders().await
}

#[tauri::command]
pub async fn cosmetics_first_version(game: String) -> String {
    cosmetics_mod::first_version(&game).await
}

#[tauri::command]
pub fn cosmetics_save(account: AccountRef, prefs: CosmeticsPrefs) -> Result<CosmeticsPrefs, String> {
    let file = config_path(&Owner::of_account(&account)?)?;
    let before = read_prefs(&file).wearing;
    let saved = write_prefs(&file, prefs)?;
    if saved.wearing != before {
        costume::outfit_changed();
    }
    Ok(saved)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MOD_JAR: &[u8] = b"fresh";

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-cosmetics-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn dressed() -> CosmeticsPrefs {
        CosmeticsPrefs { wearing: BTreeMap::from([("back".to_string(), "fire_wings".to_string())]), ..Default::default() }
    }

    #[test]
    fn keeps_exactly_one_fresh_copy() {
        let dir = folder("one");
        std::fs::write(dir.join("blau-cosmetics-fabric-0.1.0+1.21.1.jar"), b"old").unwrap();
        std::fs::write(dir.join(MOD_FILE), b"old").unwrap();
        std::fs::write(dir.join("sodium.jar"), b"other").unwrap();
        assert_eq!(place_into(&dir, &dressed(), false, Some("0.16.14"), "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Ready);
        assert_eq!(our_jars(&dir), vec![dir.join(MOD_FILE)]);
        assert_eq!(std::fs::read(dir.join(MOD_FILE)).unwrap(), MOD_JAR);
        assert!(dir.join("sodium.jar").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn stays_away_when_not_wanted() {
        let dir = folder("away");
        assert_eq!(place_into(&dir, &CosmeticsPrefs::default(), false, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Skipped);
        assert!(our_jars(&dir).is_empty());
        place_into(&dir, &dressed(), false, None, "0.16.0", Some(MOD_JAR)).unwrap();
        let off = CosmeticsPrefs { enabled: false, ..dressed() };
        assert_eq!(place_into(&dir, &off, false, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Skipped);
        assert!(our_jars(&dir).is_empty());
        std::fs::write(dir.join(MOD_OFF_FILE), b"x").unwrap();
        assert_eq!(place_into(&dir, &dressed(), false, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Skipped);
        assert!(our_jars(&dir).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn inscription_keeps_russian_letters() {
        assert!(is_item_id("ticker_visor__plain__plain__иди_нахуй"));
        for id in ["", "ПРИВЕТ", "../x", "a b", "ticker\n"] {
            assert!(!is_item_id(id), "{id}");
        }
    }

    #[test]
    fn pseudo_skin_alone_brings_the_mod() {
        let dir = folder("pseudo");
        let bare = CosmeticsPrefs::default();
        assert_eq!(place_into(&dir, &bare, true, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Ready);
        assert_eq!(our_jars(&dir), vec![dir.join(MOD_FILE)]);
        let off = CosmeticsPrefs { enabled: false, ..CosmeticsPrefs::default() };
        assert_eq!(place_into(&dir, &off, true, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Ready);
        std::fs::write(dir.join(MOD_OFF_FILE), b"x").unwrap();
        assert_eq!(place_into(&dir, &bare, true, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Skipped);
        assert!(our_jars(&dir).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_chosen_pseudo_skin_belongs_to_offline_and_ely_accounts() {
        let dir = folder("pseudo-owner");
        let offline = account("offline", "Vasya", None);
        let ely = account("ely", "Vasya", Some(UUID));
        let licensed = account("microsoft", "Vasya", Some(UUID));
        assert_ne!(file_of(&dir, &offline), file_of(&dir, &ely));
        for owner in [&offline, &ely, &licensed] {
            let file = file_of(&dir, owner);
            std::fs::create_dir_all(file.parent().unwrap()).unwrap();
            std::fs::write(&file, r#"{"pseudoSkin":{"file":"pseudo-skin.png","slim":false}}"#).unwrap();
            std::fs::write(file.with_file_name("pseudo-skin.png"), b"png").unwrap();
        }
        assert!(pseudo_wanted(&file_of(&dir, &offline), &offline));
        assert!(pseudo_wanted(&file_of(&dir, &ely), &ely));
        assert!(!pseudo_wanted(&file_of(&dir, &licensed), &licensed));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn the_ely_skin_never_replaces_the_chosen_one() {
        let dir = folder("pseudo-lend");
        let file = dir.join("cosmetics.json");
        let png = include_bytes!("../../../static/skins/wide/claw.png").to_vec();
        let other = include_bytes!("../../../static/skins/slim/claw.png").to_vec();
        let picture = file.with_file_name("pseudo-skin.png");
        std::fs::write(&file, r#"{"pseudoSkin":{"file":"pseudo-skin.png","slim":false}}"#).unwrap();
        std::fs::write(&picture, &png).unwrap();
        lend_into(&file, Some((other.clone(), true)), true, false).unwrap();
        lend_into(&file, None, true, false).unwrap();
        assert_eq!(std::fs::read(&picture).unwrap(), png);
        assert!(pseudo_skin::chosen(&file));
        lend_into(&file, Some((other.clone(), true)), false, false).unwrap();
        assert_eq!(std::fs::read(&picture).unwrap(), other);
        assert!(!pseudo_skin::chosen(&file));
        lend_into(&file, Some((png.clone(), false)), true, false).unwrap();
        assert_eq!(std::fs::read(&picture).unwrap(), png);
        lend_into(&file, None, true, false).unwrap();
        assert!(!pseudo_skin::present(&file));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn old_loader_never_gets_the_mod() {
        let dir = folder("loader");
        assert_eq!(place_into(&dir, &dressed(), false, Some("0.15.11"), "0.16.0", Some(MOD_JAR)).unwrap(), Placed::LoaderTooOld("0.15.11".into()));
        assert!(our_jars(&dir).is_empty());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unchecked_copy_never_starts() {
        let dir = folder("offline");
        assert_eq!(place_into(&dir, &dressed(), false, None, "0.16.0", None).unwrap(), Placed::Missing);
        assert!(our_jars(&dir).is_empty());
        std::fs::write(dir.join(MOD_FILE), b"old").unwrap();
        assert_eq!(place_into(&dir, &dressed(), false, None, "0.16.0", None).unwrap(), Placed::Missing);
        assert!(our_jars(&dir).is_empty());
        std::fs::write(dir.join(MOD_FILE), b"swapped").unwrap();
        assert_eq!(place_into(&dir, &dressed(), false, None, "0.16.0", Some(MOD_JAR)).unwrap(), Placed::Ready);
        assert_eq!(std::fs::read(dir.join(MOD_FILE)).unwrap(), MOD_JAR);
        std::fs::remove_dir_all(dir).unwrap();
    }

    const UUID: &str = "069a79f4-44e9-4726-a5be-fca90e38aaf5";

    fn account(kind: &str, name: &str, uuid: Option<&str>) -> Owner {
        Owner::of_account(&AccountRef { kind: kind.into(), name: name.into(), uuid: uuid.map(String::from) }).unwrap()
    }

    #[test]
    fn shared_costume_moves_to_the_active_account_once() {
        let dir = folder("adopt");
        let shared = dir.join(CONFIG_FILE);
        let raw = r#"{"registryUrl":"https://example.test/x.json","showOthers":false,"wearing":{"hat":"crown"}}"#;
        std::fs::write(&shared, raw).unwrap();
        let (active, other) = (account("ely", "Vasya", Some(UUID)), account("offline", "Petya", None));

        adopt_shared(&dir, || None).unwrap();
        assert!(shared.exists());

        adopt_shared(&dir, || Some(active.clone())).unwrap();
        assert!(!shared.exists());
        assert_eq!(std::fs::read_to_string(file_of(&dir, &active)).unwrap(), raw);
        assert_eq!(read_prefs(&file_of(&dir, &other)), CosmeticsPrefs::default());

        std::fs::write(&shared, r#"{"wearing":{"back":"fire_wings"}}"#).unwrap();
        adopt_shared(&dir, || Some(other.clone())).unwrap();
        assert_eq!(read_prefs(&file_of(&dir, &other)), CosmeticsPrefs::default());
        assert_eq!(std::fs::read_to_string(file_of(&dir, &active)).unwrap(), raw);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_account_has_its_own_costume() {
        let dir = folder("closets");
        let owners = [
            account("microsoft", "Vasya", Some(UUID)),
            account("ely", "Vasya", Some(UUID)),
            account("offline", "Vasya", None),
            account("offline", "Petya", None),
        ];
        for (i, owner) in owners.iter().enumerate() {
            let prefs = CosmeticsPrefs { wearing: BTreeMap::from([("hat".to_string(), format!("hat_{i}"))]), ..Default::default() };
            write_prefs(&file_of(&dir, owner), prefs).unwrap();
        }
        for (i, owner) in owners.iter().enumerate() {
            assert_eq!(read_prefs(&file_of(&dir, owner)).wearing["hat"], format!("hat_{i}"));
        }
        let folders: std::collections::BTreeSet<_> = owners.iter().map(|owner| file_of(&dir, owner).parent().unwrap().to_path_buf()).collect();
        assert_eq!(folders.len(), owners.len());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn screen_and_game_agree_on_the_owner() {
        let mut auth = LaunchAuth { name: "Vasya".into(), uuid: Some(UUID.into()), token: String::new(), agent: None, ely: false, unplugged: false };
        assert_eq!(Owner::of_auth(&auth).unwrap(), account("microsoft", "Old name", Some(&UUID.replace('-', "").to_uppercase())));
        auth.ely = true;
        assert_eq!(Owner::of_auth(&auth).unwrap(), account("ely", "Vasya", Some(UUID)));
        assert_eq!(Owner::of_auth(&LaunchAuth::offline("Vasya")).unwrap(), account("offline", "Vasya", None));
        assert!(Owner::new("ms", "../../evil").is_err());
    }

    #[test]
    fn saving_keeps_mod_fields_and_drops_junk() {
        let dir = folder("prefs");
        let file = dir.join("cosmetics.json");
        std::fs::write(&file, r#"{"registryUrl":"https://example.test/x.json","wearing":{"hat":"crown"}}"#).unwrap();
        assert_eq!(read_prefs(&file).wearing["hat"], "crown");
        let mut prefs = dressed();
        prefs.wearing.insert("hat".into(), "../evil".into());
        prefs.wearing.insert("nope".into(), "crown".into());
        assert_eq!(write_prefs(&file, prefs).unwrap(), dressed());
        assert_eq!(read_prefs(&file), dressed());
        assert_eq!(read_config(&file)["registryUrl"], "https://example.test/x.json");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_a_whole_drawn_cape_is_kept() {
        let whole = "0a".repeat(480);
        let prefs = |cape: &str| CosmeticsPrefs { cape: Some(cape.into()), ..CosmeticsPrefs::default() };
        assert_eq!(prefs(&whole).drawn_cape(), Some(whole.clone()));
        let official = "ab".repeat(32);
        assert_eq!(prefs(&official).drawn_cape(), Some(official));
        assert_eq!(prefs("zz").drawn_cape(), None);
        assert_eq!(CosmeticsPrefs { enabled: false, ..prefs(&whole) }.drawn_cape(), None);
        assert_eq!(CosmeticsPrefs { show_mine: false, ..prefs(&whole) }.drawn_cape(), None);
        assert!(wanted(Path::new("nowhere"), &prefs(&whole), false));
    }
}
