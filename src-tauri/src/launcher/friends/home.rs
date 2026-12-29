use super::{Friends, Reply, Request, INVALID, PROTOCOL};
use crate::launcher::{launcher_log, world_call};
use iroh::{
    endpoint::{presets, Connection, PortmapperConfig},
    Endpoint, EndpointAddr, EndpointId, SecretKey,
};
use sha2::{Digest, Sha256};
use socket2::{Domain, Protocol, SockRef, Socket, Type};
use std::{
    collections::{BTreeSet, HashMap},
    net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4},
    sync::{Arc, Mutex, MutexGuard},
    time::{Duration, Instant},
};
use tokio::{net::UdpSocket, sync::Semaphore, time::timeout};

const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 66, 77);
const PORT: u16 = 47641;
const MAGIC: &[u8] = b"BMHOME1";
const NONCE: usize = 16;
const TAG: usize = 16;
const HEAD: usize = MAGIC.len() + 3 + NONCE;
const TAGS_AT_ONCE: usize = 32;
const EVERY: Duration = Duration::from_secs(15);
const ANSWERS: Duration = Duration::from_secs(3);
const FRESH: Duration = Duration::from_secs(50);
const GREET_EVERY: Duration = Duration::from_secs(10);
const REACH: Duration = Duration::from_secs(2);
const STUMBLE: Duration = Duration::from_millis(100);
const ROOM: usize = 32;

struct Near {
    place: SocketAddrV4,
    heard: Instant,
    greeted: Option<Instant>,
    ready: bool,
}

pub(super) struct Home {
    endpoint: Endpoint,
    near: Mutex<HashMap<EndpointId, Near>>,
}

fn tag(nonce: &[u8], port: u16, from: &EndpointId, to: &EndpointId) -> [u8; TAG] {
    let mut hash = Sha256::new();
    hash.update(MAGIC);
    hash.update(nonce);
    hash.update(port.to_be_bytes());
    hash.update(from.as_bytes());
    hash.update(to.as_bytes());
    let mut out = [0; TAG];
    out.copy_from_slice(&hash.finalize()[..TAG]);
    out
}

fn packets(call: bool, port: u16, me: &EndpointId, friends: &[EndpointId]) -> Vec<Vec<u8>> {
    friends
        .chunks(TAGS_AT_ONCE)
        .map(|some| {
            let nonce: [u8; NONCE] = rand::random();
            let mut packet = MAGIC.to_vec();
            packet.push(u8::from(call));
            packet.extend(port.to_be_bytes());
            packet.extend(nonce);
            let tags: BTreeSet<_> = some.iter().map(|to| tag(&nonce, port, me, to)).collect();
            packet.extend(tags.into_iter().flatten());
            packet
        })
        .collect()
}

fn recognise(packet: &[u8], me: &EndpointId, friends: &[EndpointId]) -> Option<(EndpointId, u16, bool)> {
    if packet.len() < HEAD + TAG || !packet.starts_with(MAGIC) {
        return None;
    }
    let (head, tags) = packet.split_at(HEAD);
    let call = head[MAGIC.len()] == 1;
    let port = u16::from_be_bytes([head[MAGIC.len() + 1], head[MAGIC.len() + 2]]);
    let nonce = &head[MAGIC.len() + 3..];
    let from = friends.iter().find(|from| {
        let wanted = tag(nonce, port, from, me);
        tags.chunks_exact(TAG).any(|t| t == wanted)
    })?;
    (port != 0).then_some((*from, port, call))
}

fn at_home(ip: Ipv4Addr) -> bool {
    ip.is_private() || ip.is_link_local()
}

