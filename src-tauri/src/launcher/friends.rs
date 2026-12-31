use super::account_store::{machine_key, protect};
use super::paths;
use super::world_call::wire;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD as BASE, Engine};
use iroh::{
    endpoint::{presets, Connection, Incoming, PortmapperConfig},
    Endpoint, EndpointId, SecretKey,
};
use futures_util::stream::{self, StreamExt};
use rand::{rngs::OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::{
    sync::{oneshot, Mutex, OnceCell, Semaphore},
    task::JoinSet,
    time::timeout,
};

use code::Code;

const PROTOCOL: &[u8] = b"bmlauncher/friends/1";
const PREFIX: &str = "bmlauncher://friend?code=";
const INVALID: &str = "friends.badCode";
const STORAGE: &str = "friends.storage";
const UNAVAILABLE: &str = "friends.unavailable";
const WAIT: Duration = Duration::from_secs(15);
const INVITE: Duration = Duration::from_secs(900);
static SERVICE: OnceCell<Arc<Friends>> = OnceCell::const_new();

#[derive(Clone, Serialize, Deserialize)]
struct Book {
    #[serde(default)]
    profile: profile::Profile,
    key: [u8; 32],
    contacts: BTreeMap<String, String>,
    #[serde(default)]
    welcome: BTreeSet<String>,
}

struct Vault(PathBuf);

impl Vault {
    fn load(&self) -> Result<Book, String> {
        match fs::read(&self.0) {
            Ok(bytes) => serde_json::from_slice(&protect::open(&bytes).ok_or(STORAGE)?)
                .map_err(|_| STORAGE.into()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let mut key = [0; 32];
                OsRng.fill_bytes(&mut key);
                let book = Book {
                    profile: Default::default(),
                    key,
                    contacts: BTreeMap::new(),
                    welcome: BTreeSet::new(),
                };
                self.save(&book)?;
                Ok(book)
            }
            Err(_) => Err(STORAGE.into()),
        }
    }

    fn save(&self, book: &Book) -> Result<(), String> {
        let bytes =
            protect::seal(&serde_json::to_vec(book).map_err(|_| STORAGE)?).map_err(|_| STORAGE)?;
        let tmp = self.0.with_extension(format!("{}.tmp", OsRng.next_u64()));
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&tmp).map_err(|_| STORAGE)?;
        let result = file.write_all(&bytes).and_then(|_| file.sync_all());
        drop(file);
        result.and_then(|_| fs::rename(&tmp, &self.0)).map_err(|_| {
            let _ = fs::remove_file(tmp);
            STORAGE.to_string()
        })
    }
}

#[derive(Serialize, Deserialize)]
enum Request {
    Profile(String),
    Call,
    Talk,
    Party { direct: bool },
    World(String),
    Add { token: [u8; 16], name: String },
    Ping,
    Mods { door: String, guest: String },
    Gate,
    Enter { guest: String },
    EnterHome,
}

#[derive(Serialize, Deserialize)]
enum Reply {
    Profile(profile::Profile),
    Unchanged,
    Answered,
    Delivered,
    Yes(String),
    Online,
    No,
    Met { id: String, name: String },
    Direct { addr: iroh::EndpointAddr, token: [u8; 16] },
    Mine,
    Gate(String),
    Door(String),
}

#[derive(Clone, Serialize)]
pub struct Person {
    id: String,
    name: String,
}

#[derive(Serialize)]
pub struct Snapshot {
    identity: String,
    ringing: Option<voice::Caller>,
    offer: Option<Person>,
    contacts: Vec<Person>,
    welcome: Vec<String>,
    pending: Option<Person>,
}

struct Invitation {
    token: [u8; 16],
    deadline: Instant,
    name: String,
    _door: oneshot::Sender<()>,
}

struct Pending {
    person: Person,
    answer: oneshot::Sender<Reply>,
}

struct State {
    retired: bool,
    call: Option<voice::Slot>,
    hush: Option<(String, Instant)>,
    offers: BTreeMap<String, (Instant, String)>,
    book: Book,
    invitation: Option<Invitation>,
    pending: Option<Pending>,
}

impl State {
    fn expire(&mut self) {
        self.offers.retain(|_, (until, _)| *until > Instant::now());
        if self.pending.as_ref().is_some_and(|p| p.answer.is_closed()) {
            self.pending = None;
        }
        if self
            .invitation
            .as_ref()
            .is_some_and(|i| Instant::now() >= i.deadline)
        {
            self.invitation = None;
            self.pending = None;
        }
    }

    fn waiting(&mut self) -> bool {
        self.expire();
        self.pending.is_some()
    }

    fn queue(&mut self, person: Person, token: [u8; 16]) -> Option<oneshot::Receiver<Reply>> {
        self.expire();
        if self.invitation.as_ref()?.token != token
            || self.pending.is_some()
            || !valid(&person.name)
        {
            return None;
        }
        let (answer, receiver) = oneshot::channel();
        self.pending = Some(Pending { person, answer });
        Some(receiver)
    }

