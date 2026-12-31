use super::party::{Hub, Seat, Voice};
use super::{wire, Friends, Person, Reply, Request, State, PROTOCOL, WAIT};
use iroh::{
    endpoint::{Connection, RecvStream, SendStream},
    Endpoint, EndpointAddr, EndpointId,
};
use serde::Serialize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{
    sync::Arc,
    time::{Duration, Instant},
};
use tauri::ipc::Channel;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::oneshot,
    time::{interval, timeout},
};

const RING: Duration = Duration::from_secs(45);
const HUSH: Duration = Duration::from_secs(15);
const PUZZLED: Duration = Duration::from_secs(3);
const MOVE: Duration = Duration::from_secs(12);
const DIAL: Duration = Duration::from_secs(84);
pub(super) const MAX_FRAME: usize = 1275;
const MAX_PACKET: usize = 2048;
pub(super) const FAILED: &str = "voice.failed";
pub(super) const BUSY: &str = "voice.busy";
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

struct Conversation;

impl Conversation {
    fn begin() -> Self {
        ACTIVE.fetch_add(1, Ordering::SeqCst);
        Self
    }
}

impl Drop for Conversation {
    fn drop(&mut self) {
        ACTIVE.fetch_sub(1, Ordering::SeqCst);
    }
}

#[derive(Serialize)]
pub struct Caller {
    pub(super) token: String,
    direct: bool,
    person: Person,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Event {
    Live,
    Audio(u32, Vec<u8>),
    Party(Vec<Voice>),
    End,
}

type Answer = oneshot::Sender<(Channel<Event>, bool)>;

pub(super) struct Slot {
    peer: String,
    name: String,
    token: String,
    direct: bool,
    answer: Option<Answer>,
    hub: Arc<Hub>,
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.hub.close();
    }
}

impl Slot {
    pub(super) fn ringing(&self) -> Option<Caller> {
        self.answer.as_ref()?;
        Some(Caller {
            token: self.token.clone(),
            direct: self.direct,
            person: Person {
                id: self.peer.clone(),
                name: self.name.clone(),
            },
        })
    }
}

impl State {
    fn reserve(
        &mut self,
        peer: String,
        token: String,
        direct: bool,
        answer: Option<Answer>,
    ) -> Result<(Arc<Hub>, String), String> {
        let name = self.book.contacts.get(&peer).ok_or(FAILED)?.clone();
        if self.call.is_some() || (answer.is_some() && (self.book.profile.closed() || self.hushed(&peer))) {
            return Err(BUSY.into());
        }
        let hub = Hub::new();
        self.call = Some(Slot { peer, name: name.clone(), token, direct, answer, hub: hub.clone() });
        Ok((hub, name))
    }

    fn hushed(&self, peer: &str) -> bool {
        self.hush.as_ref().is_some_and(|(friend, until)| friend == peer && *until > Instant::now())
    }

    pub(super) fn hang_up_on(&mut self, friend: &str) {
        let Some(slot) = &self.call else { return };
        if slot.peer == friend && slot.hub.idle() {
            self.call = None;
        } else {
            slot.hub.cut(friend);
        }
    }

    pub(super) fn finish(&mut self, token: &str) {
        if self.call.as_ref().is_some_and(|slot| slot.token == token) {
            self.call = None;
        }
    }
}

struct Line {
    connection: Connection,
    send: SendStream,
    recv: RecvStream,
    party: bool,
    direct: Option<Road>,
}

struct Road {
    door: Endpoint,
    _first: (Connection, SendStream, RecvStream),
}

struct Moved {
    door: Endpoint,
    connection: Connection,
    send: SendStream,
    recv: RecvStream,
}

impl Moved {
    fn line(self, first: (Connection, SendStream, RecvStream), party: bool) -> Line {
        Line {
            connection: self.connection,
            send: self.send,
            recv: self.recv,
            party,
            direct: Some(Road {
                door: self.door,
                _first: first,
            }),
        }
    }
}

#[cfg(not(test))]
async fn door() -> Option<Endpoint> {
    Endpoint::builder(iroh::endpoint::presets::N0)
        .alpns(vec![PROTOCOL.to_vec()])
        .bind()
        .await
        .ok()
}

#[cfg(test)]
async fn door() -> Option<Endpoint> {
    Endpoint::builder(iroh::endpoint::presets::N0DisableRelay)
        .clear_address_lookup()
        .alpns(vec![PROTOCOL.to_vec()])
        .clear_ip_transports()
        .bind_addr("127.0.0.1:0")
        .ok()?
        .bind()
        .await
        .ok()
}

