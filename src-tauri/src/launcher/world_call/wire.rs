use std::net::SocketAddr;

use iroh::endpoint::{presets, Connection, PortmapperConfig, RecvStream, SendStream};
use iroh::{Endpoint, SecretKey};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use super::gifts;
use super::link::Way;
use super::recipe::Recipe;
use crate::launcher::launcher_log;

pub const ALPN: &[u8] = b"bmlauncher/world/1";
pub const LINE_EVERY: std::time::Duration = std::time::Duration::from_secs(3);
pub const HELLO_LIMIT: usize = 4 * 1024;
pub const REPLY_LIMIT: usize = 2 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
pub struct Hello {
    pub secret: String,
    pub nick: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reply {
    Welcome(Box<Recipe>),
    StaleLink,
    Refused,
    Full,
}

pub fn new_key() -> SecretKey {
    use rand::RngCore;
    let mut key = [0u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut key);
    SecretKey::from_bytes(&key)
}

pub async fn endpoint(way: Way) -> Result<Endpoint, String> {
    endpoint_as(way, new_key()).await
}

pub async fn endpoint_as(way: Way, key: SecretKey) -> Result<Endpoint, String> {
    let plain = Endpoint::builder(presets::N0).secret_key(key).alpns(vec![ALPN.to_vec(), gifts::ALPN.to_vec()]);
    let made = match way {
        Way::Private => plain.clear_ip_transports().portmapper_config(PortmapperConfig::Disabled),
        Way::Direct => plain,
        Way::Home => return Err("Домашняя связь уже открыта списком друзей".into()),
    };
    made.bind()
        .await
        .map_err(|e| format!("Не вышло подготовить связь с другом: {e}"))
}

pub async fn send<T: Serialize>(to: &mut SendStream, value: &T) -> Result<(), String> {
    let body = serde_json::to_vec(value).map_err(|e| e.to_string())?;
    let len = u32::try_from(body.len()).map_err(|e| e.to_string())?;
    to.write_all(&len.to_be_bytes()).await.map_err(|e| e.to_string())?;
    to.write_all(&body).await.map_err(|e| e.to_string())
}

pub async fn receive<T: DeserializeOwned>(from: &mut RecvStream, limit: usize) -> Result<T, String> {
    let len = from.read_u32().await.map_err(|e| e.to_string())? as usize;
    if len > limit {
        return Err("Слишком длинное сообщение".into());
    }
    let mut body = vec![0u8; len];
    from.read_exact(&mut body).await.map_err(|e| e.to_string())?;
    serde_json::from_slice(&body).map_err(|e| e.to_string())
}

pub async fn bridge(mut game: TcpStream, send: SendStream, recv: RecvStream) {
    let _ = game.set_nodelay(true);
    let mut far = tokio::io::join(recv, send);
    let _ = tokio::io::copy_bidirectional(&mut game, &mut far).await;
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub relay: bool,
    pub ping: u64,
}

pub fn line_now(connection: &Connection) -> Option<Line> {
    if connection.close_reason().is_some() {
        return None;
    }
    connection.paths().iter().find(|p| p.is_selected()).map(|p| Line { relay: p.is_relay(), ping: p.rtt().as_millis() as u64 })
}

pub async fn note_line(connection: Connection, who: String) {
    let mut last: Option<Line> = None;
    loop {
        if let Some(line) = line_now(&connection) {
            let Line { relay, ping } = line;
            let news = last.is_none_or(|was| was.relay != relay || ping > was.ping * 2 + 50 || was.ping > ping * 2 + 50);
            if news {
                let way = if relay { "через посредника" } else { "напрямую" };
                launcher_log::append_line(&format!("Мир друга: связь с {who} {way}, задержка {ping} мс"));
                last = Some(line);
            }
        }
        tokio::select! {
            reason = connection.closed() => {
                launcher_log::append_line(&format!("Мир друга: связь с {who} закрыта — {reason}"));
                return;
            }
            () = tokio::time::sleep(LINE_EVERY) => {}
        }
    }
}

pub fn same_computer(peer: SocketAddr, local: SocketAddr) -> bool {
    peer.ip().is_loopback() || peer.ip() == local.ip()
}

pub fn clean_nick(raw: &str) -> String {
    raw.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(16).collect()
}
