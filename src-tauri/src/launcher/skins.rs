use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha1::{Digest, Sha1};

use crate::launcher::net::{self, Service};
use crate::launcher::{msa, paths};

const PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const SKINS_URL: &str = "https://api.minecraftservices.com/minecraft/profile/skins";
const ACTIVE_SKIN_URL: &str = "https://api.minecraftservices.com/minecraft/profile/skins/active";
const ACTIVE_CAPE_URL: &str = "https://api.minecraftservices.com/minecraft/profile/capes/active";
const SESSION_URL: &str = "https://sessionserver.mojang.com/session/minecraft/profile";
const FACE_TTL: Duration = Duration::from_secs(24 * 60 * 60);
const MAX_PNG_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavedSkinMeta {
    id: String,
    name: String,
    variant: String,
    #[serde(default)]
    created: i64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkinsIndex {
    #[serde(default)]
    skins: Vec<SavedSkinMeta>,
    #[serde(default)]
    applied: HashMap<String, String>,
    #[serde(default)]
    local_selected: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSkinDto {
    pub id: String,
    pub name: String,
    pub variant: String,
    pub data_url: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CapeDto {
    pub id: String,
    pub alias: String,
    pub data_url: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProfileDto {
    pub name: String,
    pub skin_key: Option<String>,
    pub skin_variant: String,
    pub skin_data_url: Option<String>,
    pub capes: Vec<CapeDto>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkinsStateDto {
    pub saved: Vec<SavedSkinDto>,
    pub local_selected: Option<String>,
}

fn skins_dir() -> Result<PathBuf, String> {
    let d = paths::launcher_dir()?.join("skins");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

fn cache_dir() -> Result<PathBuf, String> {
    let d = skins_dir()?.join("cache");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}

const PROFILE_TTL: Duration = Duration::from_secs(600);

static PROFILES: Mutex<Option<HashMap<String, (Instant, Value)>>> = Mutex::new(None);

fn profile_file(uuid: &str) -> Option<PathBuf> {
    if uuid.is_empty() || !uuid.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        return None;
    }
    cache_dir().ok().map(|d| d.join(format!("profile-{uuid}.json")))
}

fn remember_profile(uuid: &str, profile: &Value) {
    if let Ok(mut m) = PROFILES.lock() {
        m.get_or_insert_with(HashMap::new).insert(uuid.to_string(), (Instant::now(), profile.clone()));
    }
    if let Some(p) = profile_file(uuid) {
        let at = chrono::Utc::now().timestamp();
        let _ = std::fs::write(p, json!({ "at": at, "profile": profile }).to_string());
    }
}

fn cached_profile(uuid: &str, max_age: Option<Duration>) -> Option<Value> {
    let fits = |age: Duration| max_age.map_or(true, |m| age < m);
    if let Ok(m) = PROFILES.lock() {
        if let Some((at, v)) = m.as_ref().and_then(|m| m.get(uuid)) {
            if fits(at.elapsed()) {
                return Some(v.clone());
            }
        }
    }
    let raw = std::fs::read_to_string(profile_file(uuid)?).ok()?;
    let saved: Value = serde_json::from_str(&raw).ok()?;
    let at = saved.get("at")?.as_i64()?;
    let age = Duration::from_secs((chrono::Utc::now().timestamp() - at).max(0) as u64);
    if !fits(age) {
        return None;
    }
    let profile = saved.get("profile")?.clone();
    if let Ok(mut m) = PROFILES.lock() {
        let when = Instant::now().checked_sub(age).unwrap_or_else(Instant::now);
        m.get_or_insert_with(HashMap::new).insert(uuid.to_string(), (when, profile.clone()));
    }
    Some(profile)
}

fn index_path() -> Result<PathBuf, String> {
    Ok(skins_dir()?.join("skins.json"))
}

fn load_index() -> SkinsIndex {
    index_path()
        .ok()
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}

fn save_index(index: &SkinsIndex) -> Result<(), String> {
    let bytes = serde_json::to_vec_pretty(index).map_err(|e| e.to_string())?;
    let path = index_path()?;
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, bytes).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &path).map_err(|e| e.to_string())
}

fn skin_file(id: &str) -> Result<PathBuf, String> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric()) {
        return Err("Неверный скин".into());
    }
    Ok(skins_dir()?.join(format!("{id}.png")))
}

pub(crate) fn data_url(bytes: &[u8]) -> String {
    format!("data:image/png;base64,{}", STANDARD.encode(bytes))
}

fn normalize_variant(v: &str) -> String {
    if v.eq_ignore_ascii_case("slim") {
        "slim".into()
    } else {
        "classic".into()
    }
}

pub(crate) fn png_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[0..8] != b"\x89PNG\r\n\x1a\n" || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

fn decode_skin_png(png_base64: &str) -> Result<Vec<u8>, String> {
    let raw = png_base64.split_once("base64,").map(|(_, b)| b).unwrap_or(png_base64);
    let bytes = STANDARD.decode(raw.trim()).map_err(|_| "Файл не похож на картинку PNG".to_string())?;
    if bytes.len() > MAX_PNG_BYTES {
        return Err("Файл скина слишком большой".into());
    }
    match png_size(&bytes) {
        Some((64, 64)) | Some((64, 32)) => Ok(bytes),
        Some((w, h)) => Err(format!("Скин должен быть 64×64 или 64×32, а этот {w}×{h}")),
        None => Err("Файл не похож на картинку PNG".into()),
    }
}

fn new_id(bytes: &[u8]) -> String {
    let mut h = Sha1::new();
    h.update(bytes);
    h.update(chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0).to_le_bytes());
    let hex: String = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    hex[..16].to_string()
}

