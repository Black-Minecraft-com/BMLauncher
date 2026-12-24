mod dropbox;
mod folder;
mod ftp;
mod google;
mod sftp;
mod webdav;
mod yandex;

use std::path::Path;
use std::time::Duration;

use super::config::{Kind, Storage};
use super::secrets::Secret;
use super::transfer::{LocalFile, Meter};
use crate::launcher::net::{self, Service};

pub use dropbox::Dropbox;
pub use folder::Folder;
pub use ftp::Ftp;
pub use google::Google;
pub use sftp::{check_key as sftp_key_ok, Sftp};
pub use webdav::WebDav;
pub use yandex::Yandex;

pub const APP_FOLDER: &str = "BM Launcher";
pub const PART: &str = ".part";
const CONNECT: Duration = Duration::from_secs(20);

pub const SPOILED: &str = "Копия дошла до хранилища с ошибкой — старые копии не трогаю";
pub const EXPIRED: &str = "Вход в хранилище больше не действует — подключи его заново";
pub const FULL: &str = "В хранилище закончилось место";
pub const DENIED: &str = "Хранилище не приняло логин или пароль";
pub const UNREACHABLE: &str = "Не получилось подключиться к хранилищу — проверь адрес и интернет";
pub const GONE: &str = "Этой копии в хранилище больше нет";

#[derive(Debug)]
pub enum Fault {
    Untrusted { fingerprint: String, changed: bool },
    Text(String),
}

impl Fault {
    pub fn net(e: &std::io::Error) -> Self {
        Self::Text(format!("Связь с хранилищем оборвалась: {e}"))
    }

    pub fn http(e: reqwest::Error) -> Self {
        if e.is_connect() || e.is_timeout() {
            return UNREACHABLE.into();
        }
        Self::Text(format!("Связь с хранилищем оборвалась: {}", e.without_url()))
    }

    pub fn status(code: u16) -> Self {
        match code {
            401 => EXPIRED.into(),
            404 => GONE.into(),
            507 => FULL.into(),
            _ => Self::Text(format!("Хранилище ответило ошибкой {code}")),
        }
    }
}

impl From<String> for Fault {
    fn from(s: String) -> Self {
        Self::Text(s)
    }
}

impl From<&str> for Fault {
    fn from(s: &str) -> Self {
        Self::Text(s.to_string())
    }
}

impl From<Fault> for String {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Text(s) => s,
            Fault::Untrusted { changed: true, .. } => "Отпечаток сервера изменился — проверь хранилище в настройках, копии пока не отправляю".into(),
            Fault::Untrusted { .. } => "Отпечаток сервера ещё не подтверждён — открой хранилище в настройках".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteFile {
    pub id: String,
    pub name: String,
    pub size: u64,
}

pub enum Remote {
    Folder(Folder),
    Sftp(Sftp),
    Ftp(Ftp),
    WebDav(WebDav),
    Google(Google),
    Dropbox(Dropbox),
    Yandex(Yandex),
}

pub(super) fn http(read_timeout: bool) -> Result<reqwest::ClientBuilder, String> {
    let builder = net::client_builder_as(Service::Backups, concat!("bm-launcher/", env!("CARGO_PKG_VERSION")))?.connect_timeout(CONNECT);
    Ok(if read_timeout { builder.read_timeout(Duration::from_secs(60)) } else { builder })
}

pub struct Http {
    pub quick: reqwest::Client,
    pub upload: reqwest::Client,
    pub token: String,
}

impl Http {
    pub fn new(token: &str) -> Result<Self, String> {
        Ok(Self {
            quick: http(true)?.build().map_err(|e| e.to_string())?,
            upload: http(false)?.build().map_err(|e| e.to_string())?,
            token: token.to_string(),
        })
    }
}

pub(super) async fn connect_tcp(host: &str, port: u16) -> Result<tokio::net::TcpStream, Fault> {
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    match tokio::time::timeout(CONNECT, tokio::net::TcpStream::connect((host, port))).await {
        Ok(Ok(s)) => {
            let _ = s.set_nodelay(true);
            Ok(s)
        }
        _ => Err(UNREACHABLE.into()),
    }
}

pub(super) fn segments(path: &str) -> Result<Vec<String>, String> {
    let parts: Vec<String> = path.split(['/', '\\']).map(str::trim).filter(|p| !p.is_empty() && *p != ".").map(str::to_string).collect();
    if parts.iter().any(|p| p == ".." || p.chars().any(char::is_control)) {
        return Err("Такая папка в хранилище не подойдёт".into());
    }
    Ok(if parts.is_empty() { vec![APP_FOLDER.to_string()] } else { parts })
}

impl Remote {
    pub async fn open(storage: &Storage, secret: &Secret) -> Result<Self, Fault> {
        Ok(match storage.kind {
            Kind::Folder => Self::Folder(Folder::open(&storage.path).await?),
            Kind::Sftp => Self::Sftp(Sftp::open(storage, secret).await?),
            Kind::Ftp | Kind::Ftps => Self::Ftp(Ftp::open(storage, secret).await?),
            Kind::Webdav => Self::WebDav(WebDav::open(storage, secret).await?),
            Kind::Google => Self::Google(Google::open(Http::new(&secret.access)?, google::API).await?),
            Kind::Dropbox => Self::Dropbox(Dropbox::open(Http::new(&secret.access)?, dropbox::API, dropbox::CONTENT)),
            Kind::Yandex => Self::Yandex(Yandex::open(Http::new(&secret.access)?, yandex::API)),
        })
    }

    pub async fn list(&mut self) -> Result<Vec<RemoteFile>, Fault> {
        match self {
            Self::Folder(r) => r.list().await,
            Self::Sftp(r) => r.list().await,
            Self::Ftp(r) => r.list().await,
            Self::WebDav(r) => r.list().await,
            Self::Google(r) => r.list().await,
            Self::Dropbox(r) => r.list().await,
            Self::Yandex(r) => r.list().await,
        }
    }

    pub async fn put(&mut self, name: &str, file: &LocalFile, meter: &Meter) -> Result<(), Fault> {
        match self {
            Self::Folder(r) => meter.watch(r.put(name, file, meter)).await,
            Self::Sftp(r) => meter.watch(r.put(name, file, meter)).await,
            Self::Ftp(r) => meter.watch(r.put(name, file, meter)).await,
            Self::WebDav(r) => meter.watch(r.put(name, file, meter)).await,
            Self::Google(r) => meter.watch(r.put(name, file, meter)).await,
            Self::Dropbox(r) => meter.watch(r.put(name, file, meter)).await,
            Self::Yandex(r) => meter.watch(r.put(name, file, meter)).await,
        }
    }

    pub async fn get(&mut self, file: &RemoteFile, dest: &Path, meter: &Meter) -> Result<(), Fault> {
        match self {
            Self::Folder(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::Sftp(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::Ftp(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::WebDav(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::Google(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::Dropbox(r) => meter.watch(r.get(&file.id, dest, meter)).await,
            Self::Yandex(r) => meter.watch(r.get(&file.id, dest, meter)).await,
        }
    }

    pub async fn delete(&mut self, id: &str) -> Result<(), Fault> {
        match self {
            Self::Folder(r) => r.delete(id).await,
            Self::Sftp(r) => r.delete(id).await,
            Self::Ftp(r) => r.delete(id).await,
            Self::WebDav(r) => r.delete(id).await,
            Self::Google(r) => r.delete(id).await,
            Self::Dropbox(r) => r.delete(id).await,
            Self::Yandex(r) => r.delete(id).await,
        }
    }
}
