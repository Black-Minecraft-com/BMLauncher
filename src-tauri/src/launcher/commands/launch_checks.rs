use std::sync::atomic::{AtomicBool, Ordering};

use serde::Serialize;

use crate::launcher::content::GoneOffer;
use crate::launcher::costume::CostumeOffer;
use crate::launcher::home::HomePersist;
use crate::launcher::install_control;
use crate::launcher::instance_prefs::InstancePrefsStore;
use crate::launcher::launcher_log;
use crate::launcher::pulse;
use crate::launcher::version_track::TrackOffer;

use super::system::capped_memory;

#[derive(Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum LaunchVanillaOutcome {
    Started,
    NeedsOfficialUpdate {
        base_version_id: String,
        remote_sha1: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        local_sha1: Option<String>,
    },
    NeedsTrackUpdate(TrackOffer),
    #[serde(rename_all = "camelCase")]
    LowMemory {
        free_mb: u64,
        need_mb: u64,
        running: usize,
    },
    #[serde(rename_all = "camelCase")]
    BadArgs {
        detail: String,
    },
    #[serde(rename_all = "camelCase")]
    BadJava {
        row_id: String,
        problem: String,
        path: String,
    },
    Costume(CostumeOffer),
    GoneMods(GoneOffer),
}

pub(super) fn started_or_bad_args(run: Result<(), String>) -> Result<LaunchVanillaOutcome, String> {
    match run {
        Ok(()) => Ok(LaunchVanillaOutcome::Started),
        Err(e) => match e.strip_prefix(crate::launcher::launch_tweaks::BAD_ARGS_MARK) {
            Some(detail) => Ok(LaunchVanillaOutcome::BadArgs { detail: detail.to_string() }),
            None => Err(e),
        },
    }
}

pub(super) fn chosen_java_problem(row_id: &str) -> Option<LaunchVanillaOutcome> {
    let chosen = InstancePrefsStore::get(row_id).java_path?;
    let exe = std::path::PathBuf::from(chosen.trim());
    match crate::launcher::java_resolve::check_java(&exe) {
        Ok(m) => {
            launcher_log::append_line(&format!("Java: выбранная для «{row_id}» Java {m} отвечает, всё в порядке"));
            None
        }
        Err(p) => {
            launcher_log::append_line(&format!(
                "Java: выбранная для «{row_id}» Java ({}) не годится — {}, спрашиваю игрока",
                exe.display(),
                p.code()
            ));
            Some(LaunchVanillaOutcome::BadJava {
                row_id: row_id.to_string(),
                problem: p.code().into(),
                path: exe.display().to_string(),
            })
        }
    }
}

static MEMORY_CONFIRMED: AtomicBool = AtomicBool::new(false);

#[tauri::command]
pub fn launcher_memory_confirm() {
    MEMORY_CONFIRMED.store(true, Ordering::SeqCst);
    launcher_log::append_line("Память: игрок выбрал «Всё равно запустить»");
}

pub(super) fn memory_shortage(home: &HomePersist) -> Option<LaunchVanillaOutcome> {
    let confirmed = MEMORY_CONFIRMED.swap(false, Ordering::SeqCst);
    let mut sys = sysinfo::System::new().ok()?;
    sys.refresh_memory();
    let free_mb = sys.available_memory() / (1024 * 1024);
    let need_mb = capped_memory(home.memory_mb).filter(|mb| *mb >= 512).map(u64::from).unwrap_or(2048) + 512;
    let running = install_control::games_running();
    let enough = free_mb >= need_mb;
    let verdict = match (enough, confirmed) {
        (true, _) => "хватает",
        (false, true) => "мало, но игрок сказал запускать",
        (false, false) => "мало — спрашиваю игрока",
    };
    launcher_log::append_line(&format!(
        "Память: свободно {free_mb} МБ, игре нужно около {need_mb} МБ, уже запущено игр: {running} — {verdict}"
    ));
    (!enough && !confirmed).then_some(LaunchVanillaOutcome::LowMemory { free_mb, need_mb, running })
}

pub(super) fn log_launch_result(what: &str, out: &Result<LaunchVanillaOutcome, String>) {
    let line = match out {
        Ok(LaunchVanillaOutcome::Started) => format!("{what}: игра запущена"),
        Ok(LaunchVanillaOutcome::NeedsOfficialUpdate { .. }) => {
            format!("{what}: остановлен, ждём ответа про обновление от Mojang")
        }
        Ok(LaunchVanillaOutcome::NeedsTrackUpdate(o)) => {
            format!("{what}: остановлен, предлагаем перейти с {} на {}", o.current, o.latest)
        }
        Ok(LaunchVanillaOutcome::LowMemory { free_mb, need_mb, .. }) => {
            format!("{what}: остановлен, мало памяти ({free_mb} из {need_mb} МБ)")
        }
        Ok(LaunchVanillaOutcome::BadArgs { detail }) => {
            format!("{what}: остановлен, Java не приняла параметры запуска ({detail})")
        }
        Ok(LaunchVanillaOutcome::BadJava { problem, path, .. }) => {
            format!("{what}: остановлен, выбранная Java не годится ({problem}, {path})")
        }
        Ok(LaunchVanillaOutcome::Costume(o)) => {
            format!("{what}: остановлен, спрашиваем про костюм на {} ({:?})", o.version, o.reason)
        }
        Ok(LaunchVanillaOutcome::GoneMods(o)) => format!("{what}: остановлен, спрашиваем про пропавшие моды ({})", o.names.join(", ")),
        Err(e) => format!("{what}: не запустилось — {e}"),
    };
    if let Err(e) = out {
        pulse::failed(e);
    }
    launcher_log::append_line(&line);
}
