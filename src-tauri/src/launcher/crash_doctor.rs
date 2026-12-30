mod actions;
mod blame;
mod causes;
mod checkup;
mod configs;
mod describe;
mod diagnosis;
mod exam;
mod excerpt;
mod jar_book;
mod journal;
#[cfg(test)]
mod lab;
mod loaders;
mod mods;
mod offers;
mod output;
mod packs;
mod repairs;
mod search;
mod second_chance;
mod server_exit;
#[cfg(test)]
mod server_log;
mod signs;
mod steps;
mod story;
#[cfg(test)]
mod tests;
mod text;
mod words;
mod worlds;

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use diagnosis::Diagnosis;
use exam::{Scene, examine};
use output::collect_lines;
use tauri::{AppHandle, Emitter};

use crate::launcher::auto_memory;
use crate::launcher::commands;
use crate::launcher::content;
use crate::launcher::home;
use crate::launcher::instance_lock;
use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::instances;
use crate::launcher::launcher_log;
use crate::launcher::minecraft_log_hints;
use crate::launcher::mod_requires::Stores;

pub use actions::{doctor_checkup, doctor_history, doctor_take_step, doctor_troubles};
pub(crate) use mods::jar_mod_ids;
pub use output::{CrashWatch, GameOutput};
pub(crate) use second_chance::{Relaunch, remember};

const QUICK: Duration = Duration::from_secs(90);

static TROUBLES: Mutex<Option<HashMap<String, Diagnosis>>> = Mutex::new(None);

fn troubles() -> MutexGuard<'static, Option<HashMap<String, Diagnosis>>> {
    TROUBLES.lock().unwrap_or_else(PoisonError::into_inner)
}

fn trouble_of(row_id: &str) -> Option<Diagnosis> {
    troubles().as_ref()?.get(row_id).cloned()
}

fn keep(diag: Diagnosis) {
    troubles().get_or_insert_default().insert(diag.row_id.clone(), diag);
}

pub fn clear_row(row_id: &str) {
    if let Some(all) = troubles().as_mut() {
        all.remove(row_id);
    }
}

pub(crate) fn forget(row_id: &str) {
    clear_row(row_id);
    journal::forget(row_id);
}

pub(crate) fn refused(row_id: &str, version_id: &str, game_dir: &Path, why: &str) {
    if why.contains("Отменено") {
        return;
    }
    let target = content::target_for_version(version_id);
    let place = actions::place(row_id, game_dir, &target);
    if let Some(d) = place.refusal() {
        keep(d);
    }
}

fn publish(app: &AppHandle, diag: Diagnosis) {
    keep(diag.clone());
    let _ = app.emit("game-crashed", &diag);
}

pub fn inspect(app: &AppHandle, watch: CrashWatch, code: Option<i32>, shared_dir: bool) -> bool {
    let CrashWatch { row_id, game_dir, output, readers, started, hint_generation, java_path, java_source, tweaked } = watch;
    let Some(code) = code else {
        return false;
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while readers.iter().any(|r| !r.is_finished()) && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let stuck = readers.iter().filter(|r| !r.is_finished()).count();
    if stuck > 0 {
        launcher_log::append_line(&format!(
            "Пиксель-доктор: вывод игры «{row_id}» не закрылся за 5 с (потоков: {stuck}) — разбираю то, что успел прочитать"
        ));
    }
    for r in readers.into_iter().filter(|r| r.is_finished()) {
        let _ = r.join();
    }
    let (lines, has_report) = collect_lines(&game_dir, &output, started, shared_dir);
    let played = started.elapsed().unwrap_or(Duration::MAX);
    let target = instances::resolve_launch_target(&row_id).ok().map(|(vid, _)| content::target_for_version(&vid));
    let seen = examine(&Scene {
        row_id: &row_id,
        game_dir: &game_dir,
        loader: target.as_ref().and_then(|t| t.loader.as_deref()),
        game: target.as_ref().map(|t| t.game_version.as_str()),
        lines: &lines,
        has_report,
        code,
        quick: played < QUICK,
        tweaked,
        locked: instance_lock::is_locked(&row_id),
        boxed: crate::launcher::sandbox::wanted(&row_id),
        memory: memory_of(&row_id, &game_dir),
        java_source,
        java_path: &java_path,
    });
    let Some(mut diag) = seen else {
        if code == 0 && (story::reached_menu(&lines) || played >= QUICK) {
            second_chance::restore(&row_id);
            if journal::change(|j| j.went_well(&row_id)) {
                launcher_log::append_line(&format!("Пиксель-доктор: «{row_id}» снова работает, починка помогла"));
            }
        }
        return false;
    };
    launcher_log::append_line(&format!("Пиксель-доктор: «{row_id}» — {:?} ({:?}) {}", diag.kind, diag.sure, diag.label()));
    if minecraft_log_hints::hint_generation_snapshot() == hint_generation {
        minecraft_log_hints::launch_pipeline_detach();
    }
    journal::change(|j| {
        if diag.kind.is_about_server() {
            j.went_well(&row_id);
        }
        j.crashed(&diag, chrono::Utc::now().timestamp_millis());
        j.drop_failed(&mut diag);
    });
    if let (Some(target), Ok(net)) = (&target, Stores::new()) {
        tauri::async_runtime::block_on(offers::check(&net, &game_dir, target, &mut diag));
    }
    if shared_dir || !second_chance::start(app, &diag, played) {
        publish(app, diag);
    }
    true
}

fn memory_of(row_id: &str, game_dir: &Path) -> steps::Memory {
    let common = home::load_home().ok().and_then(|h| h.memory_mb);
    let own = InstancePrefsStore::get(row_id).overrides.java.map(|j| j.memory_mb);
    let chosen = commands::capped_memory(own.unwrap_or(common)).filter(|mb| *mb >= 512);
    let now = chosen.or_else(|| {
        let (version, _) = instances::resolve_launch_target(row_id).ok()?;
        auto_memory::pick(&version, game_dir)
    });
    steps::Memory { now, ceiling: commands::capped_memory(Some(u32::MAX)).filter(|mb| *mb != u32::MAX) }
}
