use std::sync::{Arc, Mutex, MutexGuard};

use iroh::endpoint::Connection;
use iroh::{EndpointId, SecretKey};
use serde::Serialize;
use tauri::AppHandle;

use super::auto;
use super::gifts::Gift;
use super::guest::{self, Visit, WayView};
use super::host::{Host, HostView};
use super::lan::Watcher;
use super::link::{self, Way};
use super::recipe;
use super::refresh::Changes;
use super::wire;
use crate::launcher::friends::Friends;
use crate::launcher::install_control;
use crate::launcher::instances;
use crate::launcher::kid_guard;
use crate::launcher::launcher_log;

static HOST: Mutex<Option<Arc<Host>>> = Mutex::new(None);
static PASS: Mutex<Option<(String, SecretKey)>> = Mutex::new(None);
static VISIT: Mutex<Option<Arc<Visit>>> = Mutex::new(None);

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InviteView {
    pub name: String,
    pub minecraft: String,
    pub loader: Option<String>,
    pub mods: usize,
    pub size: u64,
    pub missing: Vec<String>,
    pub gifts: Vec<Gift>,
    pub has_build: bool,
    pub changes: Option<Changes>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EntryView {
    pub row_id: String,
    pub address: String,
    pub through_list: bool,
    pub no_internet: bool,
}

fn hold<T>(slot: &'static Mutex<Option<T>>) -> MutexGuard<'static, Option<T>> {
    slot.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn allowed() -> Result<(), String> {
    if kid_guard::gate_on() {
        return Err("Включён пример на вход в лаунчер, поэтому игра с друзьями закрыта".into());
    }
    Ok(())
}

fn host() -> Result<Arc<Host>, String> {
    hold(&HOST).clone().filter(|h| !h.is_stopped()).ok_or_else(|| "Мир для друзей сейчас закрыт".into())
}

pub fn is_hosting() -> bool {
    host().is_ok()
}

pub fn can_host(row_id: &str) -> bool {
    host().map_or(true, |h| h.row_id() == row_id)
}

#[cfg(test)]
pub static ONE_HOST: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[cfg(test)]
pub fn pretend(made: Option<Arc<Host>>) {
    *hold(&HOST) = made;
}

pub fn trust(door: &str, guest: &str, friend: &str) -> bool {
    kid_guard::transfer_allowed() && host().is_ok_and(|h| h.trust(door, guest, friend))
}

pub fn open_label() -> Option<String> {
    allowed().ok()?;
    host().ok()?.open_label()
}

pub async fn entry_for(friend: &str, welcome: bool) -> Option<String> {
    allowed().ok()?;
    let host = host().ok()?;
    host.open_label()?;
    let way = if welcome && !host.was_shown_out(friend) { Way::Direct } else { Way::Private };
    host.invite(way).await.ok()
}

pub fn home_entry(door: EndpointId) -> Option<String> {
    allowed().ok()?;
    let host = host().ok()?;
    host.open_label()?;
    host.invite_home(door).ok()
}

pub fn is_home_of(code: &str, door: &EndpointId) -> bool {
    matches!(link::read(code), Ok((id, _, Way::Home)) if id == *door)
}

pub async fn receive_at_home(connection: Connection) {
    match allowed().and_then(|()| host()) {
        Ok(host) => host.receive_at_home(connection).await,
        Err(_) => connection.close(0u32.into(), b"no world"),
    }
}

pub fn let_in(friend: &str, guest: EndpointId) {
    if let Ok(host) = host() {
        host.let_in(friend, guest);
    }
}

pub fn forget(friend: &str) {
    if let Ok(host) = host() {
        host.forget(friend);
    }
}

pub fn keep_pass(code: &str, key: SecretKey) {
    *hold(&PASS) = Some((code.into(), key));
}

fn key_for(code: &str) -> SecretKey {
    hold(&PASS).as_ref().filter(|(of, _)| of == code.trim()).map_or_else(wire::new_key, |(_, key)| key.clone())
}

pub fn is_visiting() -> bool {
    hold(&VISIT).is_some()
}

fn visit() -> Result<Arc<Visit>, String> {
    hold(&VISIT).clone().ok_or_else(|| "Сначала открой ссылку друга".into())
}

#[tauri::command]
pub fn world_call_state() -> Option<HostView> {
    host().ok().map(|h| h.view())
}

#[tauri::command]
pub fn world_call_running(row_id: String) -> bool {
    !install_control::row_idle_quiet(row_id.trim())
}

#[tauri::command]
pub async fn world_call_start(app: AppHandle, row_id: String) -> Result<HostView, String> {
    auto::decline(None);
    begin(app, row_id.trim()).await
}

pub async fn begin(app: AppHandle, row_id: &str) -> Result<HostView, String> {
    allowed()?;
    if install_control::row_idle_quiet(row_id) {
        return Err("Сначала запусти эту сборку и зайди в свой мир".into());
    }
    if crate::launcher::sandbox::wanted(row_id) {
        return Err(crate::launcher::sandbox::NO_FRIENDS.into());
    }
    if let Ok(now) = host() {
        if now.row_id() == row_id {
            return Ok(now.view());
        }
        now.stop().await;
    }
    let watcher = Watcher::open()?;
    let label = instances::library_snapshot()?.rows.into_iter().find(|r| r.row_id == row_id).map(|r| r.label).unwrap_or_else(|| row_id.into());
    let made = Host::new(Some(app), row_id, &label, auto::texts(), wire::endpoint(Way::Private).await?);
    let old = hold(&HOST).replace(made.clone());
    if let Some(old) = old.filter(|h| !h.is_stopped()) {
        old.stop().await;
    }
    made.start(watcher);
    launcher_log::append_line(&format!("Мир для друзей: жду открытый мир в сборке {row_id}"));
    Ok(made.view())
}

#[tauri::command]
pub async fn world_call_invite(private: bool) -> Result<String, String> {
    host()?.invite(if private { Way::Private } else { Way::Direct }).await
}

#[tauri::command]
pub fn world_call_answer(id: String, yes: bool) -> Result<(), String> {
    host()?.answer(&id, yes)
}

#[tauri::command]
pub fn world_call_remove(id: String) -> Result<(), String> {
    host()?.remove(&id);
    Ok(())
}

#[tauri::command]
pub async fn world_call_stop() {
    let old = hold(&HOST).take();
    if let Some(old) = old {
        auto::decline(old.port());
        old.stop().await;
    }
}

#[tauri::command]
pub async fn world_call_knock(code: String, nick: String) -> Result<InviteView, String> {
    allowed()?;
    let (id, secret, way) = link::read(&code)?;
    world_call_leave().await;
    launcher_log::append_line("Мир друга: стучусь по ссылке");
    let nick = wire::clean_nick(&nick);
    let made = if way == Way::Home {
        let (endpoint, address) = Friends::way_home(&id).await.ok_or(guest::GONE)?;
        Visit::knock_home(endpoint, address, &code, &nick).await?
    } else {
        Visit::knock(wire::endpoint_as(way, key_for(&code)).await?, id.into(), secret, &nick).await?
    };
    let (has_build, changes) = made.standing().await;
    let recipe = &made.recipe;
    let view = InviteView {
        name: recipe.name.clone(),
        minecraft: recipe.minecraft.clone(),
        loader: recipe.loader.clone(),
        mods: recipe.mods.len(),
        size: recipe.mods.iter().fold(0, |sum, m| sum.saturating_add(m.size)),
        missing: recipe.hopeless(),
        gifts: made.wanted().await,
        has_build,
        changes,
    };
    let old = hold(&VISIT).replace(made);
    if let Some(old) = old {
        old.leave().await;
    }
    Ok(view)
}

#[tauri::command]
pub async fn world_call_befriend() -> Result<Option<String>, String> {
    allowed()?;
    if !kid_guard::transfer_allowed() {
        return Ok(None);
    }
    Ok(visit()?.befriend().await)
}

#[tauri::command]
pub async fn world_call_enter(app: AppHandle, through_list: bool, label: String, take: bool) -> Result<EntryView, String> {
    allowed()?;
    let visit = visit()?;
    let row_id = visit.row(&app, &recipe::plain_text(&label, recipe::MAX_NAME), take && kid_guard::transfer_allowed()).await?;
    if crate::launcher::sandbox::wanted(&row_id) {
        return Err(crate::launcher::sandbox::NO_FRIENDS.into());
    }
    visit.tidy_servers(&row_id);
    let no_internet = visit.no_internet().await;
    let through_list = through_list || no_internet;
    let port = visit.open(through_list).await?;
    visit.leave_after_game(row_id.clone());
    Ok(EntryView { row_id, address: format!("127.0.0.1:{port}"), through_list, no_internet })
}

#[tauri::command]
pub async fn world_call_way() -> Option<WayView> {
    visit().ok()?.way().await
}

#[tauri::command]
pub async fn world_call_leave() {
    let old = hold(&VISIT).take();
    if let Some(old) = old {
        old.leave().await;
    }
}
