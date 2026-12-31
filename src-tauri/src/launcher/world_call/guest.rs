use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures_util::stream::{self, StreamExt};
use iroh::endpoint::Connection;
use iroh::{Endpoint, EndpointAddr};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::AppHandle;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::AbortHandle;

use super::gifts::{self, Basket, Gift};
use super::lan;
use super::link::{self, Secret, Way};
use super::pack_settings::{self, Settings};
use super::recipe::{Recipe, RecipeMod};
use super::refresh::{Changes, Plan};
use super::wire::{self, Hello, Reply};
use crate::launcher::console_bus;
use crate::launcher::content;
use crate::launcher::friends;
use crate::launcher::install_control;
use crate::launcher::instances;
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::launcher_log;
use crate::launcher::modpack;
use crate::launcher::pack_export::exporter::RowInfo;
use crate::launcher::pack_export::loader::GameStack;
use crate::launcher::server_list;

const CONNECT_WAIT: Duration = Duration::from_secs(25);
const REPLY_WAIT: Duration = Duration::from_secs(160);
const LAUNCH_WAIT: Duration = Duration::from_secs(30 * 60);
const INTERNET_WAIT: Duration = Duration::from_secs(3);
const ACCOUNTS: &str = "sessionserver.mojang.com:443";
pub(super) const GONE: &str = "Не вышло связаться с другом. Проверь, что у него открыты лаунчер и мир, и попробуй ещё раз";
const MEGABYTE: u64 = 1024 * 1024;
const PARALLEL: usize = 6;
const MARKER: &str = "world-call.json";
const DOORS: std::ops::Range<u16> = 47625..47635;
const RANDOM_PORTS: u16 = 32768;

pub(super) fn our_entry(world: &str, name: &str, ip: &str) -> bool {
    let port = ip.strip_prefix("127.0.0.1:").and_then(|p| p.parse::<u16>().ok());
    port.is_some_and(|p| DOORS.contains(&p) || (p >= RANDOM_PORTS && name == world))
}

async fn doorway(place: Ipv4Addr) -> std::io::Result<TcpListener> {
    for port in DOORS {
        if let Ok(listener) = TcpListener::bind((place, port)).await {
            return Ok(listener);
        }
    }
    TcpListener::bind((place, 0)).await
}

#[derive(Serialize, Deserialize)]
struct Marker {
    digest: String,
    #[serde(default)]
    pack: Option<String>,
    #[serde(default)]
    gifts: Vec<Gift>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    stack: String,
    #[serde(default)]
    mods: Vec<RecipeMod>,
}

impl Marker {
    fn of(recipe: &Recipe, pack: Option<String>) -> Self {
        Self { digest: recipe.digest(), pack, gifts: Vec::new(), origin: recipe.origin.clone(), stack: recipe.stack(), mods: recipe.mods.clone() }
    }

    fn grows_into(&self, recipe: &Recipe) -> bool {
        self.origin.is_some() && self.origin == recipe.origin && self.stack == recipe.stack()
    }

    fn read(game_dir: &Path) -> Option<Self> {
        serde_json::from_slice(&std::fs::read(game_dir.join(".blau").join(MARKER)).ok()?).ok()
    }

