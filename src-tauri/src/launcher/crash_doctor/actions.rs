use std::path::{Path, PathBuf};

use tauri::AppHandle;

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::curseforge;
use crate::launcher::install_control;
use crate::launcher::instance_lock;
use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::instances;
use crate::launcher::java_resolve::JavaSource;
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::launch_tweaks;
use crate::launcher::launcher_log;
use crate::launcher::mod_dupes;
use crate::launcher::mod_requires::{self, Modrinth, Renewal};
use crate::launcher::world_backup::WorldBackup;
use crate::launcher::world_twin;

use super::diagnosis::{CrashKind, Diagnosis};
use super::journal::{self, Entry};
use super::checkup::{Checkup, Place};
use super::offers::{self, wish_for};
use super::steps::{Action, Step};
use super::{clear_row, keep, memory_of, repairs, trouble_of, troubles};

#[tauri::command]
pub fn doctor_troubles() -> Vec<Diagnosis> {
    troubles().iter().flat_map(|all| all.values().cloned()).collect()
}

pub(super) fn place<'a>(row_id: &'a str, game_dir: &'a Path, target: &'a InstanceTarget) -> Place<'a> {
    Place {
        row_id,
        game_dir,
        loader: target.loader.as_deref(),
        game: Some(target.game_version.as_str()),
        locked: instance_lock::is_locked(row_id),
        tweaked: false,
        memory: memory_of(row_id, game_dir),
    }
}

#[tauri::command]
pub async fn doctor_checkup(row_id: String) -> Result<Checkup, String> {
    let rid = row_id.trim().to_string();
    install_control::row_idle(&rid, "Осмотр сборки")?;
    let (version, game_dir) = instances::resolve_launch_target(&rid)?;
    let target = content::target_for_version(&version);
    let (id, dir, to) = (rid.clone(), game_dir.clone(), target.clone());
    let mut seen = tokio::task::spawn_blocking(move || {
        let old = trouble_of(&id);
        let tweaked = old.as_ref().is_some_and(|d| d.steps.iter().any(|s| s.action == Action::WithoutArgs));
        Place { tweaked, ..place(&id, &dir, &to) }.look(old)
    })
    .await
    .map_err(|e| e.to_string())?;
    launcher_log::append_line(&format!("Пиксель-доктор: осмотрел «{rid}» без запуска — {:?}", seen.verdict));
    let Some(d) = seen.diagnosis.as_mut() else {
        clear_row(&rid);
        return Ok(seen);
    };
    journal::read(|j| j.drop_failed(d));
    if let Ok(net) = Modrinth::new() {
        offers::check(&net, &game_dir, &target, d).await;
    }
    keep(d.clone());
    Ok(seen)
}

#[tauri::command]
pub fn doctor_history(row_id: String) -> Vec<Entry> {
    journal::read(|j| j.history(row_id.trim()))
}

fn newest_java() -> u32 {
    crate::launcher::java_runtime::JAVA_VENDORS.iter().flat_map(|(_, _, m)| m.iter().copied()).max().unwrap_or(25)
}

fn fix_java(d: &Diagnosis) -> Result<(), String> {
    match (d.kind, d.java_source) {
        (CrashKind::Java, _) => {
            let need = d.java.unwrap_or_else(newest_java);
            InstancePrefsStore::update(&d.row_id, |p| repairs::set_java(p, Some(need))).map(|_| ())
        }
        (CrashKind::JavaTooNew, _) | (CrashKind::BadJava, Some(JavaSource::Chosen)) => {
            InstancePrefsStore::update(&d.row_id, |p| repairs::set_java(p, None)).map(|_| ())
        }
        (CrashKind::BadJava, Some(JavaSource::Launcher)) => {
            let key = d.java_path.as_deref().and_then(|p| crate::launcher::java_resolve::launcher_runtime_key(&PathBuf::from(p)));
            key.map_or(Ok(()), |k| crate::launcher::java_runtime::remove_bundled_runtime(&k))
        }
        _ => Ok(()),
    }
}