fn http() -> Result<reqwest::Client, String> {
    crate::launcher::net::client_builder_as(crate::launcher::net::Service::Microsoft, "BMLauncher")?
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

fn texture_key(url: &str) -> String {
    url.rsplit('/').next().unwrap_or(url).to_string()
}

pub fn kept_skin(uuid: &str) -> Option<(Vec<u8>, bool)> {
    let bare = uuid.replace('-', "");
    let profile = cached_profile(&bare, None).or_else(|| cached_profile(uuid, None))?;
    let (url, variant) = active_skin(&profile)?;
    let key = texture_key(&url);
    if key.is_empty() || !key.chars().all(|c| c.is_ascii_alphanumeric()) {
        return None;
    }
    let bytes = std::fs::read(cache_dir().ok()?.join(format!("{key}.png"))).ok()?;
    png_size(&bytes)?;
    Some((bytes, variant == "slim"))
}

pub async fn renew_skin(uuid: &str, name: &str, ely: bool, token: &str) -> Result<(), String> {
    if ely {
        return skins_ely(name.to_string()).await.map(|_| ());
    }
    let client = http()?;
    let profile = read_profile(&client, token).await?;
    if let Some((url, _)) = active_skin(&profile) {
        texture_bytes(&client, &url).await?;
    }
    remember_profile(&uuid.replace('-', ""), &profile);
    Ok(())
}

async fn texture_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>, String> {
    let key = texture_key(url);
    let safe = !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric());
    let cached = if safe { Some(cache_dir()?.join(format!("{key}.png"))) } else { None };
    if let Some(p) = &cached {
        if let Ok(b) = std::fs::read(p) {
            return Ok(b);
        }
    }
    let url = url.replacen("http://", "https://", 1);
    let resp = client.get(&url).send().await.map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Текстура не скачалась ({})", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|e| e.to_string())?.to_vec();
    if let Some(p) = cached {
        let _ = std::fs::write(p, &bytes);
    }
    Ok(bytes)
}

fn api_error(status: reqwest::StatusCode, body: &str) -> String {
    if status.as_u16() == 429 {
        return "Mojang просит подождать немного — слишком много смен подряд".into();
    }
    if status.as_u16() == 401 {
        return "Вход устарел, войди в аккаунт заново".into();
    }
    let msg = serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|v| v.get("errorMessage").or_else(|| v.get("error")).and_then(|m| m.as_str()).map(String::from));
    match msg {
        Some(m) if !m.is_empty() => format!("Mojang: {m}"),
        _ => format!("Mojang ответил ошибкой ({status})"),
    }
}

async fn read_profile(client: &reqwest::Client, token: &str) -> Result<Value, String> {
    let resp = client.get(PROFILE_URL).bearer_auth(token).send().await.map_err(|e| e.to_string())?;
    let status = resp.status();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(api_error(status, &body));
    }
    serde_json::from_str(&body).map_err(|e| e.to_string())
}