impl Home {
    pub(super) async fn open(key: SecretKey, place: SocketAddrV4) -> Result<Arc<Self>, String> {
        let endpoint = Endpoint::builder(presets::N0DisableRelay)
            .clear_address_lookup()
            .secret_key(key)
            .alpns(vec![PROTOCOL.to_vec(), world_call::ALPN.to_vec(), world_call::GIFTS_ALPN.to_vec()])
            .clear_ip_transports()
            .portmapper_config(PortmapperConfig::Disabled)
            .bind_addr(SocketAddr::V4(place))
            .map_err(|e| e.to_string())?
            .bind()
            .await
            .map_err(|e| e.to_string())?;
        Ok(Arc::new(Self { endpoint, near: Mutex::default() }))
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<EndpointId, Near>> {
        self.near.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn port(&self) -> Option<u16> {
        self.endpoint.bound_sockets().first().map(SocketAddr::port)
    }

    fn alone(&self) -> bool {
        self.endpoint.bound_sockets().first().is_some_and(|a| a.ip().is_loopback())
    }

    fn inside(&self, ip: Ipv4Addr) -> bool {
        at_home(ip) || (self.alone() && ip.is_loopback())
    }

    fn places(&self) -> BTreeSet<Ipv4Addr> {
        if self.alone() {
            return BTreeSet::from([Ipv4Addr::LOCALHOST]);
        }
        self.endpoint
            .addr()
            .ip_addrs()
            .filter_map(|a| match a.ip() {
                IpAddr::V4(ip) if at_home(ip) => Some(ip),
                _ => None,
            })
            .collect()
    }

    fn heard(&self, id: EndpointId, place: SocketAddrV4) -> bool {
        let mut near = self.lock();
        let known = near.entry(id).or_insert(Near { place, heard: Instant::now(), greeted: None, ready: false });
        if known.place != place {
            *known = Near { place, heard: Instant::now(), greeted: None, ready: false };
        }
        known.heard = Instant::now();
        let greet = known.greeted.is_none_or(|at| at.elapsed() > GREET_EVERY);
        if greet {
            known.greeted = Some(Instant::now());
        }
        greet
    }

    fn mark(&self, id: &EndpointId, ready: bool) {
        if let Some(near) = self.lock().get_mut(id) {
            if ready && !near.ready {
                launcher_log::append_line("Друзья: компьютер друга рядом, в этой же сети");
            }
            near.ready = ready;
        }
    }

    fn address(&self, id: &EndpointId, only_ready: bool) -> Option<EndpointAddr> {
        let near = self.lock();
        let found = near.get(id).filter(|n| n.heard.elapsed() < FRESH && (n.ready || !only_ready))?;
        Some(EndpointAddr::new(*id).with_ip_addr(SocketAddr::V4(found.place)))
    }

    async fn connect(&self, id: &EndpointId, only_ready: bool) -> Option<Connection> {
        let address = self.address(id, only_ready)?;
        let made = timeout(REACH, self.endpoint.connect(address, PROTOCOL)).await.ok().and_then(Result::ok);
        self.mark(id, made.is_some());
        made
    }

    fn ears(&self) -> std::io::Result<UdpSocket> {
        let place = if self.alone() { Ipv4Addr::LOCALHOST } else { Ipv4Addr::UNSPECIFIED };
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?;
        #[cfg(unix)]
        socket.set_reuse_port(true)?;
        socket.bind(&SocketAddrV4::new(place, PORT).into())?;
        socket.set_nonblocking(true)?;
        UdpSocket::from_std(socket.into())
    }
}

impl Friends {
    async fn callers(&self) -> Vec<EndpointId> {
        let state = self.state.lock().await;
        if state.retired || state.book.profile.offline() {
            return Vec::new();
        }
        state.book.contacts.keys().filter_map(|id| id.parse().ok()).collect()
    }

    pub(super) async fn keep_home(self: Arc<Self>) {
        let mut complained = false;
        loop {
            if !self.callers().await.is_empty() {
                match self.live_at_home().await {
                    Ok(()) => complained = false,
                    Err(e) if !complained => {
                        complained = true;
                        launcher_log::append_line(&format!("Друзья: поиск в домашней сети не включился — {e}"));
                    }
                    Err(_) => {}
                }
            }
            tokio::time::sleep(EVERY).await;
        }
    }

    pub(super) fn settle(self: &Arc<Self>, home: Arc<Home>) {
        if self.home.set(home.clone()).is_ok() {
            tokio::spawn(self.clone().receive_home(home));
        }
    }

    async fn live_at_home(self: &Arc<Self>) -> Result<(), String> {
        if self.home.get().is_none() {
            let home = Home::open(self.endpoint.secret_key().clone(), SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, 0)).await?;
            self.settle(home);
        }
        let home = self.home.get().ok_or(INVALID)?;
        let ears = home.ears().map_err(|e| e.to_string())?;
        let mut joined = BTreeSet::new();
        let mut beat = tokio::time::interval(EVERY);
        beat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut packet = [0; 2048];
        loop {
            tokio::select! {
                _ = beat.tick() => {
                    if self.callers().await.is_empty() {
                        return Ok(());
                    }
                    let places = home.places();
                    joined.retain(|ip| places.contains(ip));
                    for ip in places {
                        if !joined.contains(&ip) && ears.join_multicast_v4(GROUP, ip).is_ok() {
                            joined.insert(ip);
                        }
                        tokio::spawn(self.clone().shout(home.clone(), ip));
                    }
                }
                got = ears.recv_from(&mut packet) => {
                    match got {
                        Ok((size, from)) => self.hear(home, &ears, &packet[..size], from).await,
                        Err(_) => tokio::time::sleep(STUMBLE).await,
                    }
                }
            }
        }
    }

    async fn shout(self: Arc<Self>, home: Arc<Home>, ip: Ipv4Addr) {
        let (Some(port), Ok(mouth)) = (home.port(), UdpSocket::bind((ip, 0)).await) else { return };
        let _ = SockRef::from(&mouth).set_multicast_if_v4(&ip);
        let _ = mouth.set_broadcast(true);
        for packet in packets(true, port, &self.endpoint.id(), &self.callers().await) {
            let _ = mouth.send_to(&packet, (GROUP, PORT)).await;
            let _ = mouth.send_to(&packet, (Ipv4Addr::BROADCAST, PORT)).await;
        }
        let _ = timeout(ANSWERS, async {
            let mut packet = [0; 2048];
            loop {
                match mouth.recv_from(&mut packet).await {
                    Ok((size, from)) => self.hear(&home, &mouth, &packet[..size], from).await,
                    Err(_) => tokio::time::sleep(STUMBLE).await,
                }
            }
        })
        .await;
    }

    async fn hear(self: &Arc<Self>, home: &Arc<Home>, socket: &UdpSocket, packet: &[u8], from: SocketAddr) {
        let IpAddr::V4(ip) = from.ip() else { return };
        if !home.inside(ip) {
            return;
        }
        let me = self.endpoint.id();
        let Some((friend, port, call)) = recognise(packet, &me, &self.callers().await) else { return };
        if call {
            if let Some(mine) = home.port() {
                for answer in packets(false, mine, &me, &[friend]) {
                    let _ = socket.send_to(&answer, from).await;
                }
            }
        }
        if home.heard(friend, SocketAddrV4::new(ip, port)) {
            let (service, home) = (self.clone(), home.clone());
            tokio::spawn(async move {
                if let Some(connection) = home.connect(&friend, false).await {
                    let _ = service.talk(&connection, &Request::Ping).await;
                }
            });
        }
    }

    pub(super) async fn ask_at_home(&self, id: &EndpointId, request: &Request, wait: Duration) -> Option<Result<Reply, String>> {
        let connection = self.home.get()?.connect(id, true).await?;
        let reply = timeout(wait, self.talk(&connection, request)).await.ok().flatten();
        Some(reply.ok_or_else(|| super::UNAVAILABLE.into()))
    }

    pub(super) async fn line_home(&self, id: &EndpointId) -> Option<Connection> {
        self.home.get()?.connect(id, true).await
    }

    async fn receive_home(self: Arc<Self>, home: Arc<Home>) {
        let slots = Arc::new(Semaphore::new(ROOM));
        while let Some(incoming) = home.endpoint.accept().await {
            let Ok(slot) = slots.clone().try_acquire_owned() else { continue };
            let (service, home) = (self.clone(), home.clone());
            tokio::spawn(async move {
                let _slot = slot;
                let Ok(Ok(connection)) = timeout(super::WAIT, incoming).await else { return };
                let friend = connection.remote_id();
                if !service.callers().await.contains(&friend) {
                    return connection.close(0u32.into(), b"stranger");
                }
                home.mark(&friend, true);
                if connection.alpn() == PROTOCOL {
                    let _ = timeout(Duration::from_secs(120), service.serve(connection)).await;
                } else {
                    world_call::receive_at_home(connection).await;
                }
            });
        }
    }

    pub(super) async fn home_reply(&self, id: &str) -> Reply {
        let Ok(guest) = id.parse::<EndpointId>() else { return Reply::No };
        let Some(welcome) = self.welcomes(id).await else { return Reply::No };
        let Some(code) = world_call::home_entry(self.endpoint.id()) else { return Reply::No };
        if welcome {
            world_call::let_in(id, guest);
        }
        Reply::Door(code)
    }

    pub(super) async fn home_door(&self, id: &EndpointId) -> Option<String> {
        let reply = self.ask_at_home(id, &Request::EnterHome, super::WAIT).await?;
        let Ok(Reply::Door(code)) = reply else { return None };
        world_call::is_home_of(&code, id).then_some(code)
    }

    pub(crate) async fn name_of(id: &EndpointId) -> Option<String> {
        Self::get().await.ok()?.state.lock().await.book.contacts.get(&id.to_string()).cloned()
    }

    pub(crate) async fn way_home(id: &EndpointId) -> Option<(Endpoint, EndpointAddr)> {
        let service = Self::get().await.ok()?;
        if !service.callers().await.contains(id) {
            return None;
        }
        let home = service.home.get()?;
        Some((home.endpoint.clone(), home.address(id, true)?))
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::local;
    use super::*;
    use std::fs;
    use world_call::wire::{self as world, Hello};

    fn id() -> EndpointId {
        world_call::new_key().public()
    }

    #[test]
    fn only_a_friend_recognises_the_call() {
        let (me, friend, stranger) = (id(), id(), id());
        let calls = packets(true, 4242, &friend, &[stranger, me]);
        assert_eq!(calls.len(), 1);
        assert_eq!(recognise(&calls[0], &me, &[stranger, friend]), Some((friend, 4242, true)));
        assert_eq!(recognise(&calls[0], &me, &[stranger]), None);
        assert_eq!(recognise(&calls[0], &id(), &[friend]), None);
        let mut moved = calls[0].clone();
        moved[MAGIC.len() + 1] ^= 1;
        assert_eq!(recognise(&moved, &me, &[friend]), None);
        for cut in 0..HEAD + TAG {
            assert_eq!(recognise(&calls[0][..cut], &me, &[friend]), None);
        }
        assert!(!calls[0].windows(32).any(|w| w == friend.as_bytes() || w == me.as_bytes()));
        let many: Vec<EndpointId> = (0..40).map(|_| id()).chain([me]).collect();
        let calls = packets(false, 1, &friend, &many);
        assert_eq!(calls.iter().filter_map(|c| recognise(c, &me, &[friend])).collect::<Vec<_>>(), [(friend, 1, false)]);
        assert!(calls.iter().all(|c| c.len() < 1200));
    }

    #[test]
    fn only_home_addresses_count() {
        for good in ["192.168.0.101", "10.1.2.3", "172.16.0.1", "169.254.1.1"] {
            assert!(at_home(good.parse().unwrap()), "{good}");
        }
        for bad in ["8.8.8.8", "172.32.0.1", "127.0.0.1", "0.0.0.0", "100.64.0.1"] {
            assert!(!at_home(bad.parse().unwrap()), "{bad}");
        }
    }

    async fn housed(service: &Arc<Friends>) -> Arc<Home> {
        let home = Home::open(service.endpoint.secret_key().clone(), "127.0.0.1:0".parse().unwrap()).await.unwrap();
        service.settle(home.clone());
        home
    }

    fn loopback(home: &Home) -> SocketAddrV4 {
        SocketAddrV4::new(Ipv4Addr::LOCALHOST, home.port().unwrap())
    }

    async fn meet(who: &Friends, whom: &Friends) {
        who.state.lock().await.update(&who.vault, whom.endpoint.id().to_string(), Some("Friend".into())).unwrap();
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn friend_enters_without_internet() {
        let _turn = world_call::ONE_HOST.lock().await;
        let (me, friend, stranger) = (local().await, local().await, local().await);
        let (my_home, his_home, far_home) = (housed(&me).await, housed(&friend).await, housed(&stranger).await);
        meet(&me, &friend).await;
        meet(&friend, &me).await;
        meet(&stranger, &friend).await;
        let (mine, his) = (me.endpoint.id(), friend.endpoint.id());
        let short = Duration::from_secs(5);

        assert!(me.ask_at_home(&his, &Request::Ping, short).await.is_none());
        assert!(my_home.heard(his, loopback(&his_home)));
        assert!(!my_home.heard(his, loopback(&his_home)));
        assert!(me.ask_at_home(&his, &Request::Ping, short).await.is_none());
        assert!(my_home.connect(&his, false).await.is_some());
        assert!(matches!(me.exchange(his, Request::Ping).await, Ok(Reply::Online)));

        far_home.heard(his, loopback(&his_home));
        far_home.mark(&his, true);
        assert!(!matches!(stranger.ask_at_home(&his, &Request::Ping, short).await, Some(Ok(_))));

        assert!(me.home_door(&his).await.is_none());
        let (host, visit) = world_call::busy_world().await;
        visit.leave().await;
        world_call::pretend(Some(host.clone()));
        friend.set_welcome(&mine.to_string(), true).await.unwrap();
        let code = me.home_door(&his).await.unwrap();
        assert!(code.contains("code=h"));
        assert!(!world_call::is_home_of(&code, &mine));

        let line = my_home.endpoint.connect(my_home.address(&his, true).unwrap(), world_call::ALPN).await.unwrap();
        let (mut send, mut recv) = line.open_bi().await.unwrap();
        let hello = Hello { secret: "0".repeat(32), nick: "Me".into() };
        world::send(&mut send, &hello).await.unwrap();
        assert!(matches!(world::receive::<world::Reply>(&mut recv, world::REPLY_LIMIT).await, Ok(world::Reply::StaleLink)));

        let visit = world_call::Visit::knock_home(my_home.endpoint.clone(), my_home.address(&his, true).unwrap(), &code, "Me").await.unwrap();
        assert!(visit.way().await.is_some());
        visit.leave().await;
        assert!(matches!(me.exchange(his, Request::Ping).await, Ok(Reply::Online)));

        let visit = world_call::Visit::knock_home(my_home.endpoint.clone(), my_home.address(&his, true).unwrap(), &code, "Me").await.unwrap();
        host.stop().await;
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert!(visit.way().await.is_some_and(|w| w.line.is_none()));
        world_call::pretend(None);
        assert!(me.home_door(&his).await.is_none());

        friend.state.lock().await.book.profile.presence = super::super::profile::Presence::Offline;
        assert!(!matches!(me.ask_at_home(&his, &Request::Ping, short).await, Some(Ok(Reply::Online))));
        for one in [&me, &friend, &stranger] {
            let _ = fs::remove_file(&one.vault.0);
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn friends_find_each_other_by_themselves() {
        let (me, friend) = (local().await, local().await);
        let _homes = (housed(&me).await, housed(&friend).await);
        meet(&me, &friend).await;
        meet(&friend, &me).await;
        let (mine, his) = (me.endpoint.id(), friend.endpoint.id());
        let tasks = [tokio::spawn(me.clone().keep_home()), tokio::spawn(friend.clone().keep_home())];
        let short = Duration::from_secs(5);
        let found = async {
            loop {
                let there = me.ask_at_home(&his, &Request::Ping, short).await;
                let back = friend.ask_at_home(&mine, &Request::Ping, short).await;
                if matches!((there, back), (Some(Ok(Reply::Online)), Some(Ok(Reply::Online)))) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        };
        assert!(timeout(Duration::from_secs(20), found).await.is_ok());
        for task in tasks {
            task.abort();
        }
        for one in [&me, &friend] {
            let _ = fs::remove_file(&one.vault.0);
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn friends_talk_without_internet() {
        let _turn = super::super::tests::ONE_TALK.lock().await;
        let (me, friend) = (local().await, local().await);
        let (my_home, his_home) = (housed(&me).await, housed(&friend).await);
        meet(&me, &friend).await;
        meet(&friend, &me).await;
        let his = friend.endpoint.id();
        my_home.heard(his, loopback(&his_home));
        assert!(my_home.connect(&his, false).await.is_some());
        let ((a, mut mine), (b, mut theirs)) = (super::super::tests::earpiece(), super::super::tests::earpiece());
        let caller = me.clone();
        let call = tokio::spawn(async move { caller.call(his.into(), "a".into(), false, a).await });
        timeout(Duration::from_secs(20), async {
            let token = super::super::tests::take_call(&friend, b).await;
            super::super::tests::crowd(&mut mine, 1).await;
            super::super::tests::crowd(&mut theirs, 1).await;
            me.audio("a", vec![8]).await.unwrap();
            assert_eq!(super::super::tests::sound(&mut theirs).await, [8]);
            friend.audio(&token, vec![9]).await.unwrap();
            assert_eq!(super::super::tests::sound(&mut mine).await, [9]);
            me.state.lock().await.finish("a");
            call.await.unwrap().unwrap();
            while Friends::in_call() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        for one in [&me, &friend] {
            let _ = fs::remove_file(&one.vault.0);
        }
    }
}
