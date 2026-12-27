use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;

use crate::launcher::launcher_log;

const SCHEME: &str = "bmlauncher:";
const MAX_URL: usize = 2048;
const MAX_ID: usize = 64;
const MAX_TITLE: usize = 120;
const MAX_HOST: usize = 253;
const MAX_VERSION: usize = 16;
pub const EVENT: &str = "deep-link-install";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepLinkInstall {
    pub project_id: String,
    pub project_type: String,
    pub version_id: Option<String>,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepLinkPlay {
    pub server: String,
    pub version: String,
    pub title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepLinkJoin {
    pub code: String,
}

#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeepLinkRequest {
    pub install: Option<DeepLinkInstall>,
    pub play: Option<DeepLinkPlay>,
    pub join: Option<DeepLinkJoin>,
    pub friend: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone)]
pub enum Link {
    Install(DeepLinkInstall),
    Play(DeepLinkPlay),
    Join(DeepLinkJoin),
    Friend(String),
}

static PENDING: Mutex<Option<DeepLinkRequest>> = Mutex::new(None);

fn has_scheme(url: &str) -> bool {
    url.as_bytes().get(..SCHEME.len()).is_some_and(|head| head.eq_ignore_ascii_case(SCHEME.as_bytes()))
}

pub fn url_from_args(args: &[String]) -> Option<String> {
    args.iter().skip(1).map(|a| a.trim()).find(|a| has_scheme(a)).map(str::to_string)
}

pub fn remember(url: &str) {
    let request = match parse(url) {
        Ok(Link::Install(install)) => {
            launcher_log::append_line(&format!("Ссылка bmlauncher: ставлю {} {}", install.project_type, install.project_id));
            DeepLinkRequest { install: Some(install), ..Default::default() }
        }
        Ok(Link::Play(play)) => {
            launcher_log::append_line(&format!("Ссылка bmlauncher: играть на {} на версии {}", play.server, play.version));
            DeepLinkRequest { play: Some(play), ..Default::default() }
        }
        Ok(Link::Friend(code)) => DeepLinkRequest { friend: Some(code), ..Default::default() },
        Ok(Link::Join(join)) => {
            launcher_log::append_line("Ссылка bmlauncher: в мир друга");
            DeepLinkRequest { join: Some(join), ..Default::default() }
        }
        Err(error) => {
            launcher_log::append_line(&format!("Ссылка bmlauncher: {error}"));
            DeepLinkRequest { error: Some(error), ..Default::default() }
        }
    };
    if let Ok(mut slot) = PENDING.lock() {
        *slot = Some(request);
    }
}

pub fn parse(url: &str) -> Result<Link, String> {
    if url.len() > MAX_URL {
        return Err("Ссылка слишком длинная".into());
    }
    if !has_scheme(url) {
        return Err("Лаунчер не понял ссылку".into());
    }
    let rest = url[SCHEME.len()..].trim_start_matches('/');
    let (path, query) = rest.split_once('?').unwrap_or((rest, ""));

    let mut params: HashMap<&'static str, String> = HashMap::new();
    for pair in query.split('&').filter(|p| !p.is_empty()) {
        let (key, raw) = pair.split_once('=').unwrap_or((pair, ""));
        if let Some(name) = ["project", "type", "version", "title", "server", "code"].into_iter().find(|n| *n == key) {
            params.entry(name).or_insert_with(|| decode(raw));
        }
    }

    match path.trim_end_matches('/') {
        "install" => install_link(&params),
        "play" => play_link(&params),
        "friend" => super::friends::checked(param(&params, "code")).map(Link::Friend),
        "join" => crate::launcher::world_call::checked_code(param(&params, "code")).map(|code| Link::Join(DeepLinkJoin { code })),
        _ => Err("Лаунчер понимает только ссылки на установку и на игру".into()),
    }
}

fn param<'a>(params: &'a HashMap<&'static str, String>, key: &str) -> &'a str {
    params.get(key).map(|v| v.trim()).unwrap_or_default()
}