async fn located(door: &Endpoint) -> EndpointAddr {
    #[cfg(not(test))]
    let _ = timeout(Duration::from_secs(4), door.online()).await;
    door.addr()
}

async fn reach(addr: EndpointAddr, token: [u8; 16]) -> Option<Moved> {
    let door = door().await?;
    let connection = door.connect(addr, PROTOCOL).await.ok()?;
    let (mut send, mut recv) = connection.open_bi().await.ok()?;
    send.write_all(&token).await.ok()?;
    (recv.read_u8().await.ok()? == 1).then_some(Moved {
        door,
        connection,
        send,
        recv,
    })
}

async fn welcome(door: Endpoint, token: [u8; 16]) -> Option<Moved> {
    loop {
        let incoming = door.accept().await?;
        let met = timeout(MOVE, async {
            let connection = incoming.await.ok()?;
            let (mut send, mut recv) = connection.accept_bi().await.ok()?;
            let mut shown = [0; 16];
            recv.read_exact(&mut shown).await.ok()?;
            if shown != token {
                return None;
            }
            send.write_u8(1).await.ok()?;
            Some((connection, send, recv))
        })
        .await
        .ok()
        .flatten();
        if let Some((connection, send, recv)) = met {
            return Some(Moved {
                door,
                connection,
                send,
                recv,
            });
        }
    }
}

impl Line {
    fn plain(connection: Connection, send: SendStream, recv: RecvStream, party: bool) -> Self {
        Self {
            connection,
            send,
            recv,
            party,
            direct: None,
        }
    }

    async fn answer(
        connection: Connection,
        mut send: SendStream,
        mut recv: RecvStream,
        direct: bool,
        party: bool,
    ) -> Option<Self> {
        let door = if direct { door().await } else { None };
        let Some(door) = door else {
            wire::send(&mut send, &Reply::Answered).await.ok()?;
            return Some(Self::plain(connection, send, recv, party));
        };
        let token = rand::random::<[u8; 16]>();
        let addr = located(&door).await;
        wire::send(&mut send, &Reply::Direct { addr, token })
            .await
            .ok()?;
        let meeting = timeout(MOVE * 2, welcome(door, token));
        tokio::pin!(meeting);
        let mut met = None;
        let moved = timeout(MOVE * 2, async {
            tokio::select! {
                byte = recv.read_u8() => byte.ok(),
                guest = &mut meeting => {
                    met = Some(guest.ok().flatten());
                    recv.read_u8().await.ok()
                }
            }
        })
        .await
        .ok()??;
        if moved == 0 {
            return Some(Self::plain(connection, send, recv, party));
        }
        let guest = match met {
            Some(guest) => guest,
            None => meeting.await.ok().flatten(),
        }?;
        Some(guest.line((connection, send, recv), party))
    }

    async fn watch(connection: &Connection, hub: &Hub, number: u64) -> Option<()> {
        let mut last = None;
        let mut ticks = interval(Duration::from_secs(1));
        loop {
            ticks.tick().await;
            let now = connection
                .paths()
                .iter()
                .find(|path| path.is_selected())
                .map(|path| !path.is_relay());
            if let Some(direct) = now.filter(|_| now != last) {
                last = now;
                hub.straight(number, direct);
            }
        }
    }

    async fn transmit(mut send: SendStream, seat: &mut Seat) -> Option<()> {
        let mut heartbeat = interval(Duration::from_secs(3));
        loop {
            let packet = tokio::select! {
                biased;
                _ = &mut seat.cut => return None,
                news = seat.roster.changed() => {
                    news.ok()?;
                    seat.roster.borrow_and_update().clone()
                }
                packet = seat.frames.recv() => packet?,
                _ = heartbeat.tick() => Vec::new(),
            };
            send.write_u16(u16::try_from(packet.len()).ok()?).await.ok()?;
            send.write_all(&packet).await.ok()?;
        }
    }

    async fn receive(mut recv: RecvStream, hub: &Hub, number: u64, party: bool) -> Option<()> {
        let limit = if party { MAX_PACKET } else { MAX_FRAME };
        loop {
            let length = timeout(WAIT, recv.read_u16()).await.ok()?.ok()? as usize;
            if length > limit {
                return None;
            }
            if length == 0 {
                continue;
            }
            let mut packet = vec![0; length];
            timeout(WAIT, recv.read_exact(&mut packet))
                .await
                .ok()?
                .ok()?;
            hub.hear(number, packet)?;
        }
    }