    fn write(&self, game_dir: &Path) -> Result<(), String> {
        let dir = game_dir.join(".blau");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let body = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(MARKER), body).map_err(|e| e.to_string())
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct WayView {
    pub line: Option<wire::Line>,
}

pub struct Visit {
    endpoint: Endpoint,
    host: EndpointAddr,
    secret: Secret,
    nick: String,
    pub recipe: Recipe,
    connection: tokio::sync::Mutex<Connection>,
    tasks: Mutex<Vec<AbortHandle>>,
    left: AtomicBool,
    shared: bool,
}

async fn greet(endpoint: &Endpoint, host: &EndpointAddr, secret: &Secret, nick: &str) -> Result<(Connection, Recipe), String> {
    let connection = tokio::time::timeout(CONNECT_WAIT, endpoint.connect(host.clone(), wire::ALPN))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or(GONE)?;
    let talk = async {
        let (mut send, mut recv) = connection.open_bi().await.map_err(|e| e.to_string())?;
        wire::send(&mut send, &Hello { secret: content::hex(secret), nick: nick.into() }).await?;
        wire::receive::<Reply>(&mut recv, wire::REPLY_LIMIT).await
    };
    let reply = tokio::time::timeout(REPLY_WAIT, talk)
        .await
        .map_err(|_| "Друг не ответил, попробуй ещё раз".to_string())?
        .map_err(|_| "Связь с другом прервалась, попробуй ещё раз".to_string())?;
    let refusal = match reply {
        Reply::Welcome(recipe) => {
            let recipe = recipe.checked()?;
            tokio::spawn(wire::note_line(connection.clone(), "хозяином".into()));
            return Ok((connection, recipe));
        }
        Reply::StaleLink => "Эта ссылка уже не работает, попроси друга прислать новую",
        Reply::Refused => "Друг не впустил в мир",
        Reply::Full => "В мире друга уже нет мест",
    };
    connection.close(0u32.into(), b"bye");
    Err(refusal.into())
}

fn installed(game_dir: &Path, recipe: &Recipe) -> bool {
    Marker::read(game_dir).is_some_and(|m| m.digest == recipe.digest()) && recipe.mods.iter().all(|m| game_dir.join("mods").join(&m.file).is_file())
}

enum Found {
    Own(String),
    Same(String, PathBuf),
    Older(String, PathBuf),
}

fn find_row(recipe: &Recipe) -> Option<Found> {
    let rows = instances::library_snapshot().ok()?.rows;
    let idle: Vec<(String, PathBuf)> = rows
        .into_iter()
        .filter_map(|r| instances::existing_game_dir(&r.row_id).map(|dir| (r.row_id, dir)))
        .filter(|(row_id, _)| install_control::row_idle_quiet(row_id))
        .collect();
    if let Some((row_id, dir)) = idle.iter().find(|(_, dir)| installed(dir, recipe)) {
        return Some(Found::Same(row_id.clone(), dir.clone()));
    }
    if let Some((row_id, _)) = idle.iter().find(|(row_id, dir)| Marker::read(dir).is_none() && twin(row_id, dir, recipe)) {
        return Some(Found::Own(row_id.clone()));
    }
    idle.into_iter().find(|(_, dir)| Marker::read(dir).is_some_and(|m| m.grows_into(recipe))).map(|(row_id, dir)| Found::Older(row_id, dir))
}

fn twin(row_id: &str, dir: &Path, recipe: &Recipe) -> bool {
    if recipe.loader.is_none() || recipe.mods.is_empty() {
        return false;
    }
    let Ok(row) = RowInfo::resolve(row_id) else { return false };
    let stack = GameStack::for_version(&row.version_id);
    stack.minecraft == recipe.minecraft && stack.loader == recipe.loader && recipe.lies_whole_in(&dir.join("mods"))
}

fn plan_for(dir: &Path, recipe: &Recipe) -> Result<Plan, String> {
    let old = Marker::read(dir).map(|m| m.mods).unwrap_or_default();
    Plan::make(dir, &old, recipe)
}

impl Visit {
    pub async fn knock(endpoint: Endpoint, host: EndpointAddr, secret: Secret, nick: &str) -> Result<Arc<Self>, String> {
        Self::come(endpoint, host, secret, nick, false).await
    }

    pub async fn knock_home(endpoint: Endpoint, host: EndpointAddr, code: &str, nick: &str) -> Result<Arc<Self>, String> {
        let (_, secret, _) = link::read(code).map(|found| match found {
            (_, _, Way::Home) => Ok(found),
            _ => Err(GONE.to_string()),
        })??;
        Self::come(endpoint, host, secret, nick, true).await
    }

    async fn come(endpoint: Endpoint, host: EndpointAddr, secret: Secret, nick: &str, shared: bool) -> Result<Arc<Self>, String> {
        match greet(&endpoint, &host, &secret, nick).await {
            Ok((connection, recipe)) => Ok(Arc::new(Self {
                endpoint,
                host,
                secret,
                nick: nick.into(),
                recipe,
                connection: tokio::sync::Mutex::new(connection),
                tasks: Mutex::new(Vec::new()),
                left: AtomicBool::new(false),
                shared,
            })),
            Err(e) => {
                if !shared {
                    endpoint.close().await;
                }
                Err(e)
            }
        }
    }

    pub async fn befriend(&self) -> Option<String> {
        if self.shared {
            return friends::Friends::name_of(&self.host.id).await;
        }
        let name = friends::Friends::vouch(self.host.id.to_string(), self.endpoint.id().to_string()).await;
        launcher_log::append_line(&format!("Мир друга: {}", if name.is_some() { "хозяин у меня в друзьях, моды передаст сам" } else { "хозяина среди друзей не нашёл" }));
        name
    }

    async fn lacking(&self, dir: &Path) -> Vec<Gift> {
        let (mods, gifts) = (dir.join("mods"), self.recipe.gifts.clone());
        tokio::task::spawn_blocking(move || gifts.into_iter().filter(|g| !gifts::lies_in(&mods, g)).collect()).await.unwrap_or_default()
    }