fn active_skin(profile: &Value) -> Option<(String, String)> {
    let skins = profile.get("skins")?.as_array()?;
    let s = skins
        .iter()
        .find(|s| s.get("state").and_then(|v| v.as_str()) == Some("ACTIVE"))
        .or_else(|| skins.first())?;
    let url = s.get("url")?.as_str()?.to_string();
    let variant = normalize_variant(s.get("variant").and_then(|v| v.as_str()).unwrap_or("classic"));
    Some((url, variant))
}

fn session_skin(profile: &Value) -> Option<String> {
    let raw = profile
        .get("properties")?
        .as_array()?
        .iter()
        .find(|p| p.get("name").and_then(|v| v.as_str()) == Some("textures"))?
        .get("value")?
        .as_str()?;
    let textures: Value = serde_json::from_slice(&STANDARD.decode(raw.trim()).ok()?).ok()?;
    textures.get("textures")?.get("SKIN")?.get("url")?.as_str().map(String::from)
}

fn session_id(uuid: &str) -> Option<String> {
    let id: String = uuid.chars().filter(|c| *c != '-').collect::<String>().to_ascii_lowercase();
    (id.len() == 32 && id.chars().all(|c| c.is_ascii_hexdigit())).then_some(id)
}

fn face_file(id: &str) -> Option<PathBuf> {
    cache_dir().ok().map(|d| d.join(format!("face-{id}.json")))
}

fn remember_face(id: &str, url: &str) {
    if let Some(p) = face_file(id) {
        let at = chrono::Utc::now().timestamp();
        let _ = std::fs::write(p, json!({ "at": at, "url": url }).to_string());
    }
}

fn cached_face(id: &str, max_age: Option<Duration>) -> Option<String> {
    let raw = std::fs::read_to_string(face_file(id)?).ok()?;
    let saved: Value = serde_json::from_str(&raw).ok()?;
    let at = saved.get("at")?.as_i64()?;
    let age = Duration::from_secs((chrono::Utc::now().timestamp() - at).max(0) as u64);
    if max_age.is_some_and(|m| age >= m) {
        return None;
    }
    saved.get("url")?.as_str().map(String::from)
}

async fn session_skin_url(client: &reqwest::Client, id: &str) -> Result<String, String> {
    let resp = client.get(format!("{SESSION_URL}/{id}")).send().await.map_err(|e| e.to_string())?;
    let status = resp.status();
    if status.as_u16() == 204 || status.as_u16() == 404 {
        return Ok(String::new());
    }
    if !status.is_success() {
        return Err(format!("Mojang ответил ошибкой ({status})"));
    }
    let body = resp.text().await.map_err(|e| e.to_string())?;
    let profile: Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    Ok(session_skin(&profile).unwrap_or_default())
}

#[tauri::command]
pub async fn skins_face(uuid: String) -> Result<Option<String>, String> {
    let uuid = uuid.trim().to_string();
    let client = http()?;
    if let Some((url, _)) = cached_profile(&uuid, None).as_ref().and_then(active_skin) {
        if let Ok(bytes) = texture_bytes(&client, &url).await {
            return Ok(Some(data_url(&bytes)));
        }
    }
    let Some(id) = session_id(&uuid) else { return Ok(None) };
    let url = match cached_face(&id, Some(FACE_TTL)) {
        Some(url) => url,
        None => match session_skin_url(&client, &id).await {
            Ok(url) => {
                remember_face(&id, &url);
                url
            }
            Err(e) => cached_face(&id, None).ok_or(e)?,
        },
    };
    if url.is_empty() {
        return Ok(None);
    }
    Ok(Some(data_url(&texture_bytes(&client, &url).await?)))
}

