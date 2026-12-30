pub mod by_code;

use std::sync::OnceLock;
use std::time::Duration;

use base64::engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD};
use base64::Engine;
use chrono::Utc;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Notify;

use crate::launcher::account_store::{self, StoredAccount};
use crate::launcher::paths;

const AUTHORIZE_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/authorize";
const TOKEN_URL: &str = "https://login.microsoftonline.com/consumers/oauth2/v2.0/token";
const BM_LAUNCHER_CLIENT_ID: &str = "62ffde41-bbb1-4979-b104-2a6d0fb4e4a3";
const XBL_URL: &str = "https://user.auth.xboxlive.com/user/authenticate";
const XSTS_URL: &str = "https://xsts.auth.xboxlive.com/xsts/authorize";
const MC_LOGIN_URL: &str = "https://api.minecraftservices.com/launcher/login";
const MC_PROFILE_URL: &str = "https://api.minecraftservices.com/minecraft/profile";
const SESSION_URL: &str = "https://sessionserver.mojang.com/";
const SCOPE: &str = "XboxLive.SignIn XboxLive.offline_access";
const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
const TOKEN_SAFETY_SECS: i64 = 180;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountDto {
    pub uuid: String,
    pub name: String,
    pub kind: String,
}

impl From<&StoredAccount> for AccountDto {
    fn from(a: &StoredAccount) -> Self {
        Self {
            uuid: a.uuid.clone(),
            name: a.name.clone(),
            kind: if a.is_ely() { "ely".into() } else { "microsoft".into() },
        }
    }
}

pub struct PlayableAccount {
    pub uuid_hyphens: String,
    pub name: String,
    pub token: String,
}

fn cancel_signal() -> &'static Notify {
    static SIGNAL: OnceLock<Notify> = OnceLock::new();
    SIGNAL.get_or_init(Notify::new)
}

pub fn cancel_login() {
    cancel_signal().notify_waiters();
}

const CLIENT_ID_FILE: &str = "msa-client-id.txt";
pub const BAD_CLIENT_ID: &str = "Это не похоже на ID приложения. Нужен GUID вида 00000000-0000-0000-0000-000000000000.";

fn built_in_client_id() -> String {
    let from_env = std::env::var("BLAU_MSA_CLIENT_ID").ok().map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let built_in = option_env!("BLAU_MSA_CLIENT_ID").map(str::to_string).filter(|s| !s.is_empty());
    from_env.or(built_in).unwrap_or_else(|| BM_LAUNCHER_CLIENT_ID.to_string())
}

fn custom_client_id() -> Option<String> {
    paths::launcher_settings_dir()
        .ok()
        .and_then(|d| std::fs::read_to_string(d.join(CLIENT_ID_FILE)).ok())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

pub fn client_id() -> Result<String, String> {
    Ok(custom_client_id().unwrap_or_else(built_in_client_id))
}

pub fn normalize_client_id(raw: &str) -> Option<String> {
    let s = raw.trim().trim_start_matches('{').trim_end_matches('}').to_ascii_lowercase();
    let groups: Vec<&str> = s.split('-').collect();
    let lens = [8, 4, 4, 4, 12];
    let ok = groups.len() == lens.len()
        && groups.iter().zip(lens).all(|(g, n)| g.len() == n && g.chars().all(|c| c.is_ascii_hexdigit()));
    ok.then_some(s)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ClientIdState {
    pub custom: Option<String>,
    pub built_in: String,
    pub microsoft_accounts: usize,
}

pub fn client_id_state() -> ClientIdState {
    ClientIdState {
        custom: custom_client_id(),
        built_in: built_in_client_id(),
        microsoft_accounts: account_store::list().iter().filter(|a| !a.is_ely()).count(),
    }
}

pub fn set_client_id(raw: &str) -> Result<ClientIdState, String> {
    let next = if raw.trim().is_empty() { None } else { Some(normalize_client_id(raw).ok_or(BAD_CLIENT_ID)?) };
    let before = client_id()?;
    account_store::pin_msa_client_id(&before)?;
    let file = paths::launcher_settings_dir()?.join(CLIENT_ID_FILE);
    match &next {
        Some(id) => std::fs::write(&file, id).map_err(|e| e.to_string())?,
        None if file.exists() => std::fs::remove_file(&file).map_err(|e| e.to_string())?,
        None => {}
    }
    let after = client_id()?;
    if after != before {
        crate::launcher::launcher_log::append_line(&format!(
            "Вход Microsoft: ID приложения {}",
            if next.is_some() { "свой" } else { "встроенный" }
        ));
    }
    Ok(client_id_state())
}

pub(crate) fn random_token() -> String {
    let mut bytes = [0u8; 32];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn http() -> Result<reqwest::Client, String> {
    crate::launcher::net::client_builder(crate::launcher::net::Service::Microsoft)?
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

pub(crate) fn open_in_browser(url: &str) -> Result<(), String> {
    #[cfg(windows)]
    let result = std::process::Command::new("rundll32")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn();
    #[cfg(target_os = "macos")]
    let result = std::process::Command::new("open").arg(url).spawn();
    #[cfg(all(unix, not(target_os = "macos")))]
    let result = std::process::Command::new("xdg-open").arg(url).spawn();
    result.map(|_| ()).map_err(|e| format!("Не удалось открыть браузер: {e}"))
}

pub(crate) fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == key).then(|| urlencoding_decode(v))
    })
}

