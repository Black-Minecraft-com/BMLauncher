use std::net::Ipv4Addr;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use iroh::endpoint::Connection;
use iroh::{Endpoint, EndpointAddr};
use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tokio::net::{TcpListener, TcpStream};
use tokio::task::AbortHandle;

use super::lan;
use super::link::Secret;
use super::recipe::Recipe;
use super::wire::{self, Hello, Reply};
use crate::launcher::content;
use crate::launcher::install_control;
use crate::launcher::instances;
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::launcher_log;
use crate::launcher::modpack;
use crate::launcher::server_list;

const CONNECT_WAIT: Duration = Duration::from_secs(25);
const REPLY_WAIT: Duration = Duration::from_secs(160);
const LAUNCH_WAIT: Duration = Duration::from_secs(30 * 60);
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
}

async fn greet(endpoint: &Endpoint, host: &EndpointAddr, secret: &Secret, nick: &str) -> Result<(Connection, Recipe), String> {
    let connection = tokio::time::timeout(CONNECT_WAIT, endpoint.connect(host.clone(), wire::ALPN))
        .await
        .ok()
        .and_then(Result::ok)
        .ok_or("Не вышло связаться с другом. Проверь, что у него открыты лаунчер и мир, и попробуй ещё раз")?;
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
    let marker = std::fs::read(game_dir.join(".blau").join(MARKER)).ok().and_then(|raw| serde_json::from_slice::<Marker>(&raw).ok());
    marker.is_some_and(|m| m.digest == recipe.digest()) && recipe.mods.iter().all(|m| game_dir.join("mods").join(&m.file).is_file())
}

fn find_row(recipe: &Recipe) -> Option<(String, PathBuf)> {
    let rows = instances::library_snapshot().ok()?.rows;
    rows.into_iter()
        .filter_map(|r| instances::existing_game_dir(&r.row_id).map(|dir| (r.row_id, dir)))
        .find(|(row_id, dir)| installed(dir, recipe) && install_control::row_idle_quiet(row_id))
}

impl Visit {
    pub async fn knock(endpoint: Endpoint, host: EndpointAddr, secret: Secret, nick: &str) -> Result<Arc<Self>, String> {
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
            })),
            Err(e) => {
                endpoint.close().await;
                Err(e)
            }
        }
    }

    pub async fn row(&self, app: &AppHandle, label: &str) -> Result<String, String> {
        if let Some((row_id, _)) = find_row(&self.recipe) {
            install_control::row_idle(&row_id, "Вход в мир друга")?;
            launcher_log::append_line(&format!("Мир друга: такая сборка уже есть — {row_id}"));
            return Ok(row_id);
        }
        let name = if label.is_empty() { self.recipe.name.as_str() } else { label };
        let done = jobs::run(app, Spec::new(Kind::Modpack, name), modpack::install_index(app, &self.recipe.index(), name)).await?;
        let dir = instances::existing_game_dir(&done.row_id).ok_or("Сборка не найдена")?.join(".blau");
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let body = serde_json::to_vec(&Marker { digest: self.recipe.digest() }).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(MARKER), body).map_err(|e| e.to_string())?;
        Ok(done.row_id)
    }

    pub async fn way(&self) -> Option<WayView> {
        if self.left.load(Ordering::SeqCst) {
            return None;
        }
        let line = self.connection.try_lock().ok().and_then(|c| wire::line_now(&c));
        Some(WayView { line })
    }

    pub fn has_build(&self) -> bool {
        find_row(&self.recipe).is_some()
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
        self.endpoint.close().await;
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
