use super::{wire, Friends, Person, Reply, Request, State, PROTOCOL, WAIT};
use iroh::{
    endpoint::{Connection, RecvStream, SendStream},
    Endpoint, EndpointAddr, EndpointId,
};
use serde::Serialize;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{sync::Arc, time::Duration};
use tauri::ipc::Channel;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::{mpsc, oneshot},
    time::{interval, timeout},
};

const RING: Duration = Duration::from_secs(45);
const MOVE: Duration = Duration::from_secs(12);
const MAX_FRAME: usize = 1275;
const FAILED: &str = "voice.failed";
const BUSY: &str = "voice.busy";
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
    Audio(Vec<u8>),
    Direct(bool),
    End,
}

type Answer = oneshot::Sender<(Channel<Event>, bool)>;

pub(super) struct Slot {
    pub(super) peer: String,
    name: String,
    token: String,
    direct: bool,
    answer: Option<Answer>,
    frames: mpsc::Sender<Vec<u8>>,
    _stop: oneshot::Sender<()>,
}

struct Session {
    token: String,
    frames: mpsc::Receiver<Vec<u8>>,
    stop: oneshot::Receiver<()>,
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
    ) -> Result<Session, String> {
        let name = self.book.contacts.get(&peer).ok_or(FAILED)?.clone();
        if self.call.is_some() || (answer.is_some() && self.book.profile.offline()) {
            return Err(BUSY.into());
        }
        let (frames, input) = mpsc::channel(5);
        let (cancel, stop) = oneshot::channel();
        self.call = Some(Slot {
            peer,
            name,
            token: token.clone(),
            direct,
            answer,
            frames,
            _stop: cancel,
        });
        Ok(Session {
            token,
            frames: input,
            stop,
        })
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
    fn line(self, first: (Connection, SendStream, RecvStream)) -> Line {
        Line {
            connection: self.connection,
            send: self.send,
            recv: self.recv,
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
    fn plain(connection: Connection, send: SendStream, recv: RecvStream) -> Self {
        Self {
            connection,
            send,
            recv,
            direct: None,
        }
    }

    async fn answer(
        connection: Connection,
        mut send: SendStream,
        mut recv: RecvStream,
        direct: bool,
    ) -> Option<Self> {
        let door = if direct { door().await } else { None };
        let Some(door) = door else {
            wire::send(&mut send, &Reply::Answered).await.ok()?;
            return Some(Self::plain(connection, send, recv));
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
            return Some(Self::plain(connection, send, recv));
        }
        let guest = match met {
            Some(guest) => guest,
            None => meeting.await.ok().flatten(),
        }?;
        Some(guest.line((connection, send, recv)))
    }

    async fn watch(connection: &Connection, events: &Channel<Event>, moved: bool) -> Option<()> {
        if !moved {
            return std::future::pending().await;
        }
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
                events.send(Event::Direct(direct)).ok()?;
            }
        }
    }

    async fn transmit(mut send: SendStream, frames: &mut mpsc::Receiver<Vec<u8>>) -> Option<()> {
        let mut heartbeat = interval(Duration::from_secs(3));
        loop {
            let frame = tokio::select! {
                packet = frames.recv() => packet?,
                _ = heartbeat.tick() => Vec::new(),
            };
            send.write_u16(frame.len() as u16).await.ok()?;
            send.write_all(&frame).await.ok()?;
        }
    }

    async fn receive(mut recv: RecvStream, events: &Channel<Event>) -> Option<()> {
        loop {
            let length = timeout(WAIT, recv.read_u16()).await.ok()?.ok()? as usize;
            if length > MAX_FRAME {
                return None;
            }
            if length == 0 {
                continue;
            }
            let mut frame = vec![0; length];
            timeout(WAIT, recv.read_exact(&mut frame))
                .await
                .ok()?
                .ok()?;
            events.send(Event::Audio(frame)).ok()?;
        }
    }

    async fn run(self, session: &mut Session, events: &Channel<Event>) {
        let _conversation = Conversation::begin();
        if events.send(Event::Live).is_err() {
            return;
        }
        tokio::select! {
            _ = &mut session.stop => {},
            _ = Self::transmit(self.send, &mut session.frames) => {},
            _ = Self::receive(self.recv, events) => {},
            _ = Self::watch(&self.connection, events, self.direct.is_some()) => {},
        }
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
    ) {
        let peer = connection.remote_id().to_string();
        let token = format!("{:032x}", rand::random::<u128>());
        let (answer, accepted) = oneshot::channel();
        let reserved = self.state.lock().await.reserve(peer, token, direct, Some(answer));
        let Ok(mut session) = reserved else {
            let _ = wire::send(&mut send, &Reply::No).await;
            let _ = send.finish();
            let _ = timeout(WAIT, send.stopped()).await;
            return;
        };
        let events = tokio::select! {
            _ = &mut session.stop => None,
            _ = recv.read_u8() => None,
            result = timeout(RING, accepted) => result.ok().and_then(Result::ok),
        };
        if let Some((events, hidden)) = events {
            let line = tokio::select! {
                _ = &mut session.stop => None,
                line = Line::answer(connection, send, recv, direct && !hidden) => line,
            };
            if let Some(line) = line {
                line.run(&mut session, &events).await;
            }
            let _ = events.send(Event::End);
        } else {
            let _ = wire::send(&mut send, &Reply::No).await;
            let _ = send.finish();
        }
        self.state.lock().await.finish(&session.token);
    }

    async fn dial(&self, addr: EndpointAddr, hidden: bool) -> Result<Line, String> {
        if !hidden {
            if let Some(line) = self.ask(addr.clone(), Request::Talk).await? {
                return Ok(line);
            }
        }
        self.ask(addr, Request::Call).await?.ok_or(FAILED.into())
    }

    async fn ask(&self, addr: EndpointAddr, request: Request) -> Result<Option<Line>, String> {
        let connection = timeout(WAIT, self.endpoint.connect(addr, PROTOCOL))
            .await
            .map_err(|_| FAILED)?
            .map_err(|_| FAILED)?;
        let (mut send, mut recv) = connection.open_bi().await.map_err(|_| FAILED)?;
        wire::send(&mut send, &request)
            .await
            .map_err(|_| FAILED)?;
        match wire::receive::<Reply>(&mut recv, 8192).await {
            Ok(Reply::Answered) => Ok(Some(Line::plain(connection, send, recv))),
            Ok(Reply::Direct { addr, token }) if matches!(request, Request::Talk) => {
                let moved = timeout(MOVE, reach(addr, token)).await.ok().flatten();
                send.write_u8(moved.is_some() as u8)
                    .await
                    .map_err(|_| FAILED)?;
                Ok(Some(match moved {
                    Some(moved) => moved.line((connection, send, recv)),
                    None => Line::plain(connection, send, recv),
                }))
            }
            Err(_) => Ok(None),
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
        let mut session = self
            .state
            .lock()
            .await
            .reserve(addr.id.to_string(), token, !hidden, None)?;
        let result = tokio::select! {
            _ = &mut session.stop => None,
            result = timeout(WAIT + RING + MOVE * 2, self.dial(addr, hidden)) => Some(result.unwrap_or_else(|_| Err(FAILED.into()))),
        };
        let outcome = match result {
            Some(Ok(line)) => {
                line.run(&mut session, &events).await;
                Ok(())
            }
            Some(Err(error)) => Err(error),
            None => Ok(()),
        };
        self.state.lock().await.finish(&session.token);
        let _ = events.send(Event::End);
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
        if let Err(mpsc::error::TrySendError::Closed(_)) = slot.frames.try_send(frame) {
            return Err(FAILED.into());
        }
        Ok(())
    }
}

#[tauri::command]
pub async fn voice_start(id: String, token: String, hidden: bool, events: Channel<Event>) -> Result<(), String> {
    let peer = id.parse::<EndpointId>().map_err(|_| FAILED)?;
    Friends::get().await?.call(peer.into(), token, hidden, events).await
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