    fn update(&mut self, vault: &Vault, id: String, name: Option<String>) -> Result<(), String> {
        if self.retired {
            return Err("move.restart".into());
        }
        let mut next = self.book.clone();
        match name {
            Some(name) => {
                next.contacts.insert(id, name);
            }
            None => {
                next.contacts.remove(&id);
                next.welcome.remove(&id);
            }
        }
        vault.save(&next)?;
        self.book = next;
        Ok(())
    }
}

fn valid(name: &str) -> bool {
    !name.is_empty() && name.len() <= 16 && wire::clean_nick(name) == name
}

fn decode(text: &str) -> Result<(EndpointId, [u8; 16]), String> {
    let code = text.strip_prefix(PREFIX).unwrap_or(text);
    if code.len() != 64 {
        return Err(INVALID.into());
    }
    let data = BASE.decode(code).map_err(|_| INVALID)?;
    let id =
        EndpointId::from_bytes(data[..32].try_into().map_err(|_| INVALID)?).map_err(|_| INVALID)?;
    Ok((id, data[32..].try_into().map_err(|_| INVALID)?))
}

pub fn checked(code: &str) -> Result<String, String> {
    decode(code)?;
    Ok(format!("{PREFIX}{code}"))
}

pub(crate) struct Friends {
    endpoint: Endpoint,
    home: OnceCell<Arc<home::Home>>,
    state: Mutex<State>,
    vault: Vault,
}

