use std::collections::HashSet;
use std::net::IpAddr;
use std::path::Path;
use std::thread;
use std::time::{Duration, Instant};

use crate::launcher::discord::links::{self, Link};
use crate::launcher::discord::service;
use crate::launcher::{home, server_list};

const POLL: Duration = Duration::from_secs(4);
const GIVE_UP: Duration = Duration::from_secs(45);
const DEFAULT_PORT: u16 = 25565;

#[derive(Debug, Clone, PartialEq)]
pub enum Place {
    Named(String),
    Unnamed,
}

#[derive(Debug, PartialEq)]
enum Event {
    Joined { host: String, port: u16 },
    Left,
}

fn message(line: &str) -> &str {
    line.split_once("]: ").map_or(line, |(_, text)| text).trim()
}

fn event(line: &str) -> Option<Event> {
    let text = message(line);
    if let Some(rest) = text.strip_prefix("Connecting to ") {
        let (host, port) = rest.rsplit_once(", ")?;
        let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
        let clean = !host.is_empty() && host.len() <= 255 && !host.contains(|c: char| c.is_whitespace() || c.is_control() || c == '/');
        return clean.then_some(Event::Joined { host, port: port.parse().ok()? });
    }
    let left = text.starts_with("Couldn't connect to server")
        || text.starts_with("Client disconnected with reason")
        || text.starts_with("Starting integrated minecraft server");
    left.then_some(Event::Left)
}

fn ip_of(host: &str) -> Option<IpAddr> {
    let bare = host.trim_matches(|c| c == '[' || c == ']');
    let bare = bare.split('%').next().unwrap_or(bare);
    bare.parse::<IpAddr>().ok().map(|ip| ip.to_canonical())
}

pub(crate) fn joined(line: &str) -> Option<(String, u16)> {
    match event(line)? {
        Event::Joined { host, port } => Some((host, port)),
        Event::Left => None,
    }
}

pub(crate) fn is_local(host: &str) -> bool {
    match ip_of(host) {
        Some(IpAddr::V4(ip)) => ip.is_loopback() || ip.is_private() || ip.is_link_local() || ip.octets()[0] == 0,
        Some(IpAddr::V6(ip)) => ip.is_loopback() || ip.is_unspecified() || ip.is_unique_local() || ip.is_unicast_link_local(),
        None => {
            let home = [".localhost", ".localdomain", ".local", ".lan", ".home", ".internal", ".home.arpa"];
            !host.contains('.') || home.iter().any(|end| host.ends_with(end)) || host.bytes().all(|b| b.is_ascii_digit() || b == b'.')
        }
    }
}

fn looks_like_address(name: &str) -> bool {
    name.split(|c: char| !(c.is_ascii_hexdigit() || c == '.' || c == ':'))
        .any(|word| word.parse::<IpAddr>().is_ok() || word.rsplit_once(':').is_some_and(|(ip, _)| ip.parse::<IpAddr>().is_ok()))
}

fn without_colors(name: &str) -> String {
    let mut out = String::new();
    let mut chars = name.chars();
    while let Some(c) = chars.next() {
        if c == '§' {
            chars.next();
        } else if !c.is_control() {
            out.push(c);
        }
    }
    out.trim().to_string()
}

fn place(host: &str, port: u16, list: &[(String, String)]) -> Place {
    let address = format!("{host}:{port}");
    let mut listed = list.iter().filter(|(_, ip)| server_list::same_server(ip, &address)).peekable();
    if listed.peek().is_some() && ip_of(host).is_none() {
        return Place::Named(if port == DEFAULT_PORT { host.to_string() } else { address });
    }
    listed
        .map(|(name, _)| without_colors(name))
        .find(|name| !name.is_empty() && !name.eq_ignore_ascii_case(host) && !looks_like_address(name))
        .map_or(Place::Unnamed, Place::Named)
}

pub fn on_line(pid: u32, game_dir: &Path, line: &str) {
    match event(line) {
        Some(Event::Joined { host, .. }) if is_local(&host) => service::left(pid, None),
        Some(Event::Joined { host, port }) => {
            let place = place(&host, port, &server_list::visible(game_dir));
            if let Some(visit) = service::joined(pid, place) {
                let before = if wanted() { links::of(pid).unwrap_or_default() } else { HashSet::new() };
                thread::spawn(move || follow(pid, visit, port, before));
            }
        }
        Some(Event::Left) => service::left(pid, None),
        None => {}
    }
}

fn wanted() -> bool {
    home::load_home().is_ok_and(|h| h.discord_show_server && !h.discord_rich_presence_disabled)
}

struct Trail {
    port: u16,
    before: HashSet<Link>,
    ours: HashSet<Link>,
    misses: u8,
    anything: bool,
}

impl Trail {
    fn new(port: u16, before: HashSet<Link>) -> Self {
        Self { port, anything: !before.is_empty(), before, ours: HashSet::new(), misses: 0 }
    }

    fn gone(&mut self, now: &HashSet<Link>, waited: Duration) -> bool {
        self.anything |= !now.is_empty();
        if self.ours.is_empty() {
            self.ours = now.iter().filter(|l| l.remote == self.port).copied().collect();
            if self.ours.is_empty() {
                self.ours = now.difference(&self.before).filter(|l| !matches!(l.remote, 80 | 443)).copied().collect();
            }
            return self.ours.is_empty() && self.anything && waited >= GIVE_UP;
        }
        self.misses = if self.ours.is_disjoint(now) { self.misses + 1 } else { 0 };
        self.misses >= 2
    }
}