async fn profile_dto(client: &reqwest::Client, profile: &Value) -> Result<ProfileDto, String> {
    let name = profile.get("name").and_then(|v| v.as_str()).unwrap_or_default().to_string();
    let mut capes = Vec::new();
    for c in profile.get("capes").and_then(|v| v.as_array()).cloned().unwrap_or_default() {
        let (Some(id), Some(url)) = (c.get("id").and_then(|v| v.as_str()), c.get("url").and_then(|v| v.as_str())) else {
            continue;
        };
        let Ok(bytes) = texture_bytes(client, url).await else { continue };
        capes.push(CapeDto {
            id: id.to_string(),
            alias: c.get("alias").and_then(|v| v.as_str()).unwrap_or("").to_string(),
            data_url: data_url(&bytes),
            active: c.get("state").and_then(|v| v.as_str()) == Some("ACTIVE"),
        });
    }
    let mut skin_key = None;
    let mut skin_data_url = None;
    let mut skin_variant = "classic".to_string();
    if let Some((url, variant)) = active_skin(profile) {
        skin_variant = variant;
        let key = texture_key(&url);
        let index = load_index();
        skin_key = index.applied.iter().find(|(_, v)| **v == key).map(|(k, _)| k.clone());
        if let Ok(bytes) = texture_bytes(client, &url).await {
            skin_data_url = Some(data_url(&bytes));
        }
    }
    Ok(ProfileDto { name, skin_key, skin_variant, skin_data_url, capes })
}

fn multipart_body(boundary: &str, variant: &str, png: &[u8]) -> Vec<u8> {
    let mut body = Vec::with_capacity(png.len() + 512);
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{variant}\r\n").as_bytes(),
    );
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    body
}

async fn send_checked(req: reqwest::RequestBuilder) -> Result<Value, String> {
    let resp = req.send().await.map_err(|e| e.to_string())?;
    let status = resp.status();
    let body = resp.text().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        return Err(api_error(status, &body));
    }
    Ok(serde_json::from_str(&body).unwrap_or(Value::Null))
}

fn saved_dto(meta: &SavedSkinMeta) -> Option<SavedSkinDto> {
    let bytes = std::fs::read(skin_file(&meta.id).ok()?).ok()?;
    Some(SavedSkinDto {
        id: meta.id.clone(),
        name: meta.name.clone(),
        variant: meta.variant.clone(),
        data_url: data_url(&bytes),
    })
}

fn store_png(name: &str, variant: &str, bytes: &[u8]) -> Result<SavedSkinMeta, String> {
    let meta = SavedSkinMeta {
        id: new_id(bytes),
        name: name.trim().chars().take(40).collect(),
        variant: normalize_variant(variant),
        created: chrono::Utc::now().timestamp(),
    };
    std::fs::write(skin_file(&meta.id)?, bytes).map_err(|e| e.to_string())?;
    Ok(meta)
}

#[tauri::command]
pub fn skins_open_folder() -> Result<(), String> {
    let dir = skins_dir()?;
    crate::launcher::shell_open::reveal_path(dir.as_path())
}

#[tauri::command]
pub fn skins_state() -> SkinsStateDto {
    let index = load_index();
    SkinsStateDto {
        saved: index.skins.iter().filter_map(saved_dto).collect(),
        local_selected: index.local_selected,
    }
}