impl Friends {
    async fn get() -> Result<&'static Arc<Self>, String> {
        let service = SERVICE
            .get_or_try_init(|| async {
                let vault = Vault(
                    paths::launcher_settings_dir()?.join(format!("friends-{}.dat", machine_key())),
                );
                let book = vault.load()?;
                book.profile.apply();
                let endpoint = Endpoint::builder(presets::N0)
                    .alpns(vec![PROTOCOL.to_vec()])
                    .secret_key(SecretKey::from_bytes(&book.key))
                    .clear_ip_transports()
                    .portmapper_config(PortmapperConfig::Disabled)
                    .bind()
                    .await
                    .map_err(|_| UNAVAILABLE)?;
                let service = Arc::new(Self {
                    endpoint,
                    home: OnceCell::new(),
                    vault,
                    state: Mutex::new(State {
                        retired: false,
                        call: None,
                        hush: None,
                        offers: BTreeMap::new(),
                        book,
                        pending: None,
                        invitation: None,
                    }),
                });
                tokio::spawn(service.clone().listen());
                tokio::spawn(service.clone().keep_home());
                Ok::<_, String>(service)
            })
            .await?;
        if service.state.lock().await.retired {
            return Err("move.restart".into());
        }
        Ok(service)
    }

    async fn listen(self: Arc<Self>) {
        let slots = Arc::new(Semaphore::new(16));
        while let Some(incoming) = self.endpoint.accept().await {
            let Ok(slot) = slots.clone().try_acquire_owned() else {
                continue;
            };
            let service = self.clone();
            tokio::spawn(async move {
                let _slot = slot;
                let _ = timeout(Duration::from_secs(120), async {
                    service.serve(incoming.await.ok()?).await
                })
                .await;
            });
        }
    }

    async fn serve(self: Arc<Self>, connection: Connection) -> Option<()> {
        let (mut send, mut recv) = connection.accept_bi().await.ok()?;
        let request = wire::receive(&mut recv, 512).await.ok()?;
        let id = connection.remote_id().to_string();
        if matches!(request, Request::Call | Request::Talk | Request::Party { .. }) {
            let direct = matches!(request, Request::Talk | Request::Party { direct: true });
            let party = matches!(request, Request::Party { .. });
            tokio::spawn(self.incoming(connection, send, recv, direct, party));
            return Some(());
        }
        let reply = tokio::select! {
            _ = connection.closed() => return None,
            reply = self.reply(id, request) => reply,
        };
        wire::send(&mut send, &reply).await.ok()?;
        send.finish().ok()?;
        let _ = send.stopped().await;
        Some(())
    }

    async fn open(self: &Arc<Self>, door: Endpoint, token: [u8; 16], name: String) -> Result<(), String> {
        let mut state = self.state.lock().await;
        if state.waiting() {
            return Err("friends.pending".into());
        }
        let (open, closed) = oneshot::channel();
        state.invitation = Some(Invitation {
            token,
            deadline: Instant::now() + INVITE,
            name,
            _door: open,
        });
        tokio::spawn(self.clone().welcome(door, closed));
        Ok(())
    }

    async fn welcome(self: Arc<Self>, door: Endpoint, mut closed: oneshot::Receiver<()>) {
        let mut guests = JoinSet::new();
        let over = tokio::time::sleep(INVITE);
        tokio::pin!(over);
        loop {
            tokio::select! {
                _ = &mut closed => break,
                _ = &mut over => break,
                incoming = door.accept() => {
                    let Some(incoming) = incoming else { break };
                    while guests.try_join_next().is_some() {}
                    if guests.len() < 4 {
                        let service = self.clone();
                        guests.spawn(timeout(Duration::from_secs(120), async move { service.greet(incoming).await }));
                    }
                }
            }
        }
        let _ = timeout(Duration::from_secs(5), async { while guests.join_next().await.is_some() {} }).await;
        door.close().await;
    }

    async fn greet(&self, incoming: Incoming) -> Option<()> {
        let connection = incoming.await.ok()?;
        let (mut send, mut recv) = connection.accept_bi().await.ok()?;
        let request = wire::receive(&mut recv, 512).await.ok()?;
        if !matches!(request, Request::Add { .. }) {
            return None;
        }
        let reply = tokio::select! {
            _ = connection.closed() => return None,
            reply = self.reply(connection.remote_id().to_string(), request) => reply,
        };
        let reply = match reply {
            Reply::Yes(name) => Reply::Met { id: self.endpoint.id().to_string(), name },
            other => other,
        };
        wire::send(&mut send, &reply).await.ok()?;
        send.finish().ok()?;
        let _ = send.stopped().await;
        Some(())
    }

    async fn knock(&self, door: impl Into<iroh::EndpointAddr>, token: [u8; 16], name: String) -> Result<(), String> {
        if self.state.lock().await.invitation.as_ref().is_some_and(|i| i.token == token) {
            return Err("friends.ownCode".into());
        }
        let door = door.into();
        let start = Instant::now();
        let reply = loop {
            let asked = self.exchange(door.clone(), Request::Add { token, name: name.clone() }).await;
            if asked.is_ok() || start.elapsed() > WAIT {
                break asked?;
            }
            tokio::time::sleep(Duration::from_secs(2)).await;
        };
        let Reply::Met { id, name } = reply else {
            return Err("friends.declined".into());
        };
        let id = id.parse::<EndpointId>().map_err(|_| INVALID)?;
        if !valid(&name) || id == self.endpoint.id() {
            return Err("friends.declined".into());
        }
        self.state.lock().await.update(&self.vault, id.to_string(), Some(name))
    }

    async fn answer(&self, id: String, accept: bool) -> Result<(), String> {
        let mut state = self.state.lock().await;
        state.expire();
        if !state.pending.as_ref().is_some_and(|p| p.person.id == id) {
            return Err("friends.declined".into());
        }
        let pending = state.pending.take().ok_or(INVALID)?;
        let invite = state.invitation.take().ok_or(INVALID)?;
        let reply = if accept {
            state.update(&self.vault, id, Some(pending.person.name))?;
            Reply::Yes(invite.name)
        } else {
            Reply::No
        };
        pending.answer.send(reply).map_err(|_| UNAVAILABLE.into())
    }

    async fn reply(&self, id: String, request: Request) -> Reply {
        match request {
            Request::Profile(version) => self.profile_reply(&id, &version).await,
            Request::Call | Request::Talk | Request::Party { .. } => Reply::No,
            Request::World(code) => {
                let mut state = self.state.lock().await;
                state.expire();
                if state.book.profile.offline()
                    || !state.book.contacts.contains_key(&id)
                    || state.offers.contains_key(&id)
                    || !code.starts_with("bmlauncher://join?code=")
                    || super::world_call::checked_code(&code).is_err()
                {
                    return Reply::No;
                }
                state
                    .offers
                    .insert(id, (Instant::now() + Duration::from_secs(300), code));
                Reply::Delivered
            }
            Request::Mods { door, guest } => {
                let friend = self.state.lock().await.book.contacts.contains_key(&id);
                if friend && super::world_call::trust(&door, &guest, &id) {
                    Reply::Mine
                } else {
                    Reply::No
                }
            }
            Request::Gate => self.gate_reply(&id).await,
            Request::Enter { guest } => self.enter_reply(&id, &guest).await,
            Request::EnterHome => self.home_reply(&id).await,
            Request::Ping => {
                let state = self.state.lock().await;
                if !state.book.profile.offline() && state.book.contacts.contains_key(&id) {
                    Reply::Online
                } else {
                    Reply::No
                }
            }
            Request::Add { token, name } => {
                let receiver = self.state.lock().await.queue(Person { id, name }, token);
                let Some(receiver) = receiver else {
                    return Reply::No;
                };
                timeout(Duration::from_secs(90), receiver)
                    .await
                    .ok()
                    .and_then(Result::ok)
                    .unwrap_or(Reply::No)
            }
        }
    }

    pub(crate) async fn vouch(door: String, guest: String) -> Option<String> {
        Self::get().await.ok()?.whose(door, guest).await
    }

    async fn whose(&self, door: String, guest: String) -> Option<String> {
        let contacts = self.state.lock().await.book.contacts.clone();
        let asks = contacts.into_iter().filter_map(|(id, name)| Some((id.parse::<EndpointId>().ok()?, name))).map(|(id, name)| {
            let request = Request::Mods { door: door.clone(), guest: guest.clone() };
            async move { matches!(self.exchange(id, request).await, Ok(Reply::Mine)).then_some(name) }
        });
        let mut answers = std::pin::pin!(stream::iter(asks).buffer_unordered(16).filter_map(std::future::ready));
        answers.next().await
    }

    async fn exchange(
        &self,
        id: impl Into<iroh::EndpointAddr>,
        request: Request,
    ) -> Result<Reply, String> {
        let id = id.into();
        if id.id == self.endpoint.id() {
            return Err("friends.ownCode".into());
        }
        let wait = match request {
            Request::Add { .. } => Duration::from_secs(110),
            Request::Enter { .. } => WAIT * 3,
            _ => WAIT,
        };
        if let Some(reply) = self.ask_at_home(&id.id, &request, wait).await {
            return reply;
        }
        timeout(wait, async {
            let connection = timeout(WAIT, self.endpoint.connect(id, PROTOCOL))
                .await
                .ok()?
                .ok()?;
            self.talk(&connection, &request).await
        })
        .await
        .ok()
        .flatten()
        .ok_or_else(|| UNAVAILABLE.into())
    }

    async fn talk(&self, connection: &Connection, request: &Request) -> Option<Reply> {
        let (mut send, mut recv) = connection.open_bi().await.ok()?;
        wire::send(&mut send, request).await.ok()?;
        send.finish().ok()?;
        let limit = if matches!(request, Request::Profile(_)) {
            32768
        } else {
            512
        };
        wire::receive(&mut recv, limit).await.ok()
    }
}

