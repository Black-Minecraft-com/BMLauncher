use tauri::{AppHandle, Emitter};

use crate::launcher::account_store;
use crate::launcher::console_bus;
use crate::launcher::content;
use crate::launcher::costume::{self, Step};
use crate::launcher::crash_doctor::{self, Relaunch};
use crate::launcher::ely;
use crate::launcher::home::{self, HomePersist};
use crate::launcher::instance_launch::InstanceLaunch;
use crate::launcher::instances;
use crate::launcher::jobs::{self, Spec};
use crate::launcher::launcher_log;
use crate::launcher::mod_requires;
use crate::launcher::msa;
use crate::launcher::official_vanilla;
use crate::launcher::paths;
use crate::launcher::pulse;
use crate::launcher::vanilla_install;
use crate::launcher::vanilla_launch;
use crate::launcher::version_track::VersionTracker;

use super::launch_checks::{LaunchVanillaOutcome, chosen_java_problem, log_launch_result, memory_shortage, started_or_bad_args};

async fn launch_auth(home: &HomePersist, nick: &str) -> Result<vanilla_launch::LaunchAuth, String> {
    match home.selected_account.as_deref().filter(|s| !s.is_empty()) {
        Some(uuid) => {
            if let Some(stored) = account_store::get(uuid).filter(|a| a.is_ely()) {
                if option_env!("BLAU_NO_OFFLINE").is_some() {
                    return Err("Вход через Ely.by в этой сборке выключен.".into());
                }
                launcher_log::append_line("Вход: аккаунт Ely.by, проверяю");
                let acc = ely::ensure_playable(stored).await?;
                launcher_log::append_line(&format!("Вход: Ely.by, ник {}{}", acc.name, if acc.agent.is_none() { ", без интернета" } else { "" }));
                return Ok(vanilla_launch::LaunchAuth {
                    name: acc.name,
                    uuid: Some(acc.uuid_hyphens),
                    token: acc.token,
                    unplugged: acc.agent.is_none(),
                    agent: acc.agent,
                    ely: true,
                });
            }
            launcher_log::append_line("Вход: аккаунт Microsoft, проверяю");
            let (acc, unplugged) = msa::for_launch(uuid).await?;
            launcher_log::append_line(&format!("Вход: Microsoft, ник {}{}", acc.name, if unplugged { ", без интернета" } else { "" }));
            Ok(vanilla_launch::LaunchAuth {
                name: acc.name,
                uuid: Some(acc.uuid_hyphens),
                token: acc.token,
                agent: None,
                ely: false,
                unplugged,
            })
        }
        None if option_env!("BLAU_NO_OFFLINE").is_none() => {
            if vanilla_launch::is_reserved_nick(nick) {
                return Err("Этот ник занят — выбери другой.".into());
            }
            launcher_log::append_line(&format!("Вход: офлайн, ник {nick}"));
            Ok(vanilla_launch::LaunchAuth::offline(nick))
        }
        None => Err("Сначала войди через Microsoft — аккаунтом, где куплен Minecraft.".into()),
    }
}

#[tauri::command]
pub async fn minecraft_launch_vanilla(
    app: AppHandle,
    version_id: String,
    nick: String,
) -> Result<LaunchVanillaOutcome, String> {
    let what = format!("Запуск версии {}", version_id.trim());
    launcher_log::append_line(&format!("{what}: нажата «Играть»"));
    pulse::step(pulse::Step::Press);
    crash_doctor::remember(version_id.trim(), Some(Relaunch { nick: nick.clone(), server: None, server_name: None, world: None }));
    let spec = Spec::launch(version_id.trim());
    let handle = app.clone();
    let out = jobs::run(&handle, spec, launch_vanilla(app, version_id, nick)).await;
    log_launch_result(&what, &out);
    out
}