    pub async fn wanted(&self) -> Vec<Gift> {
        match find_row(&self.recipe) {
            Some(Found::Same(_, dir) | Found::Older(_, dir)) => self.lacking(&dir).await,
            Some(Found::Own(_)) => Vec::new(),
            None => self.recipe.gifts.clone(),
        }
    }

    pub async fn receive(&self, basket: &Basket, wanted: &[Gift], tell: &(dyn Fn(u64, u64) + Sync)) -> Result<(), String> {
        let total = wanted.iter().map(|g| g.size).sum();
        let mut before = 0;
        for gift in wanted {
            basket.bring(&self.endpoint, &self.host, gift, &|have| tell(before + have, total)).await?;
            before += gift.size;
        }
        Ok(())
    }

    async fn fetch_gifts(&self, app: &AppHandle, wanted: &[Gift]) -> Result<Option<Basket>, String> {
        if wanted.is_empty() {
            return Ok(None);
        }
        let basket = Basket::new()?;
        let shown = AtomicU64::new(u64::MAX);
        let tell = |have: u64, total: u64| {
            let (done, all) = (have / MEGABYTE, total.div_ceil(MEGABYTE).max(1));
            if shown.swap(done, Ordering::Relaxed) != done {
                let text = console_bus::tr("progress.friendMods", json!({ "done": done, "total": all }));
                console_bus::emit_progress(app, "modpack", done as u32, all as u32, text);
            }
        };
        tell(0, wanted.iter().map(|g| g.size).sum());
        self.receive(&basket, wanted, &tell).await?;
        Ok(Some(basket))
    }

    async fn lay_gifts(&self, dir: &Path, basket: Option<Basket>, wanted: &[Gift]) -> Result<(), String> {
        let Some(mut marker) = Marker::read(dir) else { return Ok(()) };
        let mods = dir.join("mods");
        for old in marker.gifts.iter().filter(|g| !self.recipe.gifts.contains(g) && !self.recipe.mods.iter().any(|m| m.sha1.eq_ignore_ascii_case(&g.sha1))) {
            if gifts::lies_in(&mods, old) {
                std::fs::remove_file(mods.join(&old.file)).map_err(|e| format!("{}: {e}", old.file))?;
            }
        }
        if let Some(basket) = basket {
            for gift in wanted {
                basket.put(gift, &mods).await?;
            }
        }
        marker.gifts = self.recipe.gifts.clone();
        marker.write(dir)
    }

    pub async fn row(&self, app: &AppHandle, label: &str, take: bool) -> Result<String, String> {
        let name = if label.is_empty() { self.recipe.name.as_str() } else { label };
        if let Some(found) = find_row(&self.recipe) {
            let (row_id, dir) = match found {
                Found::Own(row_id) => {
                    install_control::row_idle(&row_id, "Вход в мир друга")?;
                    launcher_log::append_line(&format!("Мир друга: точно такая сборка уже стоит — {row_id}"));
                    return Ok(row_id);
                }
                Found::Same(row_id, dir) => {
                    install_control::row_idle(&row_id, "Вход в мир друга")?;
                    self.remember(&dir)?;
                    (row_id, dir)
                }
                Found::Older(row_id, dir) => {
                    self.renew(app, &row_id, &dir, name).await?;
                    (row_id, dir)
                }
            };
            self.catch_up(app, &dir, name, take).await?;
            launcher_log::append_line(&format!("Мир друга: такая сборка уже есть — {row_id}"));
            return Ok(row_id);
        }
        jobs::run(app, Spec::new(Kind::Modpack, name), async {
            let wanted = if take { self.recipe.gifts.as_slice() } else { &[] };
            let basket = self.fetch_gifts(app, wanted).await?;
            let settings = self.settings(app).await;
            let pack = settings.as_ref().and(self.recipe.pack.clone());
            let done = modpack::install_index(app, &self.recipe.index(), name, settings.unwrap_or_default()).await?;
            let dir = instances::existing_game_dir(&done.row_id).ok_or("Сборка не найдена")?;
            Marker::of(&self.recipe, pack).write(&dir)?;
            if take {
                self.lay_gifts(&dir, basket, wanted).await?;
            }
            Ok(done.row_id)
        })
        .await
    }

    fn remember(&self, dir: &Path) -> Result<(), String> {
        let Some(old) = Marker::read(dir).filter(|m| m.origin.is_none() && self.recipe.origin.is_some()) else { return Ok(()) };
        Marker { gifts: old.gifts, ..Marker::of(&self.recipe, old.pack) }.write(dir)
    }