#[tauri::command]
pub async fn friends_state() -> Result<Snapshot, String> {
    let service = Friends::get().await?;
    let mut state = service.state.lock().await;
    state.expire();
    Ok(Snapshot {
        identity: service.endpoint.id().to_string(),
        ringing: state.call.as_ref().and_then(voice::Slot::ringing),
        offer: state.offers.keys().find_map(|id| {
            state.book.contacts.get(id).map(|name| Person {
                id: id.clone(),
                name: name.clone(),
            })
        }),
        contacts: state
            .book
            .contacts
            .iter()
            .map(|(id, name)| Person {
                id: id.clone(),
                name: name.clone(),
            })
            .collect(),
        welcome: state.book.welcome.iter().cloned().collect(),
        pending: state.pending.as_ref().map(|p| p.person.clone()),
    })
}

#[tauri::command]
pub async fn friends_code(name: String) -> Result<String, String> {
    if !valid(&name) {
        return Err("friends.nick".into());
    }
    let service = Friends::get().await?;
    if service.state.lock().await.waiting() {
        return Err("friends.pending".into());
    }
    let code = Code::random();
    let (key, token) = code.keys().await?;
    let door = Endpoint::builder(presets::N0)
        .alpns(vec![PROTOCOL.to_vec()])
        .secret_key(key)
        .clear_ip_transports()
        .portmapper_config(PortmapperConfig::Disabled)
        .bind()
        .await
        .map_err(|_| UNAVAILABLE)?;
    timeout(WAIT, door.online())
        .await
        .map_err(|_| UNAVAILABLE)?;
    service.open(door, token, name).await?;
    Ok(code.text())
}

#[tauri::command]
pub async fn friends_request(code: String, name: String) -> Result<(), String> {
    if !valid(&name) {
        return Err("friends.nick".into());
    }
    if let Some(code) = Code::parse(&code) {
        let service = Friends::get().await?;
        let (key, token) = code.keys().await?;
        return service.knock(key.public(), token, name).await;
    }
    let (id, token) = decode(code.trim())?;
    let service = Friends::get().await?;
    let key = id.to_string();
    if service.state.lock().await.book.contacts.contains_key(&key) {
        return Err("friends.known".into());
    }
    match service.exchange(id, Request::Add { token, name }).await? {
        Reply::Yes(name) if valid(&name) => {
            service
                .state
                .lock()
                .await
                .update(&service.vault, key, Some(name))
        }
        _ => Err("friends.declined".into()),
    }
}

#[tauri::command]
pub async fn friends_answer(id: String, accept: bool) -> Result<(), String> {
    Friends::get().await?.answer(id, accept).await
}

#[tauri::command]
pub async fn friends_remove(id: String) -> Result<(), String> {
    let service = Friends::get().await?;
    let mut state = service.state.lock().await;
    state.update(&service.vault, id.clone(), None)?;
    state.hang_up_on(&id);
    state.offers.remove(&id);
    super::world_call::forget(&id);
    Ok(())
}

#[tauri::command]
pub async fn friends_ping(id: String) -> Result<bool, String> {
    let service = Friends::get().await?;
    if !service.state.lock().await.book.contacts.contains_key(&id) {
        return Ok(false);
    }
    Ok(matches!(
        service
            .exchange(
                id.parse::<EndpointId>().map_err(|_| INVALID)?,
                Request::Ping
            )
            .await,
        Ok(Reply::Online)
    ))
}

#[tauri::command]
pub async fn friends_invite(id: String, private: bool) -> Result<(), String> {
    let service = Friends::get().await?;
    if !service.state.lock().await.book.contacts.contains_key(&id) {
        return Err(INVALID.into());
    }
    let code = super::world_call::world_call_invite(private)
        .await
        .map_err(|_| "friends.closed")?;
    if !service.state.lock().await.book.contacts.contains_key(&id) {
        return Err(INVALID.into());
    }
    match service
        .exchange(
            id.parse::<EndpointId>().map_err(|_| INVALID)?,
            Request::World(code),
        )
        .await?
    {
        Reply::Delivered => Ok(()),
        _ => Err("friends.notDelivered".into()),
    }
}