fn install_link(params: &HashMap<&'static str, String>) -> Result<Link, String> {
    let project_id = checked_id(param(params, "project"), "В ссылке не указан проект")?;
    let project_type = match param(params, "type") {
        "mod" => "mod",
        "modpack" => "modpack",
        "resourcepack" => "resourcepack",
        "shader" => "shader",
        "" => return Err("В ссылке не указан тип: mod, modpack, resourcepack или shader".into()),
        other => {
            let shown: String = other.chars().take(32).collect();
            return Err(format!("Лаунчер пока не умеет ставить «{shown}»"));
        }
    };
    let version_id = match param(params, "version") {
        "" => None,
        v => Some(checked_id(v, "Неверный ID версии")?),
    };
    Ok(Link::Install(DeepLinkInstall {
        project_id,
        project_type: project_type.to_string(),
        version_id,
        title: clean_title(params.get("title").cloned()),
    }))
}

fn play_link(params: &HashMap<&'static str, String>) -> Result<Link, String> {
    let server = checked_server(param(params, "server"))?;
    let version = checked_game_version(param(params, "version"))?;
    Ok(Link::Play(DeepLinkPlay {
        server,
        version,
        title: clean_title(params.get("title").cloned()),
    }))
}

fn checked_id(value: &str, missing: &str) -> Result<String, String> {
    if value.is_empty() {
        return Err(missing.into());
    }
    if value.chars().count() > MAX_ID {
        return Err("Слишком длинный ID в ссылке".into());
    }
    if !value.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_') {
        return Err("В ID в ссылке есть недопустимые символы".into());
    }
    Ok(value.to_string())
}

fn checked_game_version(value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Err("В ссылке не указана версия Minecraft".into());
    }
    if value.len() > MAX_VERSION {
        return Err("Версия Minecraft в ссылке слишком длинная".into());
    }
    let starts_with_digit = value.as_bytes().first().is_some_and(|b| b.is_ascii_digit());
    if !starts_with_digit || !value.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.') {
        return Err("Версия Minecraft в ссылке не похожа на номер вроде 1.21.11".into());
    }
    Ok(value.to_string())
}

fn checked_server(value: &str) -> Result<String, String> {
    if value.is_empty() {
        return Err("В ссылке не указан сервер".into());
    }
    if value.len() > MAX_HOST + 6 {
        return Err("Адрес сервера слишком длинный".into());
    }
    let (host, port) = match value.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (value, None),
    };
    if !valid_host(host) {
        return Err("Адрес сервера не похож на имя или IP-адрес".into());
    }
    if let Some(port) = port {
        let valid_port = !port.is_empty() && port.len() <= 5 && port.bytes().all(|b| b.is_ascii_digit()) && port.parse::<u16>().is_ok_and(|n| n > 0);
        if !valid_port {
            return Err("Порт сервера должен быть числом от 1 до 65535".into());
        }
    }
    Ok(value.to_string())
}

fn valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.len() <= MAX_HOST
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