    async fn renew(&self, app: &AppHandle, row_id: &str, dir: &Path, name: &str) -> Result<(), String> {
        jobs::run(app, Spec::new(Kind::Modpack, name), async {
            let _row = jobs::hold(jobs::row_key(row_id)).await?;
            let (at, recipe) = (dir.to_path_buf(), self.recipe.clone());
            let plan = jobs::blocking(move || plan_for(&at, &recipe)).await?;
            self.stage(app, dir, &plan, name).await?;
            jobs::seal()?;
            install_control::row_idle(row_id, "Обновление сборки друга")?;
            let changes = plan.changes();
            let (at, recipe) = (dir.to_path_buf(), self.recipe.clone());
            jobs::blocking(move || {
                plan.apply(&at, &recipe)?;
                let old = Marker::read(&at);
                let (pack, gifts) = old.map(|m| (m.pack, m.gifts)).unwrap_or_default();
                Marker { gifts, mods: plan.ours, ..Marker::of(&recipe, pack) }.write(&at)
            })
            .await?;
            launcher_log::append_line(&format!("Мир друга: сборка {row_id} обновлена, модов добавлено {}, убрано {}", changes.add, changes.remove));
            Ok(())
        })
        .await
    }

    async fn stage(&self, app: &AppHandle, dir: &Path, plan: &Plan, name: &str) -> Result<(), String> {
        if plan.bring.is_empty() {
            return Ok(());
        }
        std::fs::create_dir_all(Plan::incoming(dir)).map_err(|e| e.to_string())?;
        let client = content::http()?;
        let total = plan.bring.len() as u32;
        let tell = |done: u32| console_bus::emit_progress(app, "modpack", done, total, console_bus::tr("progress.modpackFiles", json!({ "name": name, "done": done, "total": total })));
        tell(0);
        let client = &client;
        let parcels: Vec<(RecipeMod, PathBuf)> = plan.bring.iter().map(|m| (m.clone(), Plan::staged(dir, m))).collect();
        let mut coming = stream::iter(parcels.into_iter().map(|(m, dest)| async move {
            let urls = [m.url];
            content::download_verified(client, &urls, &m.sha1, &dest).await.map_err(|e| format!("{}: {e}", m.file))
        }))
        .buffer_unordered(PARALLEL);
        let mut done = 0;
        while let Some(result) = coming.next().await {
            result?;
            done += 1;
            tell(done);
        }
        Ok(())
    }

    async fn settings(&self, app: &AppHandle) -> Option<Settings> {
        let version = self.recipe.pack.as_deref()?;
        match pack_settings::fetch(app, version, &self.recipe.name).await {
            Ok(settings) => {
                launcher_log::append_line(&format!("Мир друга: настройки модпака {version}, файлов {}", settings.len()));
                Some(settings)
            }
            Err(e) => {
                launcher_log::append_line(&format!("Мир друга: настройки модпака {version} не скачались, захожу без них — {e}"));
                None
            }
        }
    }

    async fn catch_up(&self, app: &AppHandle, dir: &Path, name: &str, take: bool) -> Result<(), String> {
        let marker = Marker::read(dir);
        let old_settings = self.recipe.pack.is_some() && marker.as_ref().is_none_or(|m| m.pack != self.recipe.pack);
        let new_gifts = take && marker.as_ref().is_none_or(|m| m.gifts != self.recipe.gifts);
        let wanted = if take { self.lacking(dir).await } else { Vec::new() };
        if !old_settings && !new_gifts && wanted.is_empty() {
            return Ok(());
        }
        jobs::run(app, Spec::new(Kind::Modpack, name), async {
            let basket = self.fetch_gifts(app, &wanted).await?;
            let settings = if old_settings { self.settings(app).await } else { None };
            jobs::seal()?;
            if let Some(settings) = settings {
                pack_settings::lay(&settings, dir)?;
                let mut marker = marker.unwrap_or_else(|| Marker::of(&self.recipe, None));
                marker.pack = self.recipe.pack.clone();
                marker.write(dir)?;
            }
            if take {
                self.lay_gifts(dir, basket, &wanted).await?;
            }
            Ok(())
        })
        .await
    }

    pub async fn way(&self) -> Option<WayView> {
        if self.left.load(Ordering::SeqCst) {
            return None;
        }
        let line = self.connection.try_lock().ok().and_then(|c| wire::line_now(&c));
        Some(WayView { line })
    }

