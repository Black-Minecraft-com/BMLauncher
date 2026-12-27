use super::{wire, Friends, Person, Reply, Request, State, PROTOCOL, WAIT};
use iroh::{
    endpoint::{Connection, RecvStream, SendStream},
    EndpointAddr, EndpointId,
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
    person: Person,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Event {
    Live,
    Audio(Vec<u8>),
    End,
}

pub(super) struct Slot {
    pub(super) peer: String,
    name: String,
    token: String,
    answer: Option<oneshot::Sender<Channel<Event>>>,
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
        answer: Option<oneshot::Sender<Channel<Event>>>,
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
    _connection: Connection,
    send: SendStream,
    recv: RecvStream,
}

impl Line {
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
    ) {
        let peer = connection.remote_id().to_string();
        let token = format!("{:032x}", rand::random::<u128>());
        let (answer, accepted) = oneshot::channel();
        let reserved = self.state.lock().await.reserve(peer, token, Some(answer));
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
        if let Some(events) = events {
            if wire::send(&mut send, &Reply::Answered).await.is_ok() {
                Line {
                    _connection: connection,
                    send,
                    recv,
                }
                .run(&mut session, &events)
                .await;
            }
            let _ = events.send(Event::End);
        } else {
            let _ = wire::send(&mut send, &Reply::No).await;
            let _ = send.finish();
        }
        self.state.lock().await.finish(&session.token);
    }

    async fn dial(&self, addr: EndpointAddr) -> Result<Line, String> {
        let connection = timeout(WAIT, self.endpoint.connect(addr, PROTOCOL))
            .await
            .map_err(|_| FAILED)?
            .map_err(|_| FAILED)?;
        let (mut send, mut recv) = connection.open_bi().await.map_err(|_| FAILED)?;
        wire::send(&mut send, &Request::Call)
            .await
            .map_err(|_| FAILED)?;
        match wire::receive::<Reply>(&mut recv, 128).await {
            Ok(Reply::Answered) => Ok(Line {
                _connection: connection,
                send,
                recv,
            }),
            _ => Err(BUSY.into()),
        }
    }

    pub(super) async fn call(
        &self,
        addr: EndpointAddr,
        token: String,
        events: Channel<Event>,
    ) -> Result<(), String> {
        let mut session = self
            .state
            .lock()
            .await
            .reserve(addr.id.to_string(), token, None)?;
        let result = tokio::select! {
            _ = &mut session.stop => None,
            result = timeout(WAIT + RING, self.dial(addr)) => Some(result.unwrap_or_else(|_| Err(FAILED.into()))),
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

    pub(super) async fn pickup(&self, token: &str, events: Channel<Event>) -> Result<(), String> {
        let mut state = self.state.lock().await;
        let slot = state
            .call
            .as_mut()
            .filter(|s| s.token == token)
            .ok_or(FAILED)?;
        slot.answer
            .take()
            .ok_or(FAILED)?
            .send(events)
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
pub async fn voice_start(id: String, token: String, events: Channel<Event>) -> Result<(), String> {
    let peer = id.parse::<EndpointId>().map_err(|_| FAILED)?;
    Friends::get().await?.call(peer.into(), token, events).await
}

#[tauri::command]
pub async fn voice_accept(token: String, events: Channel<Event>) -> Result<(), String> {
    Friends::get().await?.pickup(&token, events).await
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
