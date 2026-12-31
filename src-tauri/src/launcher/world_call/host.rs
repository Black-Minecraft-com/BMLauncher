use std::collections::{HashMap, HashSet};
use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use iroh::endpoint::{Connection, Incoming, RecvStream, SendStream};
use iroh::{Endpoint, EndpointId};
use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tauri_plugin_notification::NotificationExt;
use tokio::net::TcpStream;
use tokio::sync::{oneshot, OnceCell, Semaphore};

use super::auto::{self, Texts};
use super::gifts::{self, Gift};
use super::lan::Watcher;
use super::link::{self, Secret, Way};
use super::panel::{Ask, Knock, Panel, State};
use super::recipe::Recipe;
use super::wire::{self, Hello, Reply};
use crate::launcher::install_control;
use crate::launcher::instances;
use crate::launcher::kid_guard;
use crate::launcher::launcher_log;
use crate::launcher::world_backup::WorldBackup;
use crate::launcher::world_cloud;

pub const EVENT: &str = "world-call-host";
const MAX_GUESTS: usize = 8;
const STREAMS_PER_GUEST: usize = 6;
const HELLO_WAIT: Duration = Duration::from_secs(15);
const ANSWER_WAIT: Duration = Duration::from_secs(150);
const ONLINE_WAIT: Duration = Duration::from_secs(20);
const LAN_SILENCE: Duration = Duration::from_secs(12);
const PANEL_EVERY: Duration = Duration::from_millis(400);
const PANEL_BEAT: Duration = Duration::from_secs(2);
const FRESH_COPY: u64 = 60 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Waiting,
    Preparing,
    Ready,
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Place {
    Knocking,
    Here,
    Away,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GuestView {
    pub id: String,
    pub friend: Option<String>,
    pub nick: String,
    pub place: Place,
    pub line: Option<wire::Line>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HostView {
    pub row_id: String,
    pub label: String,
    pub phase: Phase,
    pub open: bool,
    pub mods: usize,
    pub missing: Vec<String>,
    pub gifts: Vec<Gift>,
    pub guests: Vec<GuestView>,
    pub error: Option<String>,
    pub handed: bool,
}

struct Guest {
    nick: String,
    place: Place,
    connection: Connection,
    answer: Option<oneshot::Sender<bool>>,
    visit: u64,
}

struct Inner {
    phase: Phase,
    port: Option<u16>,
    recipe: Option<Recipe>,
    invited: bool,
    admitted: HashSet<EndpointId>,
    trusted: HashSet<EndpointId>,
    passes: HashMap<EndpointId, String>,
    friends: HashMap<EndpointId, String>,
    shown_out: HashSet<String>,
    shelf: Option<PathBuf>,
    guests: HashMap<EndpointId, Guest>,
    error: Option<String>,
    handed: Option<u16>,
}

static CLIPBOARD: Mutex<Option<arboard::Clipboard>> = Mutex::new(None);

fn copy_text(text: &str) -> Result<(), String> {
    let mut slot = CLIPBOARD.lock().unwrap_or_else(|e| e.into_inner());
    if slot.is_none() {
        *slot = Some(arboard::Clipboard::new().map_err(|e| e.to_string())?);
    }
    slot.as_mut().map_or(Ok(()), |c| c.set_text(text)).map_err(|e| e.to_string())
}

pub struct Host {
    app: Option<AppHandle>,
    row_id: String,
    label: String,
    texts: Texts,
    secret: Secret,
    endpoint: Endpoint,
    direct: OnceCell<Endpoint>,
    inner: Mutex<Inner>,
    stopped: AtomicBool,
    visits: AtomicU64,
    copies: AtomicU64,
    in_game: AtomicBool,
}

fn unhex(text: &str) -> Option<Secret> {
    if text.len() != link::SECRET_LEN * 2 || !text.is_ascii() {
        return None;
    }
    let mut out = [0u8; link::SECRET_LEN];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

fn save_world(game_dir: &Path) -> Result<(), String> {
    let worlds = std::fs::read_dir(game_dir.join("saves")).map_err(|e| format!("Не прочиталась папка миров: {e}"))?;
    let open: Vec<String> = worlds
        .flatten()
        .filter(|e| e.path().join("level.dat").is_file() && world_cloud::in_use(&e.path()))
        .filter_map(|e| e.file_name().into_string().ok())
        .collect();
    if open.is_empty() {
        return Err("Не понял, какой мир открыт, поэтому не сделал его копию. Зайди в мир заново и попробуй ещё раз".into());
    }
    let backup = WorldBackup::new(game_dir);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    for world in open {
        let fresh = backup.copies(&world).first().is_some_and(|c| now.saturating_sub(c.created.max(0) as u64) < FRESH_COPY);
        if !fresh {
            backup.copy_world(&world)?;
            launcher_log::append_line(&format!("Мир для друзей: сделал копию мира «{world}»"));
        }
    }
    Ok(())
}

impl Host {
    pub fn new(app: Option<AppHandle>, row_id: &str, label: &str, texts: Texts, endpoint: Endpoint) -> Arc<Self> {
        Arc::new(Self {
            app,
            row_id: row_id.into(),
            label: label.into(),
            texts,
            secret: link::new_secret(),
            endpoint,
            direct: OnceCell::new(),
            inner: Mutex::new(Inner {
                phase: Phase::Waiting,
                port: None,
                recipe: None,
                invited: false,
                admitted: HashSet::new(),
                trusted: HashSet::new(),
                passes: HashMap::new(),
                friends: HashMap::new(),
                shown_out: HashSet::new(),
                shelf: None,
                guests: HashMap::new(),
                error: None,
                handed: None,
            }),
            stopped: AtomicBool::new(false),
            visits: AtomicU64::new(0),
            copies: AtomicU64::new(0),
            in_game: AtomicBool::new(false),
        })
    }

    pub fn start(self: &Arc<Self>, watcher: Watcher) {
        tokio::spawn(self.clone().accept(self.endpoint.clone()));
        tokio::spawn(self.clone().watch(watcher));
        tokio::spawn(self.clone().measure());
        if let Some(dir) = instances::existing_game_dir(&self.row_id) {
            tokio::spawn(self.clone().talk(Panel::new(&dir)));
        }
    }

    fn panel_state(&self) -> State {
        let inner = self.lock();
        let knocking = inner.guests.iter().filter(|(_, g)| g.place == Place::Knocking && g.answer.is_some()).min_by_key(|(_, g)| g.visit);
        State {
            phase: if inner.port.is_none() && inner.phase == Phase::Ready { Phase::Waiting } else { inner.phase },
            copies: self.copies.load(Ordering::SeqCst),
            here: inner.guests.values().filter(|g| g.place == Place::Here).count(),
            knock: knocking.map(|(id, g)| Knock { id: id.to_string(), nick: g.nick.clone() }),
        }
    }

    async fn talk(self: Arc<Self>, panel: Panel) {
        let mut shown: Option<(State, Instant)> = None;
        while !self.is_stopped() {
            let state = self.panel_state();
            if shown.as_ref().is_none_or(|(old, at)| *old != state || at.elapsed() >= PANEL_BEAT) && panel.show(&state).is_ok() {
                shown = Some((state, Instant::now()));
            }
            match panel.asked() {
                Some(Ask::Hello) => self.in_game.store(true, Ordering::SeqCst),
                Some(Ask::Copy) => {
                    if let Err(e) = self.copy_link().await {
                        launcher_log::append_line(&format!("Мир для друзей: ссылка из игры не скопировалась — {e}"));
                    }
                }
                Some(Ask::Yes { id }) => drop(self.answer(&id, true)),
                Some(Ask::No { id }) => drop(self.answer(&id, false)),
                None => {}
            }
            tokio::time::sleep(PANEL_EVERY).await;
        }
        panel.hide();
    }

    async fn copy_link(self: &Arc<Self>) -> Result<(), String> {
        let link = self.invite(Way::Direct).await?;
        copy_text(&link)?;
        self.copies.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn row_id(&self) -> &str {
        &self.row_id
    }

    pub fn port(&self) -> Option<u16> {
        self.lock().port
    }

    pub fn is_stopped(&self) -> bool {
        self.stopped.load(Ordering::SeqCst)
    }

    pub fn view(&self) -> HostView {
        let inner = self.lock();
        let mut guests: Vec<(u64, GuestView)> = inner
            .guests
            .iter()
            .map(|(id, g)| (g.visit, GuestView { id: id.to_string(), friend: inner.friends.get(id).cloned(), nick: g.nick.clone(), place: g.place, line: wire::line_now(&g.connection).filter(|_| g.place == Place::Here) }))
            .collect();
        guests.sort_by_key(|(visit, _)| *visit);
        HostView {
            row_id: self.row_id.clone(),
            label: self.label.clone(),
            phase: inner.phase,
            open: inner.port.is_some(),
            mods: inner.recipe.as_ref().map_or(0, |r| r.mods.len()),
            missing: inner.recipe.as_ref().map(Recipe::hopeless).unwrap_or_default(),
            gifts: inner.recipe.as_ref().map(|r| r.gifts.clone()).unwrap_or_default(),
            guests: guests.into_iter().map(|(_, g)| g).collect(),
            error: inner.error.clone(),
            handed: inner.handed.is_some() && inner.handed == inner.port,
        }
    }

    fn tell(&self) {
        if let Some(app) = &self.app {
            let view = (!self.is_stopped()).then(|| self.view());
            let _ = app.emit(EVENT, view);
        }
    }

    fn ring(&self, text: &str) {
        if crate::launcher::friends::profile::quiet() { return; }
        let Some(app) = self.app.as_ref().filter(|_| !self.in_game.load(Ordering::SeqCst)) else { return };
        if let Err(e) = app.notification().builder().title("BM Launcher").body(text).show() {
            launcher_log::append_line(&format!("Мир для друзей: не показал уведомление — {e}"));
        }
    }

    #[cfg(test)]
    pub fn ready(&self, recipe: Recipe, port: u16) {
        {
            let mut inner = self.lock();
            inner.recipe = Some(recipe);
            inner.port = Some(port);
            inner.phase = Phase::Ready;
        }
        self.tell();
    }

    #[cfg(test)]
    pub fn stock(&self, mods: PathBuf) {
        self.lock().shelf = Some(mods);
    }

    pub fn trust(&self, door: &str, guest: &str, friend: &str) -> bool {
        let mine = self.endpoint.id().to_string() == door || self.direct.get().is_some_and(|d| d.id().to_string() == door);
        let mut inner = self.lock();
        let known = inner.admitted.iter().find(|id| id.to_string() == guest).copied();
        match known.filter(|_| mine && !self.is_stopped()) {
            Some(id) => {
                inner.trusted.insert(id);
                inner.friends.insert(id, friend.into());
                drop(inner);
                self.tell();
                true
            }
            None => false,
        }
    }

    pub fn open_label(&self) -> Option<String> {
        let inner = self.lock();
        (inner.phase == Phase::Ready && inner.port.is_some() && !self.is_stopped()).then(|| self.label.clone())
    }

    pub fn was_shown_out(&self, friend: &str) -> bool {
        self.lock().shown_out.contains(friend)
    }

    pub fn let_in(&self, friend: &str, guest: EndpointId) {
        let mut inner = self.lock();
        if inner.shown_out.contains(friend) {
            return;
        }
        inner.passes.retain(|id, of| of != friend || *id == guest);
        inner.passes.insert(guest, friend.into());
        inner.friends.insert(guest, friend.into());
    }

    pub fn forget(&self, friend: &str) {
        let mut inner = self.lock();
        inner.friends.retain(|_, of| of != friend);
        let gone: Vec<EndpointId> = inner.passes.iter().filter(|(_, of)| *of == friend).map(|(id, _)| *id).collect();
        let home = inner.admitted.iter().chain(&inner.trusted).find(|id| id.to_string() == friend).copied();
        for id in gone.into_iter().chain(home) {
            inner.passes.remove(&id);
            inner.admitted.remove(&id);
            inner.trusted.remove(&id);
        }
    }

    #[cfg(test)]
    pub fn doorstep(&self, direct: Endpoint) {
        let _ = self.direct.set(direct);
    }

    fn gift(&self, guest: EndpointId, sha1: &str) -> Option<(PathBuf, Gift)> {
        if self.is_stopped() {
            return None;
        }
        let inner = self.lock();
        if !inner.trusted.contains(&guest) || !inner.admitted.contains(&guest) {
            return None;
        }
        let gift = inner.recipe.as_ref()?.gifts.iter().find(|g| g.sha1.eq_ignore_ascii_case(sha1))?;
        Some((inner.shelf.as_ref()?.join(&gift.file), gift.clone()))
    }

    async fn door(self: &Arc<Self>, way: Way) -> Result<EndpointId, String> {
        if way == Way::Private {
            return Ok(self.endpoint.id());
        }
        let open = || async {
            let made = wire::endpoint(Way::Direct).await?;
            if tokio::time::timeout(ONLINE_WAIT, made.online()).await.is_err() {
                made.close().await;
                return Err("Нет связи с интернетом, друг не сможет зайти".to_string());
            }
            tokio::spawn(self.clone().accept(made.clone()));
            Ok(made)
        };
        let made = self.direct.get_or_try_init(open).await?;
        if self.is_stopped() {
            made.close().await;
        }
        Ok(made.id())
    }

    pub async fn invite(self: &Arc<Self>, way: Way) -> Result<String, String> {
        self.may_invite(&self.lock())?;
        let door = self.door(way).await?;
        let mut inner = self.lock();
        self.may_invite(&inner)?;
        inner.invited = true;
        Ok(link::make(door, &self.secret, way))
    }

    pub fn invite_home(&self, door: EndpointId) -> Result<String, String> {
        let mut inner = self.lock();
        self.may_invite(&inner)?;
        inner.invited = true;
        Ok(link::make(door, &self.secret, Way::Home))
    }

    fn may_invite(&self, inner: &Inner) -> Result<(), String> {
        if inner.phase != Phase::Ready || self.is_stopped() {
            return Err("Сначала открой мир для сети в самой игре".into());
        }
        Ok(())
    }

    pub fn answer(&self, id: &str, yes: bool) -> Result<(), String> {
        let sender = {
            let mut inner = self.lock();
            inner.guests.iter_mut().find(|(key, _)| key.to_string() == id).and_then(|(_, g)| g.answer.take())
        };
        sender.and_then(|s| s.send(yes).ok()).ok_or_else(|| "Друг уже не ждёт ответа".into())
    }

    pub fn remove(&self, id: &str) {
        let gone = {
            let mut inner = self.lock();
            let key = inner.guests.keys().find(|key| key.to_string() == id).copied();
            key.and_then(|key| {
                inner.admitted.remove(&key);
                inner.trusted.remove(&key);
                inner.shown_out.insert(id.into());
                if let Some(friend) = inner.passes.remove(&key) {
                    inner.shown_out.insert(friend);
                }
                inner.guests.remove(&key)
            })
        };
        if let Some(guest) = gone {
            guest.connection.close(0u32.into(), b"removed");
        }
        self.tell();
    }

    pub async fn stop(&self) {
        self.stopped.store(true, Ordering::SeqCst);
        let guests: Vec<Guest> = self.lock().guests.drain().map(|(_, g)| g).collect();
        for guest in guests {
            guest.connection.close(0u32.into(), b"closed");
        }
        self.endpoint.close().await;
        if let Some(direct) = self.direct.get() {
            direct.close().await;
        }
        self.tell();
    }

    async fn measure(self: Arc<Self>) {
        while !self.is_stopped() {
            tokio::time::sleep(wire::LINE_EVERY).await;
            let someone = self.lock().guests.values().any(|g| g.place == Place::Here);
            if someone && !self.is_stopped() {
                self.tell();
            }
        }
    }

    async fn watch(self: Arc<Self>, watcher: Watcher) {
        let mut heard = Instant::now();
        while !self.is_stopped() {
            let found = tokio::time::timeout(Duration::from_secs(2), watcher.next()).await.ok().flatten();
            if self.is_stopped() {
                return;
            }
            if install_control::row_idle_quiet(&self.row_id) {
                launcher_log::append_line("Мир для друзей: игра закрыта, вход закрыт");
                self.stop().await;
                return;
            }
            match found {
                Some(port) => {
                    heard = Instant::now();
                    self.world_seen(port);
                }
                None if heard.elapsed() > LAN_SILENCE => self.world_lost(),
                None => {}
            }
        }
    }

    fn world_seen(self: &Arc<Self>, port: u16) {
        let prepare = {
            let mut inner = self.lock();
            if inner.port == Some(port) {
                return;
            }
            inner.port = Some(port);
            let idle = inner.phase != Phase::Preparing;
            if idle {
                inner.phase = Phase::Preparing;
                inner.error = None;
            }
            idle
        };
        self.tell();
        if prepare {
            tokio::spawn(self.clone().prepare());
        }
    }

    fn world_lost(&self) {
        let changed = {
            let mut inner = self.lock();
            let was = inner.port.take().is_some();
            if was && inner.phase == Phase::Failed {
                inner.phase = Phase::Waiting;
                inner.error = None;
            }
            was
        };
        if changed {
            self.tell();
        }
    }

    async fn prepare(self: Arc<Self>) {
        loop {
            let port = self.port();
            self.prepare_once().await;
            let mut inner = self.lock();
            if self.is_stopped() || inner.port.is_none() || inner.port == port {
                break;
            }
            inner.phase = Phase::Preparing;
        }
        self.hand_link().await;
    }

    async fn hand_link(self: &Arc<Self>) {
        if !auto::is_on() || self.is_stopped() {
            return;
        }
        let (phase, port, handed) = {
            let inner = self.lock();
            (inner.phase, inner.port, inner.handed)
        };
        if phase == Phase::Failed {
            self.ring(&self.texts.failed);
            return;
        }
        if port.is_none() || port == handed {
            return;
        }
        match self.copy_link().await {
            Ok(()) => {
                self.lock().handed = port;
                self.ring(&self.texts.copied);
                self.tell();
            }
            Err(e) => {
                launcher_log::append_line(&format!("Мир для друзей: ссылка сама не скопировалась — {e}"));
                self.ring(&self.texts.failed);
            }
        }
    }

    async fn prepare_once(&self) {
        let made = async {
            let dir = instances::existing_game_dir(&self.row_id).ok_or("Сборка не найдена")?;
            tokio::task::spawn_blocking(move || save_world(&dir)).await.map_err(|e| e.to_string())??;
            let recipe = Recipe::of_row(&self.row_id).await?;
            tokio::time::timeout(ONLINE_WAIT, self.endpoint.online())
                .await
                .map_err(|_| "Нет связи с интернетом, друг не сможет зайти".to_string())?;
            Ok::<Recipe, String>(recipe)
        }
        .await;
        {
            let mut inner = self.lock();
            match made {
                Ok(recipe) => {
                    launcher_log::append_line(&format!(
                        "Мир для друзей: готово, модов {}, не с Modrinth {}",
                        recipe.mods.len(),
                        recipe.missing.len()
                    ));
                    inner.recipe = Some(recipe);
                    inner.shelf = instances::existing_game_dir(&self.row_id).map(|dir| dir.join("mods"));
                    inner.phase = Phase::Ready;
                }
                Err(e) => {
                    launcher_log::append_line(&format!("Мир для друзей: не вышло — {e}"));
                    inner.error = Some(e);
                    inner.phase = Phase::Failed;
                }
            }
        }
        self.tell();
    }

    pub async fn accept(self: Arc<Self>, door: Endpoint) {
        while let Some(incoming) = door.accept().await {
            tokio::spawn(self.clone().serve(incoming));
        }
    }

    async fn serve(self: Arc<Self>, incoming: Incoming) {
        if let Ok(connection) = incoming.await {
            self.receive(connection).await;
        }
    }

    pub async fn receive_at_home(self: Arc<Self>, connection: Connection) {
        if kid_guard::transfer_allowed() {
            self.lock().trusted.insert(connection.remote_id());
        }
        self.receive(connection).await;
    }

    async fn receive(self: Arc<Self>, connection: Connection) {
        if connection.alpn() == gifts::ALPN {
            let guest = connection.remote_id();
            return gifts::hand_out(connection, |sha1| self.gift(guest, sha1)).await;
        }
        let greeting = async {
            let (send, mut recv) = connection.accept_bi().await.map_err(|e| e.to_string())?;
            let hello: Hello = wire::receive(&mut recv, wire::HELLO_LIMIT).await?;
            Ok::<_, String>((send, recv, hello))
        };
        let Ok(Ok((mut send, _recv, hello))) = tokio::time::timeout(HELLO_WAIT, greeting).await else {
            connection.close(0u32.into(), b"no hello");
            return;
        };
        let visit = self.visits.fetch_add(1, Ordering::SeqCst);
        let reply = self.judge(&connection, &hello, visit).await;
        let welcome = matches!(reply, Reply::Welcome(_));
        let sent = wire::send(&mut send, &reply).await.is_ok();
        let _ = send.finish();
        if !welcome || !sent {
            let _ = tokio::time::timeout(Duration::from_secs(5), connection.closed()).await;
            connection.close(0u32.into(), b"no entry");
            if welcome {
                self.went(connection.remote_id(), visit);
            }
            return;
        }
        tokio::spawn(wire::note_line(connection.clone(), wire::clean_nick(&hello.nick)));
        self.carry(&connection).await;
        self.went(connection.remote_id(), visit);
    }

    fn went(&self, id: EndpointId, visit: u64) {
        {
            let mut inner = self.lock();
            if let Some(guest) = inner.guests.get_mut(&id).filter(|g| g.visit == visit) {
                guest.place = Place::Away;
            }
        }
        self.tell();
    }

    async fn judge(&self, connection: &Connection, hello: &Hello, visit: u64) -> Reply {
        let id = connection.remote_id();
        let nick = Some(wire::clean_nick(&hello.nick)).filter(|n| !n.is_empty()).unwrap_or_else(|| "?".into());
        let answer = {
            let mut inner = self.lock();
            let Some(recipe) = inner.recipe.clone().filter(|_| !self.is_stopped()) else { return Reply::StaleLink };
            if inner.admitted.contains(&id) {
                if let Some(old) = inner.guests.insert(id, Guest { nick: nick.clone(), place: Place::Here, connection: connection.clone(), answer: None, visit }) {
                    old.connection.close(0u32.into(), b"came again");
                }
                Err(recipe)
            } else {
                let busy = inner.guests.values().filter(|g| g.place != Place::Away).count() >= MAX_GUESTS;
                if !inner.invited || unhex(&hello.secret) != Some(self.secret) {
                    return Reply::StaleLink;
                }
                if busy {
                    return Reply::Full;
                }
                if inner.passes.contains_key(&id) {
                    inner.admitted.insert(id);
                    inner.guests.insert(id, Guest { nick: nick.clone(), place: Place::Here, connection: connection.clone(), answer: None, visit });
                    Err(recipe)
                } else {
                    let (sender, receiver) = oneshot::channel();
                    inner.guests.insert(id, Guest { nick: nick.clone(), place: Place::Knocking, connection: connection.clone(), answer: Some(sender), visit });
                    Ok(receiver)
                }
            }
        };
        self.tell();
        let receiver = match answer {
            Ok(receiver) => receiver,
            Err(recipe) => return Reply::Welcome(Box::new(recipe)),
        };
        self.ring(&self.texts.knock.replace("{nick}", &nick));
        let yes = tokio::select! {
            said = tokio::time::timeout(ANSWER_WAIT, receiver) => matches!(said, Ok(Ok(true))),
            _ = connection.closed() => false,
        };
        let reply = {
            let mut inner = self.lock();
            let mine = inner.guests.get(&id).is_some_and(|g| g.visit == visit);
            let recipe = inner.recipe.clone();
            match recipe {
                Some(recipe) if yes && mine => {
                    inner.admitted.insert(id);
                    if let Some(guest) = inner.guests.get_mut(&id) {
                        guest.place = Place::Here;
                    }
                    Reply::Welcome(Box::new(recipe))
                }
                _ => {
                    if mine {
                        inner.guests.remove(&id);
                    }
                    Reply::Refused
                }
            }
        };
        self.tell();
        reply
    }

    async fn carry(self: &Arc<Self>, connection: &Connection) {
        let room = Arc::new(Semaphore::new(STREAMS_PER_GUEST));
        while let Ok((send, recv)) = connection.accept_bi().await {
            let Ok(place) = room.clone().try_acquire_owned() else { continue };
            let host = self.clone();
            tokio::spawn(async move {
                host.join_game(send, recv).await;
                drop(place);
            });
        }
    }

    async fn join_game(&self, send: SendStream, recv: RecvStream) {
        let port = {
            let inner = self.lock();
            inner.port.filter(|_| inner.phase == Phase::Ready)
        };
        let Some(port) = port else { return };
        if let Ok(game) = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).await {
            wire::bridge(game, send, recv).await;
        }
    }
}
