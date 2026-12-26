use std::net::SocketAddr;

use iroh::endpoint::{presets, PortmapperConfig, RecvStream, SendStream};
use iroh::Endpoint;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use tokio::io::AsyncReadExt;
use tokio::net::TcpStream;

use super::link::Way;
use super::recipe::Recipe;

pub const ALPN: &[u8] = b"bmlauncher/world/1";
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

pub async fn endpoint(way: Way) -> Result<Endpoint, String> {
    let plain = Endpoint::builder(presets::N0).alpns(vec![ALPN.to_vec()]);
    let made = match way {
        Way::Private => plain.clear_ip_transports().portmapper_config(PortmapperConfig::Disabled),
        Way::Direct => plain,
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

pub fn same_computer(peer: SocketAddr, local: SocketAddr) -> bool {
    peer.ip().is_loopback() || peer.ip() == local.ip()
}

pub fn clean_nick(raw: &str) -> String {
    raw.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').take(16).collect()
}