fn clean_title(raw: Option<String>) -> Option<String> {
    let cleaned: String = raw?.chars().filter(|c| !c.is_control()).take(MAX_TITLE).collect();
    let trimmed = cleaned.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

fn decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' => {
                let byte = bytes
                    .get(i + 1..i + 3)
                    .and_then(|h| std::str::from_utf8(h).ok())
                    .and_then(|h| u8::from_str_radix(h, 16).ok());
                match byte {
                    Some(b) => {
                        out.push(b);
                        i += 2;
                    }
                    None => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[tauri::command]
pub fn deep_link_take() -> Option<DeepLinkRequest> {
    PENDING.lock().ok().and_then(|mut slot| slot.take())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn install(url: &str) -> DeepLinkInstall {
        match parse(url).unwrap() {
            Link::Install(install) => install,
            other => panic!("ждали установку, пришло {other:?}"),
        }
    }

    fn play(url: &str) -> DeepLinkPlay {
        match parse(url).unwrap() {
            Link::Play(play) => play,
            other => panic!("ждали игру, пришло {other:?}"),
        }
    }

    #[test]
    fn parses_mod_link_with_title() {
        let got = install("bmlauncher://install?project=AANobbMI&type=mod&title=Sodium%20Fix");
        assert_eq!(got.project_id, "AANobbMI");
        assert_eq!(got.project_type, "mod");
        assert_eq!(got.version_id, None);
        assert_eq!(got.title.as_deref(), Some("Sodium Fix"));
    }

    #[test]
    fn decodes_utf8_title_and_keeps_version() {
        let got = install("bmlauncher://install?project=pack-1&type=modpack&version=ABC_1&title=%D0%9F%D1%80%D0%B8%D0%B2%D0%B5%D1%82");
        assert_eq!(got.project_type, "modpack");
        assert_eq!(got.version_id.as_deref(), Some("ABC_1"));
        assert_eq!(got.title.as_deref(), Some("Привет"));
    }

    #[test]
    fn parses_resourcepack_and_shader_links() {
        let pack = install("bmlauncher://install?project=PkId1&type=resourcepack&version=V1");
        assert_eq!(pack.project_type, "resourcepack");
        assert_eq!(pack.version_id.as_deref(), Some("V1"));
        let shader = install("bmlauncher://install?project=ShId&type=shader&title=BSL");
        assert_eq!(shader.project_type, "shader");
        assert_eq!(shader.title.as_deref(), Some("BSL"));
    }

    #[test]
    fn parses_play_link_with_title() {
        let got = play("bmlauncher://play?server=mc.example.net:25570&version=1.21.11&title=Друзья");
        assert_eq!(got.server, "mc.example.net:25570");
        assert_eq!(got.version, "1.21.11");
        assert_eq!(got.title.as_deref(), Some("Друзья"));
    }

    #[test]
    fn play_link_accepts_plain_host_ip_and_no_title() {
        assert_eq!(play("bmlauncher://play?server=127.0.0.1&version=1.20.1").server, "127.0.0.1");
        assert_eq!(play("bmlauncher://play?server=mc-1.example.org:65535&version=24w14a").server, "mc-1.example.org:65535");
        assert_eq!(play("bmlauncher://play?server=localhost&version=1.20.1").title, None);
    }

    #[test]
    fn play_link_rejects_bad_server_and_version() {
        assert!(parse("bmlauncher://play?version=1.20.1").is_err());
        assert!(parse("bmlauncher://play?server=mc.example.net").is_err());
        assert!(parse("bmlauncher://play?server=mc.example.net&version=1.20.1-fabric").is_err());
        assert!(parse("bmlauncher://play?server=mc.example.net&version=fabric").is_err());
        assert!(parse("bmlauncher://play?server=mc.example.net&version=1.21.11111111111111111").is_err());
        let long = "x".repeat(300);
        for bad in ["bad host", "a..b", "-x.example.com", "x-.example.com", "host:", "host:0", "host:65536", "host:99999", "host:abc", "[::1]:25565", "a:b:c", "exa_mple.com", "mc.example.net/evil", long.as_str()] {
            let url = format!("bmlauncher://play?server={bad}&version=1.20.1");
            assert!(parse(&url).is_err(), "должна быть ошибка: {bad}");
        }
    }

    #[test]
    fn rejects_other_types_and_bad_input() {
        assert!(parse("bmlauncher://install?project=x&type=datapack").unwrap_err().contains("datapack"));
        assert!(parse("bmlauncher://install?type=mod").is_err());
        assert!(parse("bmlauncher://install?project=../x&type=mod").is_err());
        assert!(parse("bmlauncher://install?project=x&type=mod&version=../v").is_err());
        assert!(parse("bmlauncher://launch?project=x&type=mod").is_err());
        assert!(parse("https://install?project=x&type=mod").is_err());
    }

    #[test]
    fn join_link_needs_a_whole_code() {
        assert!(parse("bmlauncher://join").is_err());
        assert!(parse("bmlauncher://join?code=abc").is_err());
    }

    #[test]
    fn finds_url_in_process_args() {
        let args = vec!["BMLauncher.exe".to_string(), "bmlauncher://install?project=x&type=mod".to_string()];
        assert_eq!(url_from_args(&args).as_deref(), Some("bmlauncher://install?project=x&type=mod"));
        assert!(url_from_args(&["BMLauncher.exe".to_string()]).is_none());
    }
}