fn urlencoding_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < bytes.len() => {
                match u8::from_str_radix(&s[i + 1..i + 3], 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub(crate) fn form_encode(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{}={}", k, form_escape(v)))
        .collect::<Vec<_>>()
        .join("&")
}

pub(crate) fn form_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{:02X}", b)),
        }
    }
    out
}

const AUTH_PAGE: &str = include_str!("auth_page.html");
const AUTH_LOGO: &[u8] = include_bytes!("../../icons/128x128.png");
const ICON_OK: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M20 6 9 17l-5-5"/></svg>"#;
const ICON_FAIL: &str = r#"<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18M6 6l12 12"/></svg>"#;

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthPageText {
    pub lang: String,
    pub ok_title: String,
    pub ok_text: String,
    pub ok_pixel: String,
    pub fail_title: String,
    pub fail_text: String,
    pub fail_pixel: String,
    pub close: String,
}

impl Default for AuthPageText {
    fn default() -> Self {
        Self {
            lang: "ru".into(),
            ok_title: "Ты вошёл!".into(),
            ok_text: "Аккаунт Microsoft подключён. Возвращайся в лаунчер — дальше я всё сделаю сам.".into(),
            ok_pixel: "Я уже заканчиваю вход и скоро покажу твой скин. Мур!".into(),
            fail_title: "Вход не получился".into(),
            fail_text: "Ничего страшного: вернись в лаунчер и нажми «Войти» ещё раз.".into(),
            fail_pixel: "Если не выйдет снова — я подскажу в лаунчере, что случилось.".into(),
            close: "Эту вкладку можно закрыть".into(),
        }
    }
}

fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars().take(400) {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(c),
        }
    }
    out
}

pub(crate) fn auth_page(ok: bool, text: &AuthPageText) -> String {
    let (kind, icon, title, body, pixel) = if ok {
        ("ok", ICON_OK, &text.ok_title, &text.ok_text, &text.ok_pixel)
    } else {
        ("fail", ICON_FAIL, &text.fail_title, &text.fail_text, &text.fail_pixel)
    };
    let lang: String = text.lang.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-').take(12).collect();
    AUTH_PAGE
        .replace("{{LOGO}}", &STANDARD.encode(AUTH_LOGO))
        .replace("{{LANG}}", if lang.is_empty() { "ru" } else { &lang })
        .replace("{{KIND}}", kind)
        .replace("{{ICON}}", icon)
        .replace("{{TITLE}}", &html_escape(title))
        .replace("{{TEXT}}", &html_escape(body))
        .replace("{{PIXEL}}", &html_escape(pixel))
        .replace("{{CLOSE}}", &html_escape(&text.close))
}

pub(crate) async fn respond(stream: &mut tokio::net::TcpStream, body: &str) {
    let head = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes()).await;
    let _ = stream.write_all(body.as_bytes()).await;
    let _ = stream.shutdown().await;
}

async fn wait_for_code(listener: TcpListener, state: &str, text: &AuthPageText) -> Result<String, String> {
    loop {
        let (mut stream, _) = listener.accept().await.map_err(|e| e.to_string())?;
        let mut buf = vec![0u8; 8192];
        let n = stream.read(&mut buf).await.unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]);
        let target = request.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
        let Some((path, query)) = target.split_once('?') else {
            respond(&mut stream, "").await;
            continue;
        };
        if path != "/" {
            respond(&mut stream, "").await;
            continue;
        }
        if let Some(err) = query_param(query, "error") {
            respond(&mut stream, &auth_page(false, text)).await;
            let detail = query_param(query, "error_description").unwrap_or(err);
            return Err(format!("Microsoft не пустил: {detail}"));
        }
        if query_param(query, "state").as_deref() != Some(state) {
            respond(&mut stream, &auth_page(false, text)).await;
            return Err("Ответ Microsoft не совпал с запросом. Попробуй ещё раз.".into());
        }
        let code = query_param(query, "code").ok_or("Microsoft не вернул код входа")?;
        respond(&mut stream, &auth_page(true, text)).await;
        return Ok(code);
    }
}