#[tauri::command]
pub async fn skins_to_file(png_base64: String, name: String) -> Result<String, String> {
    let bytes = decode_skin_png(&png_base64)?;
    tauri::async_runtime::spawn_blocking(move || crate::launcher::pictures::keep(&bytes, "skin", &name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub fn skins_add(png_base64: String, name: String, variant: String) -> Result<SavedSkinDto, String> {
    let bytes = decode_skin_png(&png_base64)?;
    let mut index = load_index();
    let meta = store_png(&name, &variant, &bytes)?;
    index.skins.insert(0, meta.clone());
    save_index(&index)?;
    saved_dto(&meta).ok_or_else(|| "Скин не сохранился".into())
}

#[tauri::command]
pub fn skins_update(
    id: String,
    variant: String,
    name: Option<String>,
    png_base64: Option<String>,
) -> Result<SavedSkinDto, String> {
    let mut index = load_index();
    let pos = index.skins.iter().position(|s| s.id == id).ok_or("Скин не найден")?;
    if let Some(b64) = png_base64.filter(|s| !s.is_empty()) {
        let bytes = decode_skin_png(&b64)?;
        std::fs::write(skin_file(&id)?, &bytes).map_err(|e| e.to_string())?;
        index.applied.remove(&format!("saved:{id}"));
    }
    let meta = &mut index.skins[pos];
    meta.variant = normalize_variant(&variant);
    if let Some(n) = name.map(|n| n.trim().chars().take(40).collect::<String>()).filter(|n| !n.is_empty()) {
        meta.name = n;
    }
    let meta = meta.clone();
    save_index(&index)?;
    saved_dto(&meta).ok_or_else(|| "Скин не сохранился".into())
}

#[tauri::command]
pub fn skins_remove(id: String) -> Result<(), String> {
    let mut index = load_index();
    index.skins.retain(|s| s.id != id);
    let key = format!("saved:{id}");
    index.applied.remove(&key);
    if index.local_selected.as_deref() == Some(key.as_str()) {
        index.local_selected = None;
    }
    save_index(&index)?;
    let _ = std::fs::remove_file(skin_file(&id)?);
    Ok(())
}

#[tauri::command]
pub fn skins_select_local(key: Option<String>) -> Result<(), String> {
    let mut index = load_index();
    index.local_selected = key;
    save_index(&index)
}

#[tauri::command]
pub async fn skins_profile(uuid: String, fresh: Option<bool>) -> Result<ProfileDto, String> {
    let uuid = uuid.trim().to_string();
    let client = http()?;
    if !fresh.unwrap_or(false) {
        if let Some(cached) = cached_profile(&uuid, Some(PROFILE_TTL)) {
            return profile_dto(&client, &cached).await;
        }
    }
    let fetched = match msa::ensure_playable(&uuid).await {
        Ok(account) => read_profile(&client, &account.token).await.map(|p| (account, p)),
        Err(e) => Err(e),
    };
    let (account, profile) = match fetched {
        Ok(v) => v,
        Err(e) => {
            return match cached_profile(&uuid, None) {
                Some(stale) => profile_dto(&client, &stale).await,
                None => Err(e),
            };
        }
    };
    remember_profile(&uuid, &profile);
    let mut dto = profile_dto(&client, &profile).await?;
    if dto.skin_key.is_none() {
        if let (Some((url, variant)), Some(_)) = (active_skin(&profile), dto.skin_data_url.as_ref()) {
            if let Ok(bytes) = texture_bytes(&client, &url).await {
                let mut index = load_index();
                let meta = store_png(&account.name, &variant, &bytes)?;
                let key = format!("saved:{}", meta.id);
                index.skins.insert(0, meta);
                index.applied.insert(key.clone(), texture_key(&url));
                save_index(&index)?;
                dto.skin_key = Some(key);
            }
        }
    }
    Ok(dto)
}

#[tauri::command]
pub async fn skins_apply(
    uuid: String,
    key: String,
    png_base64: Option<String>,
    variant: String,
    cape_id: Option<String>,
    change_cape: bool,
) -> Result<ProfileDto, String> {
    let picture = png_base64.as_deref().map(decode_skin_png).transpose()?;
    let variant = normalize_variant(&variant);
    let account = msa::ensure_playable(uuid.trim()).await?;
    let client = http()?;
    let current = read_profile(&client, &account.token).await?;
    let index = load_index();
    let same_skin = match (active_skin(&current), index.applied.get(&key)) {
        (Some((url, v)), Some(applied)) => texture_key(&url) == *applied && v == variant,
        _ => false,
    };
    let mut profile = current;
    if let Some(bytes) = picture.filter(|_| !same_skin) {
        let boundary = format!("----blau{}", new_id(&bytes));
        profile = send_checked(
            client
                .post(SKINS_URL)
                .bearer_auth(&account.token)
                .header("Content-Type", format!("multipart/form-data; boundary={boundary}"))
                .body(multipart_body(&boundary, &variant, &bytes)),
        )
        .await?;
        if profile.get("skins").is_none() {
            profile = read_profile(&client, &account.token).await?;
        }
        if let Some((url, _)) = active_skin(&profile) {
            let mut index = load_index();
            let tk = texture_key(&url);
            if let Ok(dir) = cache_dir() {
                let _ = std::fs::write(dir.join(format!("{tk}.png")), &bytes);
            }
            index.applied.retain(|_, v| *v != tk);
            index.applied.insert(key.clone(), tk);
            save_index(&index)?;
        }
    }
    if change_cape {
        let active_cape = profile
            .get("capes")
            .and_then(|v| v.as_array())
            .and_then(|a| a.iter().find(|c| c.get("state").and_then(|s| s.as_str()) == Some("ACTIVE")))
            .and_then(|c| c.get("id").and_then(|v| v.as_str()))
            .map(String::from);
        let wanted = cape_id.filter(|c| !c.is_empty());
        if wanted != active_cape {
            let req = match &wanted {
                Some(id) => client.put(ACTIVE_CAPE_URL).bearer_auth(&account.token).json(&json!({ "capeId": id })),
                None => client.delete(ACTIVE_CAPE_URL).bearer_auth(&account.token),
            };
            send_checked(req).await?;
        }
        profile = read_profile(&client, &account.token).await?;
    }
    remember_profile(uuid.trim(), &profile);
    profile_dto(&client, &profile).await
}

#[tauri::command]
pub async fn skins_reset(uuid: String) -> Result<ProfileDto, String> {
    let account = msa::ensure_playable(uuid.trim()).await?;
    let client = http()?;
    send_checked(client.delete(ACTIVE_SKIN_URL).bearer_auth(&account.token)).await?;
    let profile = read_profile(&client, &account.token).await?;
    remember_profile(uuid.trim(), &profile);
    profile_dto(&client, &profile).await
}

fn ely_cache() -> &'static std::sync::Mutex<HashMap<String, (std::time::Instant, ProfileDto)>> {
    static CACHE: std::sync::OnceLock<std::sync::Mutex<HashMap<String, (std::time::Instant, ProfileDto)>>> =
        std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(HashMap::new()))
}

fn ely_textures(status: u16, body: &str) -> Result<Value, String> {
    match status {
        200 => serde_json::from_str::<Value>(body).ok().filter(|v| v.is_object() || v.as_array().is_some_and(Vec::is_empty)).ok_or_else(|| "Ely.by ответил непонятно".into()),
        204 | 404 => Ok(Value::Null),
        _ => Err(format!("Ely.by ответил ошибкой ({status})")),
    }
}

async fn ely_png(client: &reqwest::Client, url: &str) -> Result<Option<Vec<u8>>, String> {
    let ok_host = url.starts_with("http://ely.by/")
        || url.starts_with("https://ely.by/")
        || url.starts_with("http://skinsystem.ely.by/")
        || url.starts_with("https://skinsystem.ely.by/")
        || url.starts_with("http://textures.minecraft.net/")
        || url.starts_with("https://textures.minecraft.net/");
    if !ok_host {
        return Ok(None);
    }
    let resp = client.get(url).send().await.map_err(|_| "Ely.by недоступен".to_string())?;
    if !resp.status().is_success() {
        return Err(format!("Текстура Ely.by не скачалась ({})", resp.status()));
    }
    let bytes = resp.bytes().await.map_err(|_| "Ely.by недоступен".to_string())?;
    if bytes.len() < 2 * 1024 * 1024 && bytes.starts_with(b"\x89PNG") {
        Ok(Some(bytes.to_vec()))
    } else {
        Err("Ely.by прислал не картинку".into())
    }
}

fn ely_files(dir: &Path, name: &str) -> Option<[PathBuf; 2]> {
    let key = name.to_lowercase();
    let safe = !key.is_empty() && key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_');
    safe.then(|| ["classic", "slim"].map(|variant| dir.join(format!("ely-{key}-{variant}.png"))))
}

fn keep_ely_skin(dir: &Path, name: &str, skin: Option<&[u8]>, slim: bool) {
    let Some(files) = ely_files(dir, name) else { return };
    let kept = skin.map(|bytes| (&files[usize::from(slim)], bytes));
    if let Some((file, bytes)) = kept {
        if std::fs::write(file, bytes).is_err() {
            return;
        }
    }
    for file in files.iter().filter(|file| kept.is_none_or(|(own, _)| own != *file)) {
        let _ = std::fs::remove_file(file);
    }
}

fn kept_ely_skin_in(dir: &Path, name: &str) -> Option<(Vec<u8>, bool)> {
    let files = ely_files(dir, name)?;
    files.iter().enumerate().find_map(|(at, file)| std::fs::read(file).ok().filter(|b| png_size(b).is_some()).map(|b| (b, at == 1)))
}

pub fn kept_ely_skin(name: &str) -> Option<(Vec<u8>, bool)> {
    kept_ely_skin_in(&cache_dir().ok()?, name)
}

#[tauri::command]
pub async fn skins_ely(name: String) -> Result<ProfileDto, String> {
    let name = name.trim().to_string();
    if name.is_empty() || name.len() > 32 || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return Err("Некорректный ник".into());
    }
    let key = name.to_lowercase();
    if let Some((at, dto)) = ely_cache().lock().ok().and_then(|c| c.get(&key).cloned()) {
        if at.elapsed() < std::time::Duration::from_secs(300) {
            return Ok(dto);
        }
    }
    let client = net::client_builder_as(Service::Ely, "BMLauncher")?
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(format!("http://skinsystem.ely.by/textures/{name}"))
        .send()
        .await
        .map_err(|_| "Ely.by недоступен".to_string())?;
    let status = resp.status().as_u16();
    let textures = ely_textures(status, &resp.text().await.map_err(|_| "Ely.by недоступен".to_string())?)?;
    let skin_url = textures["SKIN"]["url"].as_str().unwrap_or_default().to_string();
    let variant = if textures["SKIN"]["metadata"]["model"].as_str() == Some("slim") { "slim" } else { "classic" };
    let skin = if skin_url.is_empty() { None } else { ely_png(&client, &skin_url).await? };
    if let Ok(dir) = cache_dir() {
        keep_ely_skin(&dir, &name, skin.as_deref(), variant == "slim");
    }
    let cape_url = textures["CAPE"]["url"].as_str().unwrap_or_default().to_string();
    let cape = if cape_url.is_empty() { None } else { ely_png(&client, &cape_url).await.unwrap_or_default() };
    let dto = ProfileDto {
        name: name.clone(),
        skin_key: None,
        skin_variant: variant.into(),
        skin_data_url: skin.as_deref().map(data_url),
        capes: cape
            .as_deref()
            .map(|b| vec![CapeDto { id: "ely".into(), alias: "Ely.by".into(), data_url: data_url(b), active: true }])
            .unwrap_or_default(),
    };
    if let Ok(mut c) = ely_cache().lock() {
        c.insert(key, (std::time::Instant::now(), dto.clone()));
    }
    Ok(dto)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ely_skin_stays_on_disk_for_a_day_without_network() {
        let dir = std::env::temp_dir().join(format!("bm-ely-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = include_bytes!("../../../static/skins/slim/claw.png");
        assert!(kept_ely_skin_in(&dir, "Vasya").is_none());
        keep_ely_skin(&dir, "Vasya", Some(png), true);
        assert_eq!(kept_ely_skin_in(&dir, "vasya"), Some((png.to_vec(), true)));
        keep_ely_skin(&dir, "Vasya", Some(png), false);
        assert_eq!(kept_ely_skin_in(&dir, "Vasya"), Some((png.to_vec(), false)));
        keep_ely_skin(&dir, "Vasya", None, false);
        assert!(kept_ely_skin_in(&dir, "Vasya").is_none());
        assert!(kept_ely_skin_in(&dir, "../evil").is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn session_skin_reads_textures_property() {
        let textures = json!({ "textures": { "SKIN": { "url": "http://textures.minecraft.net/texture/abc123" } } });
        let value = STANDARD.encode(textures.to_string());
        let profile = json!({ "id": "x", "properties": [{ "name": "textures", "value": value }] });
        assert_eq!(session_skin(&profile).as_deref(), Some("http://textures.minecraft.net/texture/abc123"));
        assert_eq!(session_skin(&json!({ "properties": [] })), None);
    }

    #[test]
    fn ely_trouble_is_not_a_missing_skin() {
        assert_eq!(ely_textures(204, "").unwrap(), Value::Null);
        assert_eq!(ely_textures(200, r#"{"SKIN":{"url":"http://ely.by/x.png"}}"#).unwrap()["SKIN"]["url"], "http://ely.by/x.png");
        assert!(ely_textures(200, "<html>").is_err());
        for status in [403, 429, 500, 502, 503] {
            assert!(ely_textures(status, "").is_err(), "{status}");
        }
    }

    #[test]
    fn session_id_accepts_both_uuid_forms() {
        assert_eq!(session_id("069A79F4-44E9-4726-A5BE-FCA90E38AAF5").as_deref(), Some("069a79f444e94726a5befca90e38aaf5"));
        assert_eq!(session_id("069a79f444e94726a5befca90e38aaf5").as_deref(), Some("069a79f444e94726a5befca90e38aaf5"));
        assert_eq!(session_id("../evil"), None);
    }
}