    pub async fn no_internet(&self) -> bool {
        self.shared && !matches!(tokio::time::timeout(INTERNET_WAIT, TcpStream::connect(ACCOUNTS)).await, Ok(Ok(_)))
    }

    pub async fn standing(&self) -> (bool, Option<Changes>) {
        let recipe = self.recipe.clone();
        let look = move || match find_row(&recipe) {
            Some(Found::Own(_) | Found::Same(..)) => (true, None),
            Some(Found::Older(_, dir)) => (false, plan_for(&dir, &recipe).ok().map(|p| p.changes())),
            None => (false, None),
        };
        tokio::task::spawn_blocking(look).await.unwrap_or((false, None))
    }

    pub fn tidy_servers(&self, row_id: &str) {
        let Some(dir) = instances::existing_game_dir(row_id) else { return };
        if let Err(e) = server_list::forget(&dir, |name, ip| our_entry(&self.recipe.name, name, ip)) {
            launcher_log::append_line(&format!("Мир друга: старый вход из списка серверов не убрался — {e}"));
        }
    }

    pub async fn open(self: &Arc<Self>, through_list: bool) -> Result<u16, String> {
        self.drop_tasks();
        let place = if through_list { Ipv4Addr::UNSPECIFIED } else { Ipv4Addr::LOCALHOST };
        let listener = doorway(place).await.map_err(|e| format!("Не вышло подготовить вход в мир: {e}"))?;
        let port = listener.local_addr().map_err(|e| e.to_string())?.port();
        self.keep(tokio::spawn(self.clone().listen(listener)).abort_handle());
        if through_list {
            self.keep(tokio::spawn(lan::beacon(self.recipe.name.clone(), port)).abort_handle());
        }
        Ok(port)
    }

    pub fn leave_after_game(self: &Arc<Self>, row_id: String) {
        let visit = self.clone();
        let task = tokio::spawn(async move {
            let began = Instant::now();
            let mut played = false;
            loop {
                tokio::time::sleep(Duration::from_secs(3)).await;
                let idle = install_control::row_idle_quiet(&row_id);
                played |= !idle;
                if idle && (played || began.elapsed() > LAUNCH_WAIT) {
                    break;
                }
            }
            visit.tidy_servers(&row_id);
            visit.leave_quietly().await;
        });
        self.keep(task.abort_handle());
    }

    fn keep(&self, task: AbortHandle) {
        self.tasks.lock().unwrap_or_else(|e| e.into_inner()).push(task);
    }

    fn drop_tasks(&self) {
        for task in self.tasks.lock().unwrap_or_else(|e| e.into_inner()).drain(..) {
            task.abort();
        }
    }

    pub async fn leave(&self) {
        self.drop_tasks();
        self.leave_quietly().await;
    }

    async fn leave_quietly(&self) {
        self.left.store(true, Ordering::SeqCst);
        if self.shared {
            self.connection.lock().await.close(0u32.into(), b"bye");
        } else {
            self.endpoint.close().await;
        }
    }

    #[cfg(test)]
    pub fn ids(&self) -> (String, String) {
        (self.host.id.to_string(), self.endpoint.id().to_string())
    }

    #[cfg(test)]
    pub async fn only_relay(&self) -> bool {
        self.connection.lock().await.paths().iter().all(|p| p.is_relay())
    }

    #[cfg(test)]
    pub async fn break_line(&self) {
        self.connection.lock().await.close(0u32.into(), b"test");
    }

    async fn listen(self: Arc<Self>, listener: TcpListener) {
        while !self.left.load(Ordering::SeqCst) {
            let Ok((game, peer)) = listener.accept().await else { return };
            let Ok(local) = game.local_addr() else { continue };
            if wire::same_computer(peer, local) {
                tokio::spawn(self.clone().carry(game));
            }
        }
    }

    async fn line(&self) -> Result<Connection, String> {
        let mut connection = self.connection.lock().await;
        if self.left.load(Ordering::SeqCst) {
            return Err("гость уже вышел".into());
        }
        if connection.close_reason().is_some() {
            *connection = greet(&self.endpoint, &self.host, &self.secret, &self.nick).await?.0;
        }
        Ok(connection.clone())
    }

    async fn carry(self: Arc<Self>, game: TcpStream) {
        let opened = async { self.line().await?.open_bi().await.map_err(|e| e.to_string()) }.await;
        match opened {
            Ok((send, recv)) => wire::bridge(game, send, recv).await,
            Err(e) => launcher_log::append_line(&format!("Мир друга: игра не дошла до мира — {e}")),
        }
    }
}
