use std::path::{Path, PathBuf};
use std::time::Duration;

use rand::RngCore;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::launcher::account_store::{self, StoredAccount, PROVIDER_ELY};
use crate::launcher::{launcher_log, paths};

const AUTH_URL: &str = "https://authserver.ely.by/auth";
const INJECTOR_VERSION: &str = "1.2.8";
const INJECTOR_SHA256: &str = "9c7f4343e6c82034958ffb48c14a2cb0c85928be7283103ce17da00c6d5a7b10";
const INJECTOR_URLS: &[&str] = &[
    "https://github.com/yushijinhun/authlib-injector/releases/download/v1.2.8/authlib-injector-1.2.8.jar",
    "https://authlib-injector.yushi.moe/artifact/56/authlib-injector-1.2.8.jar",
];
pub const TWO_FACTOR_REQUIRED: &str = "ELY_TWO_FACTOR";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ElyAccount {
    pub uuid: String,
    pub name: String,
}

pub struct PlayableEly {
    pub uuid_hyphens: String,
    pub name: String,
    pub token: String,
    pub agent: Option<String>,
}

fn http() -> Result<reqwest::Client, String> {
    crate::launcher::net::client_builder_as(crate::launcher::net::Service::Ely, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

fn random_hex() -> String {
    let mut b = [0u8; 16];
    rand::thread_rng().fill_bytes(&mut b);
    b.iter().map(|x| format!("{x:02x}")).collect()
}

fn hyphenate(hex: &str) -> String {
    let hex = hex.replace('-', "");
    if hex.len() != 32 {
        return hex;
    }
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

async fn post(client: &reqwest::Client, path: &str, body: Value) -> Result<(u16, Value), String> {
    let resp = client
        .post(format!("{AUTH_URL}/{path}"))
        .json(&body)
        .send()
        .await
        .map_err(|_| "Ely.by недоступен — проверь интернет.".to_string())?;
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap_or_default();
    let value = if text.trim().is_empty() { Value::Null } else { serde_json::from_str(&text).unwrap_or(Value::Null) };
    Ok((status, value))
}

fn error_text(v: &Value) -> String {
    v["errorMessage"].as_str().unwrap_or("Ely.by отказал во входе").to_string()
}

fn store_from(v: &Value, client_token: &str) -> Result<StoredAccount, String> {
    let token = v["accessToken"].as_str().filter(|s| !s.is_empty()).ok_or("Ely.by не выдал токен")?;
    let profile = &v["selectedProfile"];
    let uuid = profile["id"].as_str().filter(|s| !s.is_empty()).ok_or("У аккаунта Ely.by нет персонажа")?;
    let name = profile["name"].as_str().unwrap_or_default();
    Ok(StoredAccount {
        uuid: uuid.replace('-', ""),
        name: name.to_string(),
        minecraft_token: token.to_string(),
        minecraft_expires_at: 0,
        refresh_token: String::new(),
        provider: PROVIDER_ELY.into(),
        client_token: client_token.to_string(),
        msa_client_id: String::new(),
    })
}

pub async fn login(username: &str, password: &str, totp: Option<&str>) -> Result<ElyAccount, String> {
    let username = username.trim();
    if username.is_empty() || password.is_empty() {
        return Err("Введи ник или почту и пароль от Ely.by".into());
    }
    let secret = match totp.map(str::trim).filter(|c| !c.is_empty()) {
        Some(code) => format!("{password}:{code}"),
        None => password.to_string(),
    };
    let client_token = random_hex();
    let client = http()?;
    let (status, body) = post(
        &client,
        "authenticate",
        json!({
            "username": username,
            "password": secret,
            "clientToken": client_token,
            "requestUser": true,
            "agent": { "name": "Minecraft", "version": 1 }
        }),
    )
    .await?;
    if status != 200 {
        let msg = error_text(&body);
        if msg.to_lowercase().contains("two factor") {
            return Err(TWO_FACTOR_REQUIRED.into());
        }
        if msg.to_lowercase().contains("invalid credentials") {
            return Err(if totp.is_some() { "Неверный пароль или код.".into() } else { "Неверный ник, почта или пароль.".into() });
        }
        return Err(msg);
    }
    let stored = store_from(&body, &client_token)?;
    let dto = ElyAccount { uuid: stored.uuid.clone(), name: stored.name.clone() };
    account_store::upsert(stored)?;
    Ok(dto)
}

pub async fn ensure_playable(stored: StoredAccount) -> Result<PlayableEly, String> {
    let client = http()?;
    let answer = post(
        &client,
        "refresh",
        json!({ "accessToken": stored.minecraft_token, "clientToken": stored.client_token, "requestUser": false }),
    )
    .await;
    let (status, body) = match answer {
        Ok((status, body)) if status < 500 => (status, body),
        Err(e) if stored.name.is_empty() => return Err(e),
        _ => {
            return Ok(PlayableEly { uuid_hyphens: hyphenate(&stored.uuid), name: stored.name, token: stored.minecraft_token, agent: None });
        }
    };
    if status != 200 {
        return Err(format!("Вход в Ely.by устарел — войди заново. ({})", error_text(&body)));
    }
    let mut fresh = store_from(&body, &stored.client_token)?;
    if fresh.name.is_empty() {
        fresh.name = stored.name.clone();
    }
    account_store::upsert(fresh.clone())?;
    let agent = ensure_injector().await?;
    Ok(PlayableEly {
        uuid_hyphens: hyphenate(&fresh.uuid),
        name: fresh.name,
        token: fresh.minecraft_token,
        agent: Some(format!("-javaagent:{}=ely.by", paths::path_for_display(agent.as_path()))),
    })
}

pub async fn signout(stored: &StoredAccount) {
    if let Ok(client) = http() {
        let _ = post(
            &client,
            "invalidate",
            json!({ "accessToken": stored.minecraft_token, "clientToken": stored.client_token }),
        )
        .await;
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

fn helper_path(root: &Path) -> PathBuf {
    root.join("ely-by").join(format!("ely-by-{INJECTOR_VERSION}.jar"))
}

fn helper_note() -> String {
    format!(
        "Что это за файл\n\n\
        ely-by-{INJECTOR_VERSION}.jar положил сюда BM Launcher. Он нужен только для аккаунтов Ely.by:\n\
        с ним Майнкрафт проверяет вход и берёт скины на Ely.by, а не у Mojang.\n\n\
        Это открытая программа authlib-injector {INJECTOR_VERSION}, мы её не меняли, только назвали понятнее.\n\
        Откуда скачан: {url}\n\
        SHA-256: {INJECTOR_SHA256}\n\n\
        Если удалить, лаунчер скачает его снова, когда ты запустишь игру с аккаунтом Ely.by.\n\n\
        ----------------------------------------\n\n\
        What is this file\n\n\
        ely-by-{INJECTOR_VERSION}.jar was put here by BM Launcher. It is only used for Ely.by accounts:\n\
        it makes Minecraft check the login and load skins from Ely.by instead of Mojang.\n\n\
        This is the open-source program authlib-injector {INJECTOR_VERSION}. We did not change it, only gave it a clearer name.\n\
        Downloaded from: {url}\n\
        SHA-256: {INJECTOR_SHA256}\n\n\
        If you delete it, the launcher downloads it again when you start the game with an Ely.by account.\n",
        url = INJECTOR_URLS[0]
    )
    .replace('\n', "\r\n")
}

fn leave_note(helper: &Path) {
    let note = helper.with_file_name("readme.txt");
    let text = helper_note();
    if std::fs::read_to_string(&note).ok().as_deref() != Some(text.as_str()) {
        let _ = std::fs::write(&note, text);
    }
}

fn adopt_old_helper(root: &Path) {
    let old_dir = root.join("authlib-injector");
    let old = old_dir.join(format!("authlib-injector-{INJECTOR_VERSION}.jar"));
    let path = helper_path(root);
    if old.is_file() {
        let moved = if path.exists() {
            std::fs::remove_file(&old)
        } else {
            path.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|()| std::fs::rename(&old, &path))
        };
        if moved.is_err() {
            return;
        }
    }
    let _ = std::fs::remove_dir(&old_dir);
    if path.is_file() {
        leave_note(&path);
    }
}

pub fn rename_old_helper() {
    if let Ok(root) = paths::launcher_dir() {
        adopt_old_helper(&root);
    }
}

async fn ensure_injector() -> Result<PathBuf, String> {
    let path = helper_path(&paths::launcher_dir()?);
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    if let Ok(bytes) = std::fs::read(&path) {
        if sha256_hex(&bytes) == INJECTOR_SHA256 {
            leave_note(&path);
            return Ok(path);
        }
    }
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Ely)?
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(|e| e.to_string())?;
    for url in INJECTOR_URLS {
        let Ok(resp) = client.get(*url).send().await else { continue };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(bytes) = resp.bytes().await else { continue };
        if sha256_hex(&bytes) != INJECTOR_SHA256 {
            continue;
        }
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &path).map_err(|e| e.to_string())?;
        leave_note(&path);
        return Ok(path);
    }
    launcher_log::append_line(&format!("Ely.by: не скачался файл для входа ({})", INJECTOR_URLS.join(", ")));
    Err("Не удалось скачать файл".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn old_helper_moves_to_the_clear_name_and_foreign_files_stay() {
        let root = std::env::temp_dir().join(format!("bm-ely-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let old_dir = root.join("authlib-injector");
        let old = old_dir.join("authlib-injector-1.2.8.jar");
        std::fs::create_dir_all(&old_dir).unwrap();
        std::fs::write(&old, b"jar").unwrap();
        adopt_old_helper(&root);
        assert_eq!(std::fs::read(helper_path(&root)).unwrap(), b"jar");
        assert!(!old_dir.exists());
        let note = std::fs::read_to_string(root.join("ely-by").join("readme.txt")).unwrap();
        assert!(note.contains(INJECTOR_URLS[0]) && note.contains(INJECTOR_SHA256));
        println!("{note}");

        std::fs::create_dir_all(&old_dir).unwrap();
        std::fs::write(&old, b"old").unwrap();
        std::fs::write(old_dir.join("mine.txt"), b"x").unwrap();
        adopt_old_helper(&root);
        assert!(!old.exists());
        assert!(old_dir.join("mine.txt").exists());
        assert_eq!(std::fs::read(helper_path(&root)).unwrap(), b"jar");
        let _ = std::fs::remove_dir_all(&root);
    }
}