    async fn run(self, hub: &Hub, friend: &str, name: &str) {
        let Some(mut seat) = hub.join(friend, name, self.party) else { return };
        let _conversation = Conversation::begin();
        let number = seat.number;
        tokio::select! {
            _ = hub.done() => {},
            _ = Self::transmit(self.send, &mut seat) => {},
            _ = Self::receive(self.recv, hub, number, self.party) => {},
            _ = Self::watch(&self.connection, hub, number) => {},
        }
        hub.leave(number);
        if let Some(road) = self.direct {
            tokio::spawn(async move { road.door.close().await });
        }
    }
}

impl Friends {
    pub(crate) fn in_call() -> bool {
        ACTIVE.load(Ordering::SeqCst) != 0
    }

    pub(super) async fn incoming(
        self: Arc<Self>,
        connection: Connection,
        mut send: SendStream,
        mut recv: RecvStream,
        direct: bool,
        party: bool,
    ) {
        let peer = connection.remote_id().to_string();
        let token = format!("{:032x}", rand::random::<u128>());
        let (answer, accepted) = oneshot::channel();
        let reserved = self.state.lock().await.reserve(peer.clone(), token.clone(), direct, Some(answer));
        let Ok((hub, name)) = reserved else {
            let _ = wire::send(&mut send, &Reply::No).await;
            let _ = send.finish();
            let _ = timeout(WAIT, send.stopped()).await;
            return;
        };
        let mut left = false;
        let events = tokio::select! {
            _ = hub.done() => None,
            _ = recv.read_u8() => {
                left = true;
                None
            }
            result = timeout(RING, accepted) => result.ok().and_then(Result::ok),
        };
        if let Some((events, hidden)) = events {
            hub.listen(events);
            let line = tokio::select! {
                _ = hub.done() => None,
                line = Line::answer(connection, send, recv, direct && !hidden, party) => line,
            };
            if let Some(line) = line {
                line.run(&hub, &peer, &name).await;
            }
        } else {
            if !left {
                self.state.lock().await.hush = Some((peer, Instant::now() + HUSH));
            }
            self.settle_call(&token, &hub).await;
            let _ = wire::send(&mut send, &Reply::No).await;
            let _ = send.finish();
            let _ = timeout(WAIT, send.stopped()).await;
        }
        self.settle_call(&token, &hub).await;
    }

    async fn settle_call(&self, token: &str, hub: &Hub) {
        let mut state = self.state.lock().await;
        if hub.idle() {
            state.finish(token);
        }
    }

    async fn dial(&self, addr: EndpointAddr, hidden: bool) -> Result<Line, String> {
        if let Some(line) = self.ask(addr.clone(), Request::Party { direct: !hidden }).await? {
            return Ok(line);
        }
        if !hidden {
            if let Some(line) = self.ask(addr.clone(), Request::Talk).await? {
                return Ok(line);
            }
        }
        self.ask(addr, Request::Call).await?.ok_or(FAILED.into())
    }

    async fn ask(&self, addr: EndpointAddr, request: Request) -> Result<Option<Line>, String> {
        let party = matches!(request, Request::Party { .. });
        let near = if party { self.line_home(&addr.id).await } else { None };
        let request = if near.is_some() { Request::Party { direct: false } } else { request };
        let connection = match near {
            Some(connection) => connection,
            None => timeout(WAIT, self.endpoint.connect(addr, PROTOCOL))
                .await
                .map_err(|_| FAILED)?
                .map_err(|_| FAILED)?,
        };
        let (mut send, mut recv) = connection.open_bi().await.map_err(|_| FAILED)?;
        wire::send(&mut send, &request)
            .await
            .map_err(|_| FAILED)?;
        let asked = Instant::now();
        match wire::receive::<Reply>(&mut recv, 8192).await {
            Ok(Reply::Answered) => Ok(Some(Line::plain(connection, send, recv, party))),
            Ok(Reply::Direct { addr, token }) if matches!(request, Request::Talk | Request::Party { direct: true }) => {
                let moved = timeout(MOVE, reach(addr, token)).await.ok().flatten();
                send.write_u8(moved.is_some() as u8)
                    .await
                    .map_err(|_| FAILED)?;
                Ok(Some(match moved {
                    Some(moved) => moved.line((connection, send, recv), party),
                    None => Line::plain(connection, send, recv, party),
                }))
            }
            Err(_) if asked.elapsed() < PUZZLED => Ok(None),
            _ => Err(BUSY.into()),
        }
    }

