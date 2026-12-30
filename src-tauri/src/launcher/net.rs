use serde::{Deserialize, Serialize};

use crate::launcher::home;

mod route;

pub use route::{proxy_state, watch as watch_proxy};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProxyPrefs {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub host: String,
    #[serde(default)]
    pub port: u16,
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub password: String,
    #[serde(default)]
    pub off: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    Minecraft,
    Java,
    Microsoft,
    Modrinth,
    CurseForge,
    Ely,
    Logs,
    Backups,
}

impl Service {
    pub const ALL: [Service; 8] = [
        Service::Minecraft,
        Service::Java,
        Service::Microsoft,
        Service::Modrinth,
        Service::CurseForge,
        Service::Ely,
        Service::Logs,
        Service::Backups,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Service::Minecraft => "minecraft",
            Service::Java => "java",
            Service::Microsoft => "microsoft",
            Service::Modrinth => "modrinth",
            Service::CurseForge => "curseforge",
            Service::Ely => "ely",
            Service::Logs => "logs",
            Service::Backups => "backups",
        }
    }
}

fn applies(off: &[String], service: Service) -> bool {
    !off.iter().any(|s| s.trim().eq_ignore_ascii_case(service.id()))
}

pub fn clean_off(list: &[String]) -> Vec<String> {
    Service::ALL
        .iter()
        .filter(|s| !applies(list, **s))
        .map(|s| s.id().to_string())
        .collect()
}

pub fn client_builder(service: Service) -> Result<reqwest::ClientBuilder, String> {
    build(service, None)
}

pub fn client_builder_as(service: Service, default_agent: &str) -> Result<reqwest::ClientBuilder, String> {
    build(service, Some(default_agent))
}

fn build(service: Service, default_agent: Option<&str>) -> Result<reqwest::ClientBuilder, String> {
    let h = home::load_home().unwrap_or_default();
    let builder = if applies(&h.proxy.off, service) {
        through(&h.proxy)?
    } else {
        reqwest::Client::builder()
    };
    let custom = h
        .user_agent
        .as_deref()
        .filter(|_| applies(&h.user_agent_off, service))
        .and_then(|ua| check_user_agent(ua).ok());
    Ok(match custom.as_deref().or(default_agent) {
        Some(ua) => builder.user_agent(ua),
        None => builder,
    })
}

fn through(prefs: &ProxyPrefs) -> Result<reqwest::ClientBuilder, String> {
    let builder = reqwest::Client::builder();
    if route::trouble(prefs).is_some() {
        return Ok(builder);
    }
    apply(builder, prefs)
}

pub fn check_user_agent(raw: &str) -> Result<String, String> {
    let ua = raw.trim();
    if ua.is_empty() {
        return Err("empty".into());
    }
    if ua.chars().count() < 3 {
        return Err("short".into());
    }
    if ua.len() > 300 {
        return Err("long".into());
    }
    if !ua.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return Err("chars".into());
    }
    let product = ua.split(' ').next().unwrap_or("");
    let token = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c);
    let mut parts = product.splitn(2, '/');
    let name = parts.next().unwrap_or("");
    let version_ok = parts.next().is_none_or(|v| !v.is_empty() && v.chars().all(|c| token(c) || c == '/'));
    if name.is_empty() || !name.starts_with(|c: char| c.is_ascii_alphanumeric()) || !name.chars().all(token) || !version_ok {
        return Err("start".into());
    }
    let mut depth = 0i32;
    for c in ua.chars() {
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return Err("brackets".into());
        }
    }
    if depth != 0 {
        return Err("brackets".into());
    }
    reqwest::header::HeaderValue::from_str(ua).map_err(|_| "chars".to_string())?;
    Ok(ua.to_string())
}

const AGENT_TEST_URL: &str = "https://api.modrinth.com/v2/tag/loader";

#[tauri::command]
pub async fn user_agent_test(value: String) -> Result<u64, String> {
    let ua = check_user_agent(&value).map_err(|code| format!("ua:{code}"))?;
    let prefs = home::load_home().map(|h| h.proxy).unwrap_or_default();
    let client = through(&prefs)?
        .user_agent(ua.as_str())
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let started = std::time::Instant::now();
    let resp = client.get(AGENT_TEST_URL).send().await.map_err(|e| {
        crate::launcher::launcher_log::append_line(&format!("User-Agent: проверка не прошла — {e}"));
        if e.is_timeout() { "сервер не ответил за 15 секунд".to_string() } else { e.to_string() }
    })?;
    let status = resp.status();
    if !status.is_success() {
        crate::launcher::launcher_log::append_line(&format!("User-Agent: сервер ответил {status}"));
        return Err(format!("сервер ответил {status} — похоже, с таким User-Agent пускать не хотят"));
    }
    Ok(started.elapsed().as_millis() as u64)
}

pub fn apply(builder: reqwest::ClientBuilder, prefs: &ProxyPrefs) -> Result<reqwest::ClientBuilder, String> {
    if !prefs.enabled {
        return Ok(builder);
    }
    let host = prefs.host.trim();
    if host.is_empty() {
        return Err("Прокси включён, но адрес сервера не указан. Заполни его в настройках лаунчера.".into());
    }
    if prefs.port == 0 {
        return Err("Прокси включён, но порт не указан. Заполни его в настройках лаунчера.".into());
    }
    let scheme = if prefs.kind == "socks5" { "socks5" } else { "http" };
    let user = prefs.user.trim();
    let auth = if user.is_empty() {
        String::new()
    } else {
        format!("{}:{}@", percent_encode(user), percent_encode(&prefs.password))
    };
    let url = format!("{scheme}://{auth}{host}:{}", prefs.port);
    let proxy = reqwest::Proxy::all(&url).map_err(|e| format!("Прокси: не понял адрес {host}:{} — {e}", prefs.port))?;
    Ok(builder.proxy(proxy))
}

fn percent_encode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for b in raw.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'.' | b'_' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

const PROXY_TEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_list_is_per_service() {
        let off = vec!["CurseForge".to_string(), "junk".to_string()];
        assert!(!applies(&off, Service::CurseForge));
        assert!(applies(&off, Service::Modrinth));
        assert_eq!(clean_off(&off), vec!["curseforge".to_string()]);
    }
}

#[tauri::command]
pub async fn proxy_test(proxy: ProxyPrefs) -> Result<u64, String> {
    let prefs = ProxyPrefs { enabled: true, ..proxy };
    let client = apply(reqwest::Client::builder(), &prefs)?
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let started = std::time::Instant::now();
    let resp = client.head(PROXY_TEST_URL).send().await.map_err(|e| {
        crate::launcher::launcher_log::append_line(&format!("Прокси: проверка не прошла — {e}"));
        if e.is_timeout() {
            "прокси не ответил за 15 секунд".to_string()
        } else if e.is_connect() {
            "не получилось подключиться к прокси — проверь адрес, порт и тип".to_string()
        } else {
            e.to_string()
        }
    })?;
    let status = resp.status();
    if status.as_u16() == 407 {
        return Err("прокси просит логин и пароль (или они неверные)".into());
    }
    if !status.is_success() {
        return Err(format!("сервер ответил {status}"));
    }
    Ok(started.elapsed().as_millis() as u64)
}
