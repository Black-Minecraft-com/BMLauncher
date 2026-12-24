use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use serde_json::Value;
use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{oneshot, Notify};

use super::config::Kind;
use super::remote::{Fault, EXPIRED};
use super::secrets::{self, Secret};
use crate::launcher::msa::{auth_page, form_encode, open_in_browser, query_param, random_token, respond, AuthPageText};
use crate::launcher::net::{self, Service};

const LOGIN_TIMEOUT: Duration = Duration::from_secs(600);
const CODE_MAX: usize = 128;
const REFUSED: &str = "Хранилище не дало доступ — попробуй ещё раз";
const PORT_BUSY: &str = "Порт для входа занят другой программой — закрой её и попробуй ещё раз";
const NOT_A_CODE: &str = "Это не похоже на код — скопируй его со страницы Яндекса целиком";
const CODE_STALE: &str = "Код не подошёл или устарел — войди ещё раз и вставь новый";
const SPARE_SECS: i64 = 120;

#[derive(Clone, Copy)]
enum Back {
    AnyPort,
    Fixed { port: u16, path: &'static str },
    Typed(&'static str),
}

pub struct Provider {
    kind: Kind,
    client_id: &'static str,
    client_secret: Option<&'static str>,
    authorize: &'static str,
    token: &'static str,
    revoke: Option<&'static str>,
    back: Back,
    scope: &'static str,
    extra: &'static [(&'static str, &'static str)],
}

fn given(v: Option<&'static str>) -> Option<&'static str> {
    v.map(str::trim).filter(|s| !s.is_empty())
}

pub fn provider(kind: Kind) -> Option<Provider> {
    Some(match kind {
        Kind::Google => Provider {
            kind,
            client_id: given(option_env!("BM_GOOGLE_CLIENT_ID"))?,
            client_secret: Some(given(option_env!("BM_GOOGLE_CLIENT_SECRET"))?),
            authorize: "https://accounts.google.com/o/oauth2/v2/auth",
            token: "https://oauth2.googleapis.com/token",
            revoke: Some("https://oauth2.googleapis.com/revoke"),
            back: Back::AnyPort,
            scope: "https://www.googleapis.com/auth/drive.file",
            extra: &[("access_type", "offline"), ("prompt", "consent select_account")],
        },
        Kind::Dropbox => Provider {
            kind,
            client_id: given(option_env!("BM_DROPBOX_CLIENT_ID"))?,
            client_secret: None,
            authorize: "https://www.dropbox.com/oauth2/authorize",
            token: "https://api.dropboxapi.com/oauth2/token",
            revoke: Some("https://api.dropboxapi.com/2/auth/token/revoke"),
            back: Back::Fixed { port: 47823, path: "/callback" },
            scope: "account_info.read files.metadata.read files.content.read files.content.write",
            extra: &[("token_access_type", "offline")],
        },
        Kind::Yandex => Provider {
            kind,
            client_id: given(option_env!("BM_YANDEX_CLIENT_ID"))?,
            client_secret: None,
            authorize: "https://oauth.yandex.ru/authorize",
            token: "https://oauth.yandex.ru/token",
            revoke: None,
            back: Back::Typed("https://oauth.yandex.ru/verification_code"),
            scope: "cloud_api:disk.app_folder cloud_api:disk.info",
            extra: &[("force_confirm", "yes")],
        },
        _ => return None,
    })
}

fn cancel_signal() -> &'static Notify {
    static SIGNAL: OnceLock<Notify> = OnceLock::new();
    SIGNAL.get_or_init(Notify::new)
}

pub fn cancel() {
    cancel_signal().notify_waiters();
}

fn http() -> Result<reqwest::Client, String> {
    net::client_builder_as(Service::Backups, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(|e| e.to_string())
}

pub fn read_tokens(v: &Value, old_refresh: &str, now: i64) -> Option<Secret> {
    Some(Secret {
        access: v["access_token"].as_str().filter(|s| !s.is_empty())?.to_string(),
        refresh: v["refresh_token"].as_str().unwrap_or(old_refresh).to_string(),
        expires_at: now + v["expires_in"].as_i64().unwrap_or(3600),
        ..Default::default()
    })
}

async fn ask_tokens(p: &Provider, mut form: Vec<(&str, &str)>, old_refresh: &str) -> Result<Secret, Fault> {
    form.push(("client_id", p.client_id));
    if let Some(s) = p.client_secret {
        form.push(("client_secret", s));
    }
    let req = http()?.post(p.token).header("Content-Type", "application/x-www-form-urlencoded").body(form_encode(&form));
    let resp = req.send().await.map_err(Fault::http)?;
    match resp.status().as_u16() {
        200..=299 => {}
        400 | 401 => return Err(EXPIRED.into()),
        code => return Err(Fault::status(code)),
    }
    let v: Value = resp.json().await.map_err(Fault::http)?;
    read_tokens(&v, old_refresh, chrono::Utc::now().timestamp()).ok_or_else(|| "Хранилище прислало непонятный ответ".into())
}

struct Typing {
    state: String,
    tx: oneshot::Sender<String>,
}

static TYPING: Mutex<Option<Typing>> = Mutex::new(None);

fn clean_code(raw: &str, state: &str) -> Option<String> {
    let raw = raw.trim();
    let code = match raw.split_once('?') {
        Some((_, query)) => {
            let query = query.split('#').next().unwrap_or("");
            if query_param(query, "state").is_some_and(|s| s != state) {
                return None;
            }
            query_param(query, "code")?
        }
        None => raw.to_string(),
    };
    let fits = !code.is_empty() && code.len() <= CODE_MAX && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    fits.then_some(code)
}

pub fn type_code(raw: &str) -> Result<(), String> {
    let mut slot = TYPING.lock().map_err(|e| e.to_string())?;
    let code = clean_code(raw, &slot.as_ref().ok_or("Вход отменён.")?.state).ok_or(NOT_A_CODE)?;
    let typing = slot.take().ok_or("Вход отменён.")?;
    typing.tx.send(code).map_err(|_| "Вход отменён.".to_string())
}

fn expect_typing(state: &str) -> Result<oneshot::Receiver<String>, String> {
    let (tx, rx) = oneshot::channel();
    *TYPING.lock().map_err(|e| e.to_string())? = Some(Typing { state: state.into(), tx });
    Ok(rx)
}

struct Doors {
    v4: TcpListener,
    v6: Option<TcpListener>,
}

impl Doors {
    async fn open(port: u16) -> Result<Self, String> {
        let v4 = TcpListener::bind((IpAddr::from(Ipv4Addr::LOCALHOST), port)).await.map_err(|_| PORT_BUSY.to_string())?;
        if port == 0 {
            return Ok(Self { v4, v6: None });
        }
        let v6 = match TcpListener::bind((IpAddr::from(Ipv6Addr::LOCALHOST), port)).await {
            Ok(l) => Some(l),
            Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => return Err(PORT_BUSY.into()),
            Err(_) => None,
        };
        Ok(Self { v4, v6 })
    }

    async fn accept(&self) -> Result<TcpStream, String> {
        let got = match &self.v6 {
            Some(v6) => tokio::select! {
                r = self.v4.accept() => r,
                r = v6.accept() => r,
            },
            None => self.v4.accept().await,
        };
        got.map(|(stream, _)| stream).map_err(|e| e.to_string())
    }
}

async fn wait_for_code(doors: &Doors, path: &str, state: &str, text: &AuthPageText) -> Result<String, String> {
    loop {
        let mut stream = doors.accept().await?;
        let mut buf = vec![0u8; 8192];
        let n = tokio::time::timeout(Duration::from_secs(5), stream.read(&mut buf)).await.ok().and_then(Result::ok).unwrap_or(0);
        let request = String::from_utf8_lossy(&buf[..n]).into_owned();
        let target = request.lines().next().and_then(|l| l.split_whitespace().nth(1)).unwrap_or("");
        let query = target.split_once('?').filter(|(p, _)| *p == path).map_or("", |(_, q)| q);
        if query_param(query, "state").as_deref() != Some(state) {
            respond(&mut stream, "").await;
            continue;
        }
        if let Some(code) = query_param(query, "code") {
            respond(&mut stream, &auth_page(true, text)).await;
            return Ok(code);
        }
        respond(&mut stream, &auth_page(false, text)).await;
        return Err(REFUSED.into());
    }
}

async fn in_time<F: std::future::Future<Output = Result<String, String>>>(code: F) -> Result<String, String> {
    tokio::select! {
        r = code => r,
        _ = tokio::time::sleep(LOGIN_TIMEOUT) => Err("Вход занял слишком долго. Попробуй ещё раз.".into()),
        _ = cancel_signal().notified() => Err("Вход отменён.".into()),
    }
}

fn authorize_url(p: &Provider, redirect: &str, state: &str, verifier: &str) -> String {
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut query = vec![
        ("client_id", p.client_id),
        ("response_type", "code"),
        ("redirect_uri", redirect),
        ("scope", p.scope),
        ("state", state),
        ("code_challenge", challenge.as_str()),
        ("code_challenge_method", "S256"),
    ];
    query.extend(p.extra);
    format!("{}?{}", p.authorize, form_encode(&query))
}

pub async fn login(kind: Kind, text: AuthPageText) -> Result<Secret, String> {
    let p = provider(kind).ok_or("Этот сервис в этой сборке лаунчера не подключён")?;
    let verifier = random_token();
    let state = random_token();
    let (code, redirect) = match p.back {
        Back::Typed(redirect) => {
            let typed = expect_typing(&state)?;
            open_in_browser(&authorize_url(&p, redirect, &state, &verifier))?;
            (in_time(async { typed.await.map_err(|_| "Вход отменён.".to_string()) }).await?, None)
        }
        Back::AnyPort | Back::Fixed { .. } => {
            let (host, port, path) = match p.back {
                Back::Fixed { port, path } => ("localhost", port, path),
                _ => ("127.0.0.1", 0, "/"),
            };
            let doors = Doors::open(port).await?;
            let port = doors.v4.local_addr().map_err(|e| e.to_string())?.port();
            let redirect = format!("http://{host}:{port}{path}");
            open_in_browser(&authorize_url(&p, &redirect, &state, &verifier))?;
            (in_time(wait_for_code(&doors, path, &state, &text)).await?, Some(redirect))
        }
    };
    let mut form = vec![("grant_type", "authorization_code"), ("code", code.as_str()), ("code_verifier", verifier.as_str())];
    if let Some(r) = &redirect {
        form.push(("redirect_uri", r));
    }
    ask_tokens(&p, form, "").await.map_err(|e| match String::from(e) {
        s if s != EXPIRED => s,
        _ if redirect.is_none() => CODE_STALE.into(),
        _ => REFUSED.into(),
    })
}

pub async fn fresh(storage_id: &str, kind: Kind, secret: Secret) -> Result<Secret, Fault> {
    if secret.expires_at - SPARE_SECS > chrono::Utc::now().timestamp() {
        return Ok(secret);
    }
    let p = provider(kind).ok_or("Этот сервис в этой сборке лаунчера не подключён")?;
    if secret.refresh.is_empty() {
        return Err(EXPIRED.into());
    }
    let next = ask_tokens(&p, vec![("grant_type", "refresh_token"), ("refresh_token", &secret.refresh)], &secret.refresh).await?;
    secrets::put(storage_id, &next)?;
    Ok(next)
}

pub async fn revoke(kind: Kind, secret: &Secret) {
    let Some((p, url)) = provider(kind).and_then(|p| p.revoke.map(|u| (p, u))) else { return };
    let Ok(client) = http() else { return };
    let req = if p.kind == Kind::Google {
        let token = if secret.refresh.is_empty() { &secret.access } else { &secret.refresh };
        client.post(url).header("Content-Type", "application/x-www-form-urlencoded").body(form_encode(&[("token", token)]))
    } else {
        client.post(url).bearer_auth(&secret.access)
    };
    let _ = req.send().await;
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncWriteExt;

    fn page() -> AuthPageText {
        serde_json::from_value(serde_json::json!({ "lang": "", "okTitle": "", "okText": "", "okPixel": "", "failTitle": "", "failText": "", "failPixel": "", "close": "" })).unwrap()
    }

    async fn ask(addr: std::net::SocketAddr, target: &str) {
        let mut s = TcpStream::connect(addr).await.unwrap();
        s.write_all(format!("GET {target} HTTP/1.1\r\nHost: localhost\r\n\r\n").as_bytes()).await.unwrap();
        let mut out = Vec::new();
        let _ = s.read_to_end(&mut out).await;
    }

    #[tokio::test]
    async fn only_right_path_and_state_give_the_code() {
        let doors = Doors::open(0).await.unwrap();
        let addr = doors.v4.local_addr().unwrap();
        let text = page();
        let visits = async {
            ask(addr, "/?code=bad&state=st").await;
            ask(addr, "/callback?code=bad&state=other").await;
            ask(addr, "/callback?code=good&state=st").await;
        };
        let (code, ()) = tokio::join!(wait_for_code(&doors, "/callback", "st", &text), visits);
        assert_eq!(code.unwrap(), "good");
    }

    #[test]
    fn browser_gets_challenge_not_verifier() {
        let p = Provider {
            kind: Kind::Dropbox,
            client_id: "app",
            client_secret: Some("hidden"),
            authorize: "https://example.com/go",
            token: "",
            revoke: None,
            back: Back::AnyPort,
            scope: "one two",
            extra: &[("token_access_type", "offline")],
        };
        let url = authorize_url(&p, "http://localhost:47823/callback", "st", "verifier-text");
        let query = url.strip_prefix("https://example.com/go?").unwrap();
        assert_eq!(query_param(query, "redirect_uri").as_deref(), Some("http://localhost:47823/callback"));
        assert_eq!(query_param(query, "state").as_deref(), Some("st"));
        assert_eq!(query_param(query, "code_challenge_method").as_deref(), Some("S256"));
        assert_eq!(query_param(query, "code_challenge"), Some(URL_SAFE_NO_PAD.encode(Sha256::digest(b"verifier-text"))));
        assert_eq!(query_param(query, "token_access_type").as_deref(), Some("offline"));
        assert!(!url.contains("verifier-text") && !url.contains("hidden"));
    }

    #[tokio::test]
    async fn busy_port_is_told() {
        let held = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = held.local_addr().unwrap().port();
        assert_eq!(Doors::open(port).await.err().as_deref(), Some(PORT_BUSY));
    }

    #[test]
    fn typed_code_is_cleaned() {
        assert_eq!(clean_code(" 1234567 \n", "st").as_deref(), Some("1234567"));
        assert_eq!(clean_code("https://oauth.yandex.ru/verification_code?code=ab12&state=st", "st").as_deref(), Some("ab12"));
        assert!(clean_code("https://oauth.yandex.ru/verification_code?code=ab12&state=no", "st").is_none());
        assert!(clean_code("", "st").is_none());
        assert!(clean_code("привет мир", "st").is_none());
    }

    #[tokio::test]
    async fn wrong_paste_keeps_waiting() {
        let rx = expect_typing("st").unwrap();
        assert_eq!(type_code("не код").err().as_deref(), Some(NOT_A_CODE));
        type_code("7654321").unwrap();
        assert_eq!(rx.await.unwrap(), "7654321");
        assert!(type_code("7654321").is_err());
    }
}