    pub(super) async fn call(
        &self,
        addr: EndpointAddr,
        token: String,
        hidden: bool,
        events: Channel<Event>,
    ) -> Result<(), String> {
        let friend = addr.id.to_string();
        let (hub, name) = self
            .state
            .lock()
            .await
            .reserve(friend.clone(), token.clone(), !hidden, None)?;
        hub.listen(events);
        let result = tokio::select! {
            _ = hub.done() => None,
            result = timeout(DIAL, self.dial(addr, hidden)) => Some(result.unwrap_or_else(|_| Err(FAILED.into()))),
        };
        let outcome = match result {
            Some(Ok(line)) => {
                line.run(&hub, &friend, &name).await;
                Ok(())
            }
            Some(Err(error)) => Err(error),
            None => Ok(()),
        };
        self.settle_call(&token, &hub).await;
        hub.done().await;
        outcome
    }

    pub(super) async fn add(self: &Arc<Self>, token: String, addr: EndpointAddr, hidden: bool) -> Result<(), String> {
        let friend = addr.id.to_string();
        let (hub, name, cancelled) = {
            let state = self.state.lock().await;
            let slot = state.call.as_ref().filter(|s| s.token == token && s.answer.is_none()).ok_or(FAILED)?;
            let name = state.book.contacts.get(&friend).ok_or(FAILED)?.clone();
            let cancelled = slot.hub.expect(&friend, &name)?;
            (slot.hub.clone(), name, cancelled)
        };
        let result = tokio::select! {
            _ = hub.done() => None,
            _ = cancelled => None,
            result = timeout(DIAL, self.ask(addr, Request::Party { direct: !hidden })) => Some(result.unwrap_or_else(|_| Err(FAILED.into()))),
        };
        let outcome = match result {
            Some(Ok(Some(line))) => {
                let service = self.clone();
                tokio::spawn(async move {
                    line.run(&hub, &friend, &name).await;
                    service.settle_call(&token, &hub).await;
                });
                return Ok(());
            }
            Some(Ok(None)) => Err("voice.oldFriend".into()),
            Some(Err(error)) => Err(error),
            None => Ok(()),
        };
        hub.missed(&friend);
        self.settle_call(&token, &hub).await;
        outcome
    }

    pub(super) async fn pickup(&self, token: &str, hidden: bool, events: Channel<Event>) -> Result<(), String> {
        let mut state = self.state.lock().await;
        let slot = state
            .call
            .as_mut()
            .filter(|s| s.token == token)
            .ok_or(FAILED)?;
        slot.answer
            .take()
            .ok_or(FAILED)?
            .send((events, hidden))
            .map_err(|_| FAILED.into())
    }

    pub(super) async fn audio(&self, token: &str, frame: Vec<u8>) -> Result<(), String> {
        if frame.is_empty() || frame.len() > MAX_FRAME {
            return Err(FAILED.into());
        }
        let state = self.state.lock().await;
        let slot = state
            .call
            .as_ref()
            .filter(|s| s.token == token && s.answer.is_none())
            .ok_or(FAILED)?;
        slot.hub.speak(frame);
        Ok(())
    }
}

#[tauri::command]
pub async fn voice_start(id: String, token: String, hidden: bool, events: Channel<Event>) -> Result<(), String> {
    let peer = id.parse::<EndpointId>().map_err(|_| FAILED)?;
    Friends::get().await?.call(peer.into(), token, hidden, events).await
}

#[tauri::command]
pub async fn voice_add(token: String, id: String, hidden: bool) -> Result<(), String> {
    let peer = id.parse::<EndpointId>().map_err(|_| FAILED)?;
    Friends::get().await?.add(token, peer.into(), hidden).await
}

#[tauri::command]
pub async fn voice_accept(token: String, hidden: bool, events: Channel<Event>) -> Result<(), String> {
    Friends::get().await?.pickup(&token, hidden, events).await
}

#[tauri::command]
pub async fn voice_end(token: String) -> Result<(), String> {
    Friends::get().await?.state.lock().await.finish(&token);
    Ok(())
}

#[tauri::command]
pub async fn voice_frame(token: String, frame: Vec<u8>) -> Result<(), String> {
    Friends::get().await?.audio(&token, frame).await
}