#[tauri::command]
pub async fn friends_offer(id: String) -> Result<String, String> {
    let mut state = Friends::get().await?.state.lock().await;
    state.expire();
    state
        .offers
        .remove(&id)
        .map(|(_, code)| code)
        .ok_or_else(|| "friends.closed".into())
}

mod code;
pub(crate) mod door;
mod home;
mod party;
pub(crate) mod profile;
pub(crate) mod transfer;
pub(crate) mod voice;

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) async fn local() -> Arc<Friends> {
        let endpoint = Endpoint::builder(presets::N0DisableRelay)
            .clear_address_lookup()
            .alpns(vec![PROTOCOL.to_vec()])
            .clear_ip_transports()
            .bind_addr("127.0.0.1:0")
            .unwrap()
            .bind()
            .await
            .unwrap();
        let vault =
            Vault(std::env::temp_dir().join(format!("bm-friends-{}.dat", OsRng.next_u64())));
        let book = Book {
            profile: Default::default(),
            key: endpoint.secret_key().to_bytes(),
            contacts: BTreeMap::new(),
            welcome: BTreeSet::new(),
        };
        let server = Arc::new(Friends {
            endpoint,
            home: OnceCell::new(),
            vault,
            state: Mutex::new(State {
                retired: false,
                call: None,
                hush: None,
                book,
                offers: BTreeMap::new(),
                invitation: None,
                pending: None,
            }),
        });
        tokio::spawn(server.clone().listen());
        server
    }

    #[test]
    fn link_and_code_match() {
        let id = SecretKey::from_bytes(&[6; 32]).public();
        let mut data = id.as_bytes().to_vec();
        data.extend_from_slice(&[7; 16]);
        let code = BASE.encode(data);
        let link = checked(&code).unwrap();
        assert_eq!(decode(&link).unwrap(), (id, [7; 16]));
        assert_eq!(decode(&code).unwrap(), decode(&link).unwrap());
        assert!(decode(&format!("p{code}")).is_err());
        assert!(decode("bad").is_err());
        assert!(
            matches!(super::super::deep_link::parse(&link), Ok(super::super::deep_link::Link::Friend(value)) if value == link)
        );
    }

    fn address(endpoint: &Endpoint) -> iroh::EndpointAddr {
        endpoint
            .bound_sockets()
            .into_iter()
            .fold(iroh::EndpointAddr::new(endpoint.id()), |a, s| a.with_ip_addr(s))
    }

    async fn door(key: SecretKey) -> Endpoint {
        Endpoint::builder(presets::N0DisableRelay)
            .clear_address_lookup()
            .alpns(vec![PROTOCOL.to_vec()])
            .secret_key(key)
            .clear_ip_transports()
            .bind_addr("127.0.0.1:0")
            .unwrap()
            .bind()
            .await
            .unwrap()
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn only_a_friend_confirms_the_world_is_his() {
        if !super::super::kid_guard::transfer_allowed() {
            return;
        }
        let _turn = super::super::world_call::ONE_HOST.lock().await;
        let (me, friend) = (local().await, local().await);
        let (host, visit) = super::super::world_call::busy_world().await;
        super::super::world_call::pretend(Some(host.clone()));
        let (door, guest) = visit.ids();
        let ask = |door: &str| me.exchange(address(&friend.endpoint), Request::Mods { door: door.into(), guest: guest.clone() });
        assert!(matches!(ask(&door).await, Ok(Reply::No)));
        friend.state.lock().await.update(&friend.vault, me.endpoint.id().to_string(), Some("Me".into())).unwrap();
        assert!(matches!(ask(&guest).await, Ok(Reply::No)));
        assert!(matches!(ask(&door).await, Ok(Reply::Mine)));
        let mine = me.endpoint.id().to_string();
        let knock = || me.exchange(address(&friend.endpoint), Request::Enter { guest: guest.clone() });
        assert!(matches!(me.exchange(address(&friend.endpoint), Request::Gate).await, Ok(Reply::Gate(_))));
        assert!(matches!(knock().await, Ok(Reply::Door(code)) if code.contains("code=p")));
        friend.set_welcome(&mine, true).await.unwrap();
        assert!(friend.set_welcome("чужой", true).await.is_err());
        assert!(matches!(knock().await, Ok(Reply::Door(code)) if code.contains("code=d")));
        assert!(friend.vault.load().unwrap().welcome.contains(&mine));
        friend.state.lock().await.book.profile.presence = profile::Presence::Offline;
        assert!(matches!(knock().await, Ok(Reply::No)));
        friend.state.lock().await.book.profile.presence = profile::Presence::Online;
        super::super::world_call::pretend(None);
        assert!(matches!(ask(&door).await, Ok(Reply::No)));
        assert!(matches!(knock().await, Ok(Reply::No)));
        assert!(matches!(me.exchange(address(&friend.endpoint), Request::Gate).await, Ok(Reply::No)));
        friend.state.lock().await.update(&friend.vault, mine.clone(), None).unwrap();
        assert!(!friend.vault.load().unwrap().welcome.contains(&mine));
        assert_eq!(me.whose(door, guest.clone()).await, None);
        visit.leave().await;
        host.stop().await;
        let _ = fs::remove_file(&friend.vault.0);
    }

    #[tokio::test]
    async fn short_code_makes_friends_once() {
        let host = local().await;
        let guest = local().await;
        let (key, token) = Code::random().keys().await.unwrap();
        let door = door(key).await;
        let addr = address(&door);
        host.open(door.clone(), token, "Host".into()).await.unwrap();
        assert_eq!(host.knock(addr.clone(), token, "Host".into()).await.unwrap_err(), "friends.ownCode");
        assert_eq!(guest.knock(addr.clone(), [9; 16], "Guest".into()).await.unwrap_err(), "friends.declined");
        assert!(matches!(guest.exchange(addr.clone(), Request::Ping).await, Err(_)));

        let asking = tokio::spawn({
            let (guest, addr) = (guest.clone(), addr.clone());
            async move { guest.knock(addr, token, "Guest".into()).await }
        });
        let person = timeout(WAIT, async {
            loop {
                if let Some(p) = host.state.lock().await.pending.as_ref() {
                    break p.person.clone();
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!((person.id.as_str(), person.name.as_str()), (guest.endpoint.id().to_string().as_str(), "Guest"));
        host.answer(person.id.clone(), true).await.unwrap();
        asking.await.unwrap().unwrap();
        assert_eq!(guest.state.lock().await.book.contacts[&host.endpoint.id().to_string()], "Host");
        assert_eq!(host.state.lock().await.book.contacts[&person.id], "Guest");
        assert!(host.state.lock().await.invitation.is_none());
        timeout(WAIT, door.closed()).await.unwrap();
        host.endpoint.close().await;
        guest.endpoint.close().await;
    }

    #[tokio::test]
    async fn matching_nickname_does_not_grant_access() {
        let host = local().await;
        let friend = local().await;
        let stranger = local().await;
        let addr = host
            .endpoint
            .bound_sockets()
            .into_iter()
            .fold(iroh::EndpointAddr::new(host.endpoint.id()), |a, s| {
                a.with_ip_addr(s)
            });
        let known = friend.endpoint.id().to_string();
        let unknown = stranger.endpoint.id().to_string();
        {
            let mut state = host.state.lock().await;
            state.book.contacts.insert(known.clone(), "SameNick".into());
            state.book.profile.note = "Hello".into();
            state.book.profile.version = "1234".into();
            state.book.profile.presence = profile::Presence::Quiet;
        }
        assert!(matches!(
            stranger
                .exchange(
                    addr.clone(),
                    Request::Add {
                        token: [0; 16],
                        name: "SameNick".into()
                    }
                )
                .await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            stranger
                .exchange(addr.clone(), Request::Profile(String::new()))
                .await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            stranger.exchange(addr.clone(), Request::Ping).await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            stranger.exchange(addr.clone(), Request::Call).await,
            Ok(Reply::No)
        ));
        assert!(
            matches!(friend.exchange(addr.clone(), Request::Profile(String::new())).await, Ok(Reply::Profile(p)) if p.note == "Hello" && p.presence == profile::Presence::Quiet)
        );
        assert!(matches!(
            friend
                .exchange(addr.clone(), Request::Profile("1234".into()))
                .await,
            Ok(Reply::Unchanged)
        ));
        {
            let mut state = host.state.lock().await;
            assert!(!state.book.contacts.contains_key(&unknown));
            assert_eq!(state.book.contacts[&known], "SameNick");
            state.book.profile.presence = profile::Presence::Offline;
        }
        assert!(matches!(
            friend
                .exchange(addr.clone(), Request::Profile(String::new()))
                .await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            friend.exchange(addr, Request::Ping).await,
            Ok(Reply::No)
        ));
        host.endpoint.close().await;
        friend.endpoint.close().await;
        stranger.endpoint.close().await;
    }

    #[tokio::test]
    async fn call_requires_consent_and_moves_frames_both_ways() {
        let _turn = ONE_TALK.lock().await;
        for (hide_guest, hide_host) in [(true, false), (false, true), (false, false)] {
            conversation(hide_guest, hide_host).await;
        }
    }

    async fn conversation(hide_guest: bool, hide_host: bool) {
        let host = local().await;
        let guest = local().await;
        let addr = host
            .endpoint
            .bound_sockets()
            .into_iter()
            .fold(iroh::EndpointAddr::new(host.endpoint.id()), |a, s| {
                a.with_ip_addr(s)
            });
        let (a, mut received_a) = tokio::sync::mpsc::unbounded_channel::<serde_json::Value>();
        let (b, mut received_b) = tokio::sync::mpsc::unbounded_channel::<serde_json::Value>();
        let output = tauri::ipc::Channel::new(move |value| {
            let _ = a.send(value.deserialize().unwrap());
            Ok(())
        });
        let input = tauri::ipc::Channel::new(move |value| {
            let _ = b.send(value.deserialize().unwrap());
            Ok(())
        });
        guest
            .state
            .lock()
            .await
            .book
            .contacts
            .insert(host.endpoint.id().to_string(), "Host".into());
        assert!(guest
            .call(addr.clone(), "denied".into(), hide_guest, output.clone())
            .await
            .is_err());
        assert!(host.state.lock().await.call.is_none());
        assert_eq!(received_a.recv().await.unwrap(), "end");
        host.state
            .lock()
            .await
            .book
            .contacts
            .insert(guest.endpoint.id().to_string(), "Guest".into());
        let caller = guest.clone();
        let task = tokio::spawn(async move { caller.call(addr, "dial".into(), hide_guest, output).await });
        timeout(WAIT, async {
            let token = loop {
                if let Some(slot) = host.state.lock().await.call.as_ref() {
                    break slot.ringing().unwrap().token;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            };
            assert!(host.audio(&token, vec![1]).await.is_err());
            assert!(host.pickup("wrong", hide_host, input.clone()).await.is_err());
            host.pickup(&token, hide_host, input).await.unwrap();
            assert_eq!(received_a.recv().await.unwrap(), "live");
            assert_eq!(received_b.recv().await.unwrap(), "live");
            assert!(Friends::in_call());
            assert!(host.audio(&token, vec![1; 1276]).await.is_err());
            guest.audio("dial", vec![1, 2, 3]).await.unwrap();
            host.audio(&token, vec![5, 6]).await.unwrap();
            assert_eq!(sound(&mut received_b).await, [1, 2, 3]);
            assert_eq!(sound(&mut received_a).await, [5, 6]);
            host.state.lock().await.finish(&token);
            task.await.unwrap().unwrap();
            assert!(guest.state.lock().await.call.is_none());
            while Friends::in_call() {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            while received_a.recv().await.unwrap() != "end" {}
        })
        .await
        .unwrap();
        host.endpoint.close().await;
        guest.endpoint.close().await;
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn declined_call_rings_only_once() {
        let _turn = ONE_TALK.lock().await;
        let (host, guest) = (local().await, local().await);
        let (mine, theirs) = (host.endpoint.id().to_string(), guest.endpoint.id().to_string());
        host.state.lock().await.book.contacts.insert(theirs, "Guest".into());
        guest.state.lock().await.book.contacts.insert(mine, "Host".into());
        let addr = address(&host.endpoint);
        let (caller, to) = (guest.clone(), addr.clone());
        let call = tokio::spawn(async move { caller.call(to, "one".into(), false, earpiece().0).await });
        let token = timeout(WAIT, async {
            loop {
                if let Some(caller) = host.state.lock().await.call.as_ref().and_then(voice::Slot::ringing) {
                    break caller.token;
                }
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        host.state.lock().await.finish(&token);
        for _ in 0..200 {
            assert!(host.state.lock().await.call.is_none());
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert_eq!(timeout(WAIT, call).await.unwrap().unwrap().unwrap_err(), voice::BUSY);
        assert!(matches!(guest.exchange(addr.clone(), Request::Call).await, Ok(Reply::No)));
        host.state.lock().await.hush = None;
        host.state.lock().await.book.profile.presence = profile::Presence::Quiet;
        assert_eq!(guest.call(addr, "two".into(), false, earpiece().0).await.unwrap_err(), voice::BUSY);
        assert!(host.state.lock().await.call.is_none());
        host.endpoint.close().await;
        guest.endpoint.close().await;
    }

    pub(super) static ONE_TALK: Mutex<()> = Mutex::const_new(());

    pub(super) type Ears = tokio::sync::mpsc::UnboundedReceiver<serde_json::Value>;

    pub(super) async fn sound(ears: &mut Ears) -> Vec<u8> {
        loop {
            let event = ears.recv().await.unwrap();
            if let Some(audio) = event.get("audio") {
                return serde_json::from_value(audio[1].clone()).unwrap();
            }
        }
    }

    pub(super) async fn crowd(ears: &mut Ears, wanted: usize) {
        loop {
            let event = ears.recv().await.unwrap();
            let Some(party) = event.get("party").and_then(|p| p.as_array()) else { continue };
            if party.len() == wanted && party.iter().all(|v| v["calling"] == false) {
                return;
            }
        }
    }

    pub(super) fn earpiece() -> (tauri::ipc::Channel<voice::Event>, Ears) {
        let (sender, ears) = tokio::sync::mpsc::unbounded_channel();
        let channel = tauri::ipc::Channel::new(move |value| {
            let _ = sender.send(value.deserialize().unwrap());
            Ok(())
        });
        (channel, ears)
    }

    pub(super) async fn take_call(who: &Friends, events: tauri::ipc::Channel<voice::Event>) -> String {
        loop {
            let ringing = who.state.lock().await.call.as_ref().and_then(voice::Slot::ringing);
            if let Some(caller) = ringing {
                who.pickup(&caller.token, false, events).await.unwrap();
                return caller.token;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn three_friends_talk_together() {
        let _turn = ONE_TALK.lock().await;
        let (anna, boris, clara) = (local().await, local().await, local().await);
        for (who, whom, name) in [(&anna, &boris, "Boris"), (&boris, &anna, "Anna"), (&boris, &clara, "Clara"), (&clara, &boris, "Boris")] {
            who.state.lock().await.book.contacts.insert(whom.endpoint.id().to_string(), name.into());
        }
        let ((a, mut at_a), (b, mut at_b), (c, mut at_c)) = (earpiece(), earpiece(), earpiece());
        timeout(Duration::from_secs(40), async {
            let (caller, addr) = (anna.clone(), address(&boris.endpoint));
            let first = tokio::spawn(async move { caller.call(addr, "a".into(), true, a).await });
            let token = take_call(&boris, b).await;
            crowd(&mut at_b, 1).await;
            assert!(boris.add("wrong".into(), address(&clara.endpoint), true).await.is_err());
            assert!(anna.add("a".into(), address(&clara.endpoint), true).await.is_err());
            let (caller, addr, key) = (boris.clone(), address(&clara.endpoint), token.clone());
            let second = tokio::spawn(async move { caller.add(key, addr, true).await });
            let third = take_call(&clara, c).await;
            second.await.unwrap().unwrap();
            crowd(&mut at_a, 2).await;
            crowd(&mut at_b, 2).await;
            crowd(&mut at_c, 2).await;
            anna.audio("a", vec![1, 2]).await.unwrap();
            assert_eq!(sound(&mut at_b).await, [1, 2]);
            assert_eq!(sound(&mut at_c).await, [1, 2]);
            clara.audio(&third, vec![3]).await.unwrap();
            assert_eq!(sound(&mut at_a).await, [3]);
            anna.state.lock().await.finish("a");
            first.await.unwrap().unwrap();
            crowd(&mut at_c, 1).await;
            boris.audio(&token, vec![4]).await.unwrap();
            assert_eq!(sound(&mut at_c).await, [4]);
            let gone = clara.endpoint.id().to_string();
            boris.state.lock().await.hang_up_on(&gone);
            while boris.state.lock().await.call.is_some() || clara.state.lock().await.call.is_some() {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        })
        .await
        .unwrap();
        while Friends::in_call() {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        for who in [anna, boris, clara] {
            who.endpoint.close().await;
        }
    }

    #[tokio::test]
    async fn local_consent_presence_and_private_world() {
        let host = local().await;
        let guest = local().await;
        let peer = guest.endpoint.id().to_string();
        let addr = host
            .endpoint
            .bound_sockets()
            .into_iter()
            .fold(iroh::EndpointAddr::new(host.endpoint.id()), |a, s| {
                a.with_ip_addr(s)
            });
        let code = super::super::world_call::link::make(
            host.endpoint.id(),
            &[3; 16],
            super::super::world_call::link::Way::Private,
        );
        assert!(matches!(
            guest.exchange(addr.clone(), Request::Ping).await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            guest
                .exchange(addr.clone(), Request::World(code.clone()))
                .await,
            Ok(Reply::No)
        ));
        host.state.lock().await.invitation = Some(Invitation {
            token: [9; 16],
            deadline: Instant::now() + WAIT,
            name: "Host".into(),
            _door: oneshot::channel().0,
        });
        let add = |token| Request::Add {
            token,
            name: "Guest".into(),
        };
        assert!(matches!(
            guest.exchange(addr.clone(), add([0; 16])).await,
            Ok(Reply::No)
        ));
        let approval = async {
            loop {
                let mut state = host.state.lock().await;
                if let Some(pending) = state.pending.take() {
                    assert_eq!(pending.person.id, peer);
                    assert!(state.book.contacts.is_empty());
                    state.invitation.take();
                    state
                        .update(&host.vault, peer.clone(), Some(pending.person.name))
                        .unwrap();
                    assert!(pending.answer.send(Reply::Yes("Host".into())).is_ok());
                    break;
                }
                drop(state);
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        let (answer, approved) = tokio::join!(
            guest.exchange(addr.clone(), add([9; 16])),
            timeout(WAIT, approval)
        );
        approved.unwrap();
        assert!(matches!(answer, Ok(Reply::Yes(name)) if name == "Host"));
        assert_eq!(host.vault.load().unwrap().contacts[&peer], "Guest");
        assert!(matches!(
            guest.exchange(addr.clone(), Request::Ping).await,
            Ok(Reply::Online)
        ));
        assert!(matches!(
            guest.exchange(addr.clone(), Request::World(code)).await,
            Ok(Reply::Delivered)
        ));
        host.state.lock().await.offers.clear();
        let direct = super::super::world_call::link::make(
            host.endpoint.id(),
            &[3; 16],
            super::super::world_call::link::Way::Direct,
        );
        assert!(matches!(
            guest.exchange(addr.clone(), Request::World(direct.clone())).await,
            Ok(Reply::Delivered)
        ));
        assert_eq!(host.state.lock().await.offers[&peer].1, direct);
        host.state.lock().await.offers.clear();
        assert!(matches!(
            guest
                .exchange(addr.clone(), Request::World("bmlauncher://join?code=bad".into()))
                .await,
            Ok(Reply::No)
        ));
        host.state
            .lock()
            .await
            .update(&host.vault, peer.clone(), None)
            .unwrap();
        assert!(matches!(
            guest.exchange(addr.clone(), add([9; 16])).await,
            Ok(Reply::No)
        ));
        assert!(matches!(
            guest.exchange(addr, Request::Ping).await,
            Ok(Reply::No)
        ));
        fs::remove_file(&host.vault.0).unwrap();
        host.endpoint.close().await;
        guest.endpoint.close().await;
    }
}