enum Trouble {
    Lost(String),
    Refused(String),
}

impl From<String> for Trouble {
    fn from(text: String) -> Self {
        Self::Refused(text)
    }
}

impl From<&str> for Trouble {
    fn from(text: &str) -> Self {
        Self::Refused(text.into())
    }
}

impl From<Trouble> for String {
    fn from(trouble: Trouble) -> Self {
        match trouble {
            Trouble::Lost(text) | Trouble::Refused(text) => text,
        }
    }
}

struct MsaTokens {
    access: String,
    refresh: String,
}

async fn token_request(client: &reqwest::Client, form: String) -> Result<MsaTokens, Trouble> {
    let resp = client
        .post(TOKEN_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(form)
        .send()
        .await
        .map_err(|e| Trouble::Lost(format!("Microsoft недоступен: {e}")))?;
    let status = resp.status();
    if status.is_server_error() {
        return Err(Trouble::Lost(format!("Microsoft недоступен: {status}")));
    }
    let body: Value = resp.json().await.map_err(|e| e.to_string())?;
    if !status.is_success() {
        let msg = body["error_description"].as_str().or(body["error"].as_str()).unwrap_or("неизвестная ошибка");
        return Err(format!("Microsoft: {msg}").into());
    }
    let access = body["access_token"].as_str().ok_or("Microsoft не выдал токен")?.to_string();
    let refresh = body["refresh_token"].as_str().unwrap_or_default().to_string();
    Ok(MsaTokens { access, refresh })
}

fn xsts_message(body: &Value) -> String {
    match body["XErr"].as_u64() {
        Some(2148916233) => "На этом аккаунте нет Xbox-профиля. Зайди один раз на minecraft.net под этим аккаунтом — профиль создастся.".into(),
        Some(2148916235) => "Xbox недоступен в регионе этого аккаунта.".into(),
        Some(2148916236) | Some(2148916237) => "Аккаунту нужно подтверждение возраста на account.xbox.com.".into(),
        Some(2148916238) => "Детский аккаунт: взрослому нужно добавить его в семью Microsoft и разрешить игры.".into(),
        Some(code) => format!("Xbox не пустил (код {code})."),
        None => "Xbox не пустил. Попробуй ещё раз.".into(),
    }
}

async fn post_json(client: &reqwest::Client, url: &str, body: Value, xbl: bool) -> Result<(bool, Value), Trouble> {
    let mut req = client.post(url).header("Accept", "application/json").json(&body);
    if xbl {
        req = req.header("x-xbl-contract-version", "1");
    }
    let resp = req.send().await.map_err(|e| Trouble::Lost(format!("Сервер недоступен: {e}")))?;
    if resp.status().is_server_error() {
        return Err(Trouble::Lost(format!("Сервер недоступен: {}", resp.status())));
    }
    let ok = resp.status().is_success();
    let value = resp.json::<Value>().await.unwrap_or(Value::Null);
    Ok((ok, value))
}

async fn minecraft_session(client: &reqwest::Client, msa: &MsaTokens, client_id: &str) -> Result<StoredAccount, Trouble> {
    let (ok, xbl) = post_json(
        client,
        XBL_URL,
        json!({
            "Properties": { "AuthMethod": "RPS", "SiteName": "user.auth.xboxlive.com", "RpsTicket": format!("d={}", msa.access) },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        }),
        true,
    )
    .await?;
    if !ok {
        return Err("Xbox Live не принял вход. Попробуй ещё раз.".into());
    }
    let user_token = xbl["Token"].as_str().ok_or("Xbox Live не выдал токен")?;

    let (ok, xsts) = post_json(
        client,
        XSTS_URL,
        json!({
            "Properties": { "SandboxId": "RETAIL", "UserTokens": [user_token] },
            "RelyingParty": "rp://api.minecraftservices.com/",
            "TokenType": "JWT"
        }),
        true,
    )
    .await?;
    if !ok {
        return Err(xsts_message(&xsts).into());
    }
    let xsts_token = xsts["Token"].as_str().ok_or("Xbox не выдал токен")?;
    let uhs = xsts["DisplayClaims"]["xui"][0]["uhs"].as_str().ok_or("Xbox не выдал данные игрока")?;

    let (ok, mc) = post_json(
        client,
        MC_LOGIN_URL,
        json!({ "platform": "PC_LAUNCHER", "xtoken": format!("XBL3.0 x={uhs};{xsts_token}") }),
        false,
    )
    .await?;
    if !ok {
        let msg = mc["errorMessage"].as_str().or(mc["detail"].as_str()).unwrap_or("сервер Minecraft отказал");
        return Err(format!("Minecraft: {msg}").into());
    }
    let mc_token = mc["access_token"].as_str().ok_or("Minecraft не выдал токен")?.to_string();
    let expires_in = mc["expires_in"].as_i64().unwrap_or(86_400);

    let resp = client
        .get(MC_PROFILE_URL)
        .bearer_auth(&mc_token)
        .send()
        .await
        .map_err(|e| Trouble::Lost(format!("Minecraft недоступен: {e}")))?;
    if resp.status().is_server_error() {
        return Err(Trouble::Lost(format!("Minecraft недоступен: {}", resp.status())));
    }
    if resp.status().as_u16() == 404 {
        return Err("На этом аккаунте нет Minecraft: Java Edition.".into());
    }
    if !resp.status().is_success() {
        return Err(format!("Minecraft не отдал профиль (HTTP {}).", resp.status().as_u16()).into());
    }
    let profile: Value = resp.json().await.map_err(|e| e.to_string())?;
    let uuid = profile["id"].as_str().ok_or("В профиле нет id")?.replace('-', "");
    let name = profile["name"].as_str().ok_or("В профиле нет ника")?.to_string();

    Ok(StoredAccount {
        uuid,
        name,
        minecraft_token: mc_token,
        minecraft_expires_at: Utc::now().timestamp() + expires_in,
        refresh_token: msa.refresh.clone(),
        provider: String::new(),
        client_token: String::new(),
        msa_client_id: client_id.to_string(),
    })
}

pub async fn login(page_text: AuthPageText) -> Result<AccountDto, String> {
    let client_id = client_id()?;
    let verifier = random_token();
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = random_token();

    let listener = TcpListener::bind("127.0.0.1:0").await.map_err(|e| e.to_string())?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let redirect = format!("http://127.0.0.1:{port}/");

    let url = format!(
        "{AUTHORIZE_URL}?{}",
        form_encode(&[
            ("client_id", &client_id),
            ("response_type", "code"),
            ("redirect_uri", &redirect),
            ("response_mode", "query"),
            ("scope", SCOPE),
            ("prompt", "select_account"),
            ("state", &state),
            ("code_challenge", &challenge),
            ("code_challenge_method", "S256"),
        ])
    );
    open_in_browser(&url)?;

    let cancelled = cancel_signal().notified();
    let code = tokio::select! {
        r = wait_for_code(listener, &state, &page_text) => r?,
        _ = tokio::time::sleep(LOGIN_TIMEOUT) => return Err("Вход занял слишком долго. Попробуй ещё раз.".into()),
        _ = cancelled => return Err("Вход отменён.".into()),
    };

    let client = http()?;
    let msa = token_request(
        &client,
        form_encode(&[
            ("client_id", &client_id),
            ("grant_type", "authorization_code"),
            ("code", &code),
            ("redirect_uri", &redirect),
            ("code_verifier", &verifier),
            ("scope", SCOPE),
        ]),
    )
    .await?;
    let account = minecraft_session(&client, &msa, &client_id).await?;
    let dto = AccountDto::from(&account);
    account_store::upsert(account)?;
    Ok(dto)
}

async fn renew(stored: &StoredAccount) -> Result<StoredAccount, Trouble> {
    let client = http()?;
    let client_id = if stored.msa_client_id.is_empty() { client_id()? } else { stored.msa_client_id.clone() };
    let msa = token_request(
        &client,
        form_encode(&[
            ("client_id", &client_id),
            ("grant_type", "refresh_token"),
            ("refresh_token", &stored.refresh_token),
            ("scope", SCOPE),
        ]),
    )
    .await
    .map_err(|e| match e {
        Trouble::Refused(text) => Trouble::Refused(format!("Вход устарел, войди в аккаунт заново. ({text})")),
        lost => lost,
    })?;
    let msa = MsaTokens {
        refresh: if msa.refresh.is_empty() { stored.refresh_token.clone() } else { msa.refresh },
        access: msa.access,
    };
    let renewed = minecraft_session(&client, &msa, &client_id).await?;
    account_store::upsert(renewed.clone())?;
    Ok(renewed)
}

fn playable(account: StoredAccount) -> PlayableAccount {
    PlayableAccount {
        uuid_hyphens: hyphenate(&account.uuid),
        name: account.name,
        token: account.minecraft_token,
    }
}

fn still_valid(account: &StoredAccount) -> bool {
    account.minecraft_expires_at - TOKEN_SAFETY_SECS > Utc::now().timestamp()
}

fn without_network(stored: StoredAccount, trouble: Trouble) -> Result<PlayableAccount, String> {
    match trouble {
        Trouble::Lost(_) if !stored.name.is_empty() => Ok(playable(stored)),
        other => Err(other.into()),
    }
}

async fn session_server_answers() -> bool {
    let Ok(client) = http() else { return false };
    client.get(SESSION_URL).timeout(std::time::Duration::from_secs(4)).send().await.is_ok()
}

pub async fn ensure_playable(uuid: &str) -> Result<PlayableAccount, String> {
    let stored = account_store::get(uuid).ok_or("Аккаунт не найден — войди заново.")?;
    if still_valid(&stored) {
        return Ok(playable(stored));
    }
    Ok(playable(renew(&stored).await?))
}

pub async fn for_launch(uuid: &str) -> Result<(PlayableAccount, bool), String> {
    let stored = account_store::get(uuid).ok_or("Аккаунт не найден — войди заново.")?;
    if still_valid(&stored) {
        return Ok((playable(stored), !session_server_answers().await));
    }
    match renew(&stored).await {
        Ok(fresh) => Ok((playable(fresh), false)),
        Err(trouble) => without_network(stored, trouble).map(|account| (account, true)),
    }
}

fn hyphenate(hex: &str) -> String {
    if hex.len() != 32 {
        return hex.to_string();
    }
    format!("{}-{}-{}-{}-{}", &hex[0..8], &hex[8..12], &hex[12..16], &hex[16..20], &hex[20..32])
}

pub fn accounts() -> Vec<AccountDto> {
    account_store::list().iter().map(AccountDto::from).collect()
}

pub fn remove(uuid: &str) -> Result<(), String> {
    account_store::remove(uuid)
}

#[cfg(test)]
mod launch_tests {
    use super::*;

    fn stored(name: &str) -> StoredAccount {
        StoredAccount {
            uuid: "069a79f444e94726a5befca90e38aaf5".into(),
            name: name.into(),
            minecraft_token: "old".into(),
            minecraft_expires_at: 0,
            refresh_token: String::new(),
            provider: String::new(),
            client_token: String::new(),
            msa_client_id: String::new(),
        }
    }

    #[test]
    fn a_lost_network_still_lets_a_known_account_play() {
        assert_eq!(without_network(stored("Vasya"), Trouble::Lost("сеть".into())).ok().unwrap().name, "Vasya");
        assert!(without_network(stored("Vasya"), Trouble::Refused("вход отозван".into())).is_err());
        assert!(without_network(stored(""), Trouble::Lost("сеть".into())).is_err());
    }
}

#[cfg(test)]
mod auth_page_tests {
    use super::*;

    #[test]
    fn msa_client_id_accepts_only_guids() {
        assert_eq!(
            normalize_client_id(" {62FFDE41-BBB1-4979-B104-2A6D0FB4E4A3} ").as_deref(),
            Some("62ffde41-bbb1-4979-b104-2a6d0fb4e4a3")
        );
        assert!(normalize_client_id(BM_LAUNCHER_CLIENT_ID).is_some());
        for bad in ["", "abc", "62ffde41bbb14979b1042a6d0fb4e4a3", "62ffde41-bbb1-4979-b104-2a6d0fb4e4aZ", "62ffde41-bbb1-4979-b104-2a6d0fb4e4a3-1"] {
            assert!(normalize_client_id(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn auth_pages_fill_every_placeholder() {
        let text = AuthPageText { ok_title: "<b>".into(), ..AuthPageText::default() };
        for ok in [true, false] {
            let page = auth_page(ok, &text);
            assert!(!page.contains("<b>"));
            assert!(!page.contains("{{"), "незаполненное место на странице");
            assert!(page.contains("data:image/png;base64,iVBOR"));
        }
        if let Ok(dir) = std::env::var("BM_AUTH_PAGE_DUMP") {
            std::fs::write(format!("{dir}/auth-ok.html"), auth_page(true, &AuthPageText::default())).unwrap();
            std::fs::write(format!("{dir}/auth-fail.html"), auth_page(false, &AuthPageText::default())).unwrap();
        }
    }
}