fn follow(pid: u32, visit: u64, port: u16, before: HashSet<Link>) {
    let mut trail = Trail::new(port, before);
    let mut since = Instant::now();
    loop {
        thread::sleep(POLL);
        if !service::still_there(pid, visit) {
            return;
        }
        if !wanted() {
            since = Instant::now();
            continue;
        }
        let Some(now) = links::of(pid) else { return };
        if trail.gone(&now, since.elapsed()) {
            service::left(pid, Some(visit));
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn joined(host: &str, port: u16) -> Option<Event> {
        Some(Event::Joined { host: host.into(), port })
    }

    #[test]
    fn reads_joins_and_leaves_but_not_chat() {
        assert_eq!(event("[12:00:01] [Render thread/INFO]: Connecting to MC.Example.org., 25565"), joined("mc.example.org", 25565));
        assert_eq!(event("[12:00:01] [Render thread/INFO] [minecraft/ConnectScreen]: Connecting to play.example.org, 25570"), joined("play.example.org", 25570));
        assert_eq!(event("[12:00:01] [Render thread/INFO]: [CHAT] <Bob> Connecting to evil.example, 25565"), None);
        assert_eq!(event("[12:00:01] [Render thread/INFO]: [CHAT] [Bob]: Connecting to evil.example, 25565"), None);
        assert_eq!(event("[12:00:01] [main/INFO]: Connecting to https://api.example.org"), None);
        assert_eq!(event("[12:00:01] [Server thread/INFO]: Starting integrated minecraft server version 1.21"), Some(Event::Left));
        assert_eq!(event("[12:00:01] [Server Connector #1/ERROR]: Couldn't connect to server"), Some(Event::Left));
        assert_eq!(event("[12:00:01] [Render thread/WARN]: Client disconnected with reason: Disconnected"), Some(Event::Left));
    }

    #[test]
    fn an_ip_never_gets_out() {
        let known = [
            ("Мой".to_string(), "mc.example.org".to_string()),
            ("Мой второй".to_string(), "MC.example.org:25570".to_string()),
            ("§aУ Васи".to_string(), "203.0.113.7".to_string()),
            ("сервер 203.0.113.8:25565".to_string(), "203.0.113.8:25565".to_string()),
        ];
        assert_eq!(place("mc.example.org", 25565, &known), Place::Named("mc.example.org".into()));
        assert_eq!(place("mc.example.org", 25570, &known), Place::Named("mc.example.org:25570".into()));
        assert_eq!(place("203.0.113.7", 25565, &known), Place::Named("У Васи".into()));
        assert_eq!(place("203.0.113.8", 25565, &known), Place::Unnamed);
        assert_eq!(place("203.0.113.9", 25565, &known), Place::Unnamed);
        assert_eq!(place("2001:db8::1", 25565, &known), Place::Unnamed);
    }

    #[test]
    fn local_games_are_not_servers() {
        for host in [
            "localhost", "127.0.0.1", "127.0.1.1", "127.1", "0.0.0.0", "192.168.0.5", "10.0.0.2", "172.16.3.4", "169.254.1.1",
            "::1", "[::1]", "0:0:0:0:0:0:0:1", "::ffff:127.0.0.1", "fe80::1%12", "fd00::5", "my-pc", "my-pc.local", "server.lan", "localhost.localdomain",
        ] {
            assert!(is_local(host), "{host}");
        }
        for host in ["mc.example.org", "203.0.113.7", "172.32.0.1", "2001:db8::1", "127.example.org"] {
            assert!(!is_local(host), "{host}");
        }
    }

    #[test]
    fn only_servers_from_the_list_are_named() {
        let list = [("Мой".to_string(), "mc.example.org".to_string())];
        assert_eq!(place("mc.example.org", 25565, &list), Place::Named("mc.example.org".into()));
        assert_eq!(place("mc.example.org", 25571, &list), Place::Unnamed);
        assert_eq!(place("back1.example.org", 25565, &list), Place::Unnamed);
        assert_eq!(place("node7.hosting.example", 25571, &list), Place::Unnamed);
        assert_eq!(place("mc.example.org", 25565, &[]), Place::Unnamed);
    }

    #[test]
    fn leaving_is_seen_by_the_connection() {
        let (site, game, srv) = (Link { local: 1, remote: 443 }, Link { local: 2, remote: 25565 }, Link { local: 3, remote: 40123 });
        let set = |links: &[Link]| links.iter().copied().collect::<HashSet<_>>();
        let soon = Duration::from_secs(4);

        let mut t = Trail::new(25565, set(&[site]));
        assert!(!t.gone(&set(&[site]), soon));
        assert!(!t.gone(&set(&[site, game]), soon));
        assert!(!t.gone(&set(&[site]), soon));
        assert!(!t.gone(&set(&[site, game]), soon));
        assert!(!t.gone(&set(&[site]), soon));
        assert!(t.gone(&set(&[site]), soon));

        let mut t = Trail::new(25565, set(&[site]));
        assert!(!t.gone(&set(&[srv]), soon));
        assert!(!t.gone(&set(&[]), soon));
        assert!(t.gone(&set(&[]), soon));

        let mut t = Trail::new(25565, set(&[site]));
        assert!(!t.gone(&set(&[site]), soon));
        assert!(t.gone(&set(&[site]), GIVE_UP));

        let mut t = Trail::new(25565, set(&[]));
        assert!(!t.gone(&set(&[]), GIVE_UP));
    }
}