pub(super) fn on_files(game_dir: &Path, game: &str, step: &Step) -> Option<Result<(), String>> {
    let target = step.file.as_deref().unwrap_or_default();
    match step.action {
        Action::DisableMod => {
            let mut files = step.also_files.clone();
            files.push(target.to_string());
            Some(repairs::disable_mods(game_dir, &files))
        }
        Action::RemoveDuplicate => Some(mod_dupes::drop_extra(game_dir, target).and_then(|gone| {
            if gone.is_empty() { Err("Второго такого мода уже нет".into()) } else { Ok(()) }
        })),
        Action::ResetConfig => Some(repairs::reset_config(game_dir, target)),
        Action::DisableShaders => Some(repairs::disable_shaders(game_dir)),
        Action::DisablePack => Some(repairs::disable_pack(game_dir, target)),
        Action::FixPack => Some(repairs::fix_pack(game_dir, game, target)),
        Action::WorldWithoutPack => Some(world_twin::without_pack(game_dir, step.name.as_deref().unwrap_or_default(), target).map(|_| ())),
        Action::CopyWorld => Some(WorldBackup::new(game_dir).copy_world(step.name.as_deref().unwrap_or_default()).map(|_| ())),
        _ => None,
    }
}

async fn replace_mod(app: &AppHandle, d: &Diagnosis, game_dir: &Path, file: &str) -> Result<(), String> {
    if let Some((key, _)) = mod_requires::curseforge_key(game_dir, file) {
        return curseforge::install_version(app, &d.row_id, &key, "mod", None).await.map(|_| ());
    }
    let target = content::instance_target(&d.row_id)?;
    let net = Modrinth::new()?;
    Renewal { net: &net, game_dir, target: &target, file, wish: wish_for(d.kind) }.run().await.map(|_| ())
}

pub(super) async fn run(app: &AppHandle, d: &Diagnosis, step: &Step, by_itself: bool) -> Result<(), String> {
    let row_id = d.row_id.as_str();
    if step.is_change() {
        instance_lock::guard(row_id)?;
    }
    let (version, game_dir) = instances::resolve_launch_target(row_id)?;
    let (dir, on_disk) = (game_dir.clone(), step.clone());
    let game = content::target_for_version(&version).game_version;
    let done = tokio::task::spawn_blocking(move || on_files(&dir, &game, &on_disk)).await.map_err(|e| e.to_string())?;
    if let Some(done) = done {
        done?;
    } else {
        match step.action {
            Action::InstallMissing if by_itself => mod_requires::add_missing(app, row_id, &d.needs).await.map(|_| ())?,
            Action::InstallMissing => {
                let mut needs = d.needs.clone();
                mod_requires::merge(&mut needs, mod_requires::instance_needs(row_id)?);
                mod_requires::fix(app, row_id, &needs).await.map(|_| ())?;
            }
            Action::ReplaceMod => replace_mod(app, d, &game_dir, step.file.as_deref().unwrap_or_default()).await?,
            Action::FixJava => fix_java(d)?,
            Action::MoreMemory | Action::LessMemory => {
                let mb = step.mb.ok_or("Не понял, сколько памяти поставить")?;
                let common = launch_tweaks::load();
                InstancePrefsStore::update(row_id, |p| repairs::set_memory(p, &common, mb))?;
            }
            Action::WithoutArgs => launch_tweaks::launch_tweaks_disable(Some(row_id.to_string()))?,
            _ => {}
        }
    }
    let what = step.name.as_deref().or(step.file.as_deref()).unwrap_or_default();
    let who = if by_itself { "сам" } else { "по кнопке" };
    launcher_log::append_line(&format!("Пиксель-доктор: «{row_id}» — {who} сделал {:?} {what} {}", step.action, step.mb.map(|m| format!("{m} МБ")).unwrap_or_default()));
    journal::change(|j| j.stepped(row_id, step, by_itself));
    Ok(())
}

#[tauri::command]
pub async fn doctor_take_step(app: AppHandle, row_id: String, action: Action) -> Result<(), String> {
    let rid = row_id.trim();
    let found = trouble_of(rid).and_then(|d| d.steps.iter().find(|s| s.action == action).cloned().map(|s| (d, s)));
    let Some((diag, step)) = found else {
        return Err("Эта подсказка уже устарела, запусти игру ещё раз".into());
    };
    install_control::row_idle(rid, "Починка сборки")?;
    if matches!(step.action, Action::InstallMissing | Action::ReplaceMod) {
        let title = step.name.as_deref().unwrap_or_default();
        jobs::run(&app, Spec::new(Kind::Mod, title).on_row(rid), run(&app, &diag, &step, false)).await?;
    } else {
        run(&app, &diag, &step, false).await?;
    }
    if step.action != Action::CopyWorld {
        clear_row(rid);
    } else {
        let mut left = diag;
        left.steps.retain(|s| s.action != action);
        keep(left);
    }
    Ok(())
}
