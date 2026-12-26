use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4};
use std::time::Duration;

use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::UdpSocket;

const GROUP: Ipv4Addr = Ipv4Addr::new(224, 0, 2, 60);
const PORT: u16 = 4445;
const OURS: &str = "BMLauncher: ";
const BEACON_EVERY: Duration = Duration::from_millis(1500);

fn between<'a>(text: &'a str, open: &str, close: &str) -> Option<&'a str> {
    let rest = &text[text.find(open)? + open.len()..];
    Some(&rest[..rest.find(close)?])
}

pub fn announced_port(packet: &[u8]) -> Option<u16> {
    let text = std::str::from_utf8(packet).ok()?;
    if between(text, "[MOTD]", "[/MOTD]").is_some_and(|motd| motd.starts_with(OURS)) {
        return None;
    }
    let place = between(text, "[AD]", "[/AD]")?.trim();
    let port = place.rsplit(':').next()?.parse().ok()?;
    (port != 0).then_some(port)
}

fn is_local(ip: IpAddr) -> bool {
    std::net::UdpSocket::bind(SocketAddr::new(ip, 0)).is_ok()
}

pub struct Watcher(UdpSocket);

impl Watcher {
    pub fn open() -> Result<Self, String> {
        let build = || -> std::io::Result<UdpSocket> {
            let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
            socket.set_reuse_address(true)?;
            #[cfg(unix)]
            socket.set_reuse_port(true)?;
            socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, PORT).into())?;
            socket.join_multicast_v4(&GROUP, &Ipv4Addr::UNSPECIFIED)?;
            socket.set_nonblocking(true)?;
            UdpSocket::from_std(socket.into())
        };
        build().map(Self).map_err(|e| format!("Не вышло следить за открытым миром: {e}"))
    }

    pub async fn next(&self) -> Option<u16> {
        let mut packet = [0u8; 2048];
        let (size, from) = self.0.recv_from(&mut packet).await.ok()?;
        announced_port(&packet[..size]).filter(|_| is_local(from.ip()))
    }
}

pub fn announcement(world: &str, port: u16) -> String {
    let shown: String = world.chars().filter(|c| !c.is_control() && !matches!(c, '[' | ']' | '§')).take(48).collect();
    format!("[MOTD]{OURS}{shown}[/MOTD][AD]{port}[/AD]")
}

pub async fn beacon(world: String, port: u16) {
    let Ok(socket) = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).await else { return };
    let _ = socket.set_multicast_ttl_v4(0);
    let _ = socket.set_multicast_loop_v4(true);
    let text = announcement(&world, port);
    loop {
        let _ = socket.send_to(text.as_bytes(), (GROUP, PORT)).await;
        tokio::time::sleep(BEACON_EVERY).await;
    }
}