async fn launch_vanilla(
    app: AppHandle,
    version_id: String,
    nick: String,
) -> Result<LaunchVanillaOutcome, String> {
    let vid = version_id.trim();
    let n = nick.trim();
    if vid.is_empty() {
        return Err("Не выбрана версия".into());
    }
    if n.is_empty() {
        return Err("Не выбран ник".into());
    }
    let mut home = home::load_home()?;
    let mut nick = n.to_string();
    InstanceLaunch::load(vid).apply_home(&mut home, &mut nick);
    let mc_ov = home.minecraft_directory.as_deref();

    if !official_vanilla::all_minecraft_profiles_present(vid, mc_ov)? {
        launcher_log::append_line(&format!("Версии {vid} не хватает файлов — докачиваю"));
        vanilla_install::ensure_vanilla_client(&app, vid, &home).await?;
    }

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;

    let skip_mojang_listing_gate = official_vanilla::loader_base_game_id(vid).is_some();
    if !skip_mojang_listing_gate {
        match official_vanilla::evaluate_official_update_prompt(vid, mc_ov, &client).await? {
            official_vanilla::OfficialUpdatePrompt::Proceed => {}
            official_vanilla::OfficialUpdatePrompt::NeedsChoice {
                base_version_id,
                remote_sha1,
                local_sha1,
            } => {
                return Ok(LaunchVanillaOutcome::NeedsOfficialUpdate {
                    base_version_id,
                    remote_sha1,
                    local_sha1,
                });
            }
        }
    }

    if let Ok((_, game_home)) = instances::resolve_launch_target(vid) {
        if let Some(offer) = content::gone_offer(vid, &game_home) {
            return Ok(LaunchVanillaOutcome::GoneMods(offer));
        }
    }

    let auth = launch_auth(&home, &nick).await?;
    let (run_version, over) = match costume::step(&app, vid, &home, &nick, &auth, true).await? {
        Step::Launch { version, over } => (version, over),
        Step::Ask(offer) => return Ok(LaunchVanillaOutcome::Costume(offer)),
    };
    if let Some(bad) = chosen_java_problem(vid) {
        return Ok(bad);
    }
    if let Some(low) = memory_shortage(&home) {
        return Ok(low);
    }
    if let Ok((game_version, game_home)) = instances::resolve_launch_target(vid) {
        if let Err(e) = mod_requires::before_launch(&app, vid, &game_version, &game_home).await {
            crash_doctor::refused(vid, &game_version, &game_home, &e);
            return Err(e);
        }
    }
    let own_dir = if over { Some(paths::version_home_path(vid, mc_ov)?) } else { None };
    costume::launching();
    crate::launcher::wearer::playing(&auth);
    let run = vanilla_launch::run_vanilla_client(&app, &run_version, &auth, &home, own_dir, over, vid, None).await;
    started_or_bad_args(run)
}

fn keep_as_main(app: &AppHandle, rid: &str) {
    remember_main(rid);
    let _ = app.emit("main-build-changed", rid);
}

fn remember_main(rid: &str) {
    let Ok(mut h) = home::load_home() else { return };
    if h.selected_version_id.as_deref() == Some(rid) {
        return;
    }
    h.selected_version_id = Some(rid.to_string());
    match home::save_home_keeping_storage(&h) {
        Ok(()) => launcher_log::append_line(&format!("Главная: большая карточка теперь {rid} — игрок запустил эту сборку")),
        Err(e) => launcher_log::append_line(&format!("Главная: не вышло сделать {rid} главной — {e}")),
    }
}

#[tauri::command]
pub async fn instances_launch_row(
    app: AppHandle,
    row_id: String,
    nick: String,
    server: Option<String>,
    server_name: Option<String>,
    world: Option<String>,
    kid: Option<crate::launcher::kid_guard::KidRules>,
) -> Result<LaunchVanillaOutcome, String> {
    let what = format!("Запуск сборки {}", row_id.trim());
    let to_server = server.as_deref().map(|s| format!(", сразу на сервер {s}")).unwrap_or_default();
    let to_world = world.as_deref().map(|w| format!(", сразу в мир «{w}»")).unwrap_or_default();
    launcher_log::append_line(&format!("{what}: нажата «Играть»{to_server}{to_world}"));
    pulse::step(pulse::Step::Press);
    let kid = kid.filter(|k| k.any());
    let guarded = kid.is_some();
    let rid = row_id.trim().to_string();
    let again = Relaunch { nick: nick.clone(), server: server.clone(), server_name: server_name.clone(), world: world.clone() };
    crash_doctor::remember(&rid, (!guarded).then_some(again));
    let handle = app.clone();
    let out = jobs::run(&handle, Spec::launch(&rid), launch_row(app, row_id, nick, server, server_name, world, kid)).await;
    if guarded {
        crate::launcher::kid_guard::disarm(&rid);
    }
    log_launch_result(&what, &out);
    out
}

pub(crate) async fn relaunch(app: AppHandle, row_id: String, how: Relaunch) -> Result<(), String> {
    let what = format!("Повторный запуск сборки {}", row_id.trim());
    let out = launch_row(app, row_id, how.nick, how.server, how.server_name, how.world, None).await;
    log_launch_result(&what, &out);
    match out? {
        LaunchVanillaOutcome::Started => Ok(()),
        _ => Err("Запуск ждёт ответа игрока".into()),
    }
}

async fn launch_row(
    app: AppHandle,
    row_id: String,
    nick: String,
    server: Option<String>,
    server_name: Option<String>,
    world: Option<String>,
    kid: Option<crate::launcher::kid_guard::KidRules>,
) -> Result<LaunchVanillaOutcome, String> {
    let server = server.map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    let world = world.map(|w| w.trim().to_string()).filter(|w| !w.is_empty());
    if let Some(rules) = &kid {
        if crate::launcher::kid_guard::time_over(row_id.trim(), rules) {
            launcher_log::append_line(&format!("Детский ярлык {}: время на сегодня закончилось, игру не запускаю", row_id.trim()));
            crate::launcher::kid_guard::notice_time_over(&app);
            return Err("На сегодня время игры закончилось".into());
        }
    }
    let kid_world = world.clone().filter(|_| server.is_none());
    let join = match (&server, world) {
        (Some(s), _) => Some(crate::launcher::instance_prefs::JoinTarget::Server(s.clone())),
        (None, Some(w)) => Some(crate::launcher::instance_prefs::JoinTarget::World(w)),
        _ => None,
    };
    let rid = row_id.trim();
    let n = nick.trim();
    if rid.is_empty() {
        return Err("Не выбрана сборка".into());
    }
    if n.is_empty() {
        return Err("Не выбран ник".into());
    }
    let is_copy = instances::copy_source(rid).ok().flatten().is_some();
    if is_copy && instances::existing_game_dir(rid).is_none() {
        launcher_log::append_line(&format!(
            "Сборка {rid}: её папки нет — похоже, удалили; моды, миры и настройки сборки пропали, создаю пустую папку"
        ));
    }
    let (vid, game_home) = match instances::resolve_launch_target(rid) {
        Ok(target) => target,
        Err(e) if !is_copy => {
            launcher_log::append_line(&format!(
                "Сборка {rid}: файлов версии нет (папку удалили?) — скачиваю {rid} заново"
            ));
            let home = home::load_home()?;
            vanilla_install::ensure_vanilla_client(&app, rid, &home)
                .await
                .map_err(|err| format!("{e}: заново скачать {rid} не вышло — {err}"))?;
            instances::resolve_launch_target(rid)?
        }
        Err(e) => return Err(e),
    };
    launcher_log::append_line(&format!("Сборка {rid}: версия {vid}, папка {}", game_home.display()));
    keep_as_main(&app, rid);
    if kid.is_none() {
        if let Some(offer) = VersionTracker::check(rid, &vid, &game_home).await {
            return Ok(LaunchVanillaOutcome::NeedsTrackUpdate(offer));
        }
    }
    if let (Some(rules), Some(w)) = (&kid, kid_world.as_deref()) {
        if rules.backup {
            let dir = game_home.clone();
            let w = w.to_string();
            let copied = tokio::task::spawn_blocking(move || crate::launcher::world_backup::WorldBackup::new(&dir).copy_world(&w))
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r);
            match copied {
                Ok(path) => launcher_log::append_line(&format!("Детский ярлык: копия мира перед игрой — {}", path.display())),
                Err(e) => launcher_log::append_line(&format!("Детский ярлык: копию мира сделать не вышло, играем без неё — {e}")),
            }
        }
    }
    if kid.is_none() {
        let (row, dir, version) = (rid.to_string(), game_home.clone(), vid.clone());
        let _ = tokio::task::spawn_blocking(move || crate::launcher::sync::before_game(&row, &dir, &version)).await;
    }
    crate::launcher::game_options::ControlsSeed::apply(&game_home, true, &vid);
    if let Some(addr) = server.as_deref() {
        if let Err(e) = crate::launcher::server_list::remember(&game_home, server_name.as_deref().unwrap_or_default(), addr) {
            console_bus::push(&app, format!("servers.dat: {e}"));
        }
    }
    let mut home = home::load_home()?;
    let mut nick = n.to_string();
    InstanceLaunch::load(rid).apply_home(&mut home, &mut nick);
    let mc_ov = home.minecraft_directory.as_deref();
    let mut game_override = {
        let profile_home = paths::MinecraftPaths::resolve(mc_ov)?.version_home_path(&vid);
        if game_home == profile_home {
            None
        } else {
            Some(game_home.clone())
        }
    };

    if !official_vanilla::all_minecraft_profiles_present(&vid, mc_ov)? {
        launcher_log::append_line(&format!("Версии {vid} не хватает файлов — докачиваю"));
        vanilla_install::ensure_vanilla_client(&app, &vid, &home).await?;
    }

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;

    let skip_mojang_listing_gate = kid.is_some() || official_vanilla::loader_base_game_id(&vid).is_some();
    if !skip_mojang_listing_gate {
        match official_vanilla::evaluate_official_update_prompt(&vid, mc_ov, &client).await? {
            official_vanilla::OfficialUpdatePrompt::Proceed => {}
            official_vanilla::OfficialUpdatePrompt::NeedsChoice {
                base_version_id,
                remote_sha1,
                local_sha1,
            } => {
                return Ok(LaunchVanillaOutcome::NeedsOfficialUpdate {
                    base_version_id,
                    remote_sha1,
                    local_sha1,
                });
            }
        }
    }

    if kid.is_none() {
        if let Some(offer) = content::gone_offer(rid, &game_home) {
            return Ok(LaunchVanillaOutcome::GoneMods(offer));
        }
    }

    let auth = launch_auth(&home, &nick).await?;
    let (run_version, over) = match costume::step(&app, &vid, &home, &nick, &auth, kid.is_none()).await? {
        Step::Launch { version, over } => (version, over),
        Step::Ask(offer) => return Ok(LaunchVanillaOutcome::Costume(offer)),
    };
    if let Some(bad) = chosen_java_problem(rid) {
        return Ok(bad);
    }
    if kid.is_none() {
        if let Some(low) = memory_shortage(&home) {
            return Ok(low);
        }
    }
    if let Err(e) = mod_requires::before_launch(&app, rid, &vid, &game_home).await {
            crash_doctor::refused(rid, &vid, &game_home, &e);
            return Err(e);
        }
    if over {
        game_override = Some(game_home);
    }
    if let Some(rules) = &kid {
        if rules.quiet {
            home.while_gaming = crate::launcher::retreat::Retreat::AtOnce;
        }
        if crate::launcher::kid_guard::cold_quiet() {
            home.quit_when_game_closed = true;
        }
    }
    if let Some(rules) = &kid {
        crate::launcher::kid_guard::arm(rid, rules, kid_world.as_deref());
    }
    costume::launching();
    crate::launcher::wearer::playing(&auth);
    let run = vanilla_launch::run_vanilla_client(&app, &run_version, &auth, &home, game_override, over, rid, join.as_ref()).await;
    started_or_bad_args(run)
}
