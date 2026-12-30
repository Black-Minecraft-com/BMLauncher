use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::install_control;
use crate::launcher::instance_lock;
use crate::launcher::jobs;
use crate::launcher::launcher_log;

use super::agreement::{Agreements, Gap, Step};
use super::cache::scan;
use super::failure::{Refusal, explain, label};
use super::model::DepNeed;
use super::needs::check;
use super::repair::{Announce, Consent, Repair};
use super::source::ModSource;
use super::stores::Stores;

pub(super) fn announce(app: &AppHandle, phase: &str, name: &str) {
    console_bus::emit_progress_with_variant(
        app,
        phase,
        0,
        1,
        console_bus::tr("progress.missingMods", serde_json::json!({ "name": name })),
        ProgressVariant::Indeterminate,
    );
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Pass {
    Ready,
    AsIs { look_again: bool },
}

pub(super) struct Gate<'a, S> {
    pub(super) repair: Repair<'a, S>,
    pub(super) agreements: &'a Agreements,
    pub(super) row_id: &'a str,
    pub(super) version_id: &'a str,
    pub(super) now: u64,
}

fn missing_now(game_dir: &Path, loader: Option<&str>) -> Vec<DepNeed> {
    check(&scan(game_dir), loader).into_iter().filter(|n| !n.outdated()).collect()
}

impl<S: ModSource> Gate<'_, S> {
    fn gap(&self, missing: &[DepNeed]) -> Gap {
        Gap::of(self.repair.game_dir, self.version_id, missing)
    }

    fn missing(&self) -> Vec<DepNeed> {
        missing_now(self.repair.game_dir, self.repair.target.loader.as_deref())
    }

    pub(super) async fn pass(&self, announce: Announce<'_>) -> Result<Pass, String> {
        let missing = self.missing();
        if missing.is_empty() {
            self.agreements.forget(self.row_id);
            return Ok(Pass::Ready);
        }
        let before = self.gap(&missing);
        if let Step::Launch { look_again } = self.agreements.next_step(self.row_id, &before, self.now) {
            return Ok(Pass::AsIs { look_again });
        }
        let report = self.repair.settle(None, false, announce).await;
        let left = self.missing();
        if left.is_empty() {
            self.agreements.forget(self.row_id);
            return Ok(Pass::Ready);
        }
        let reasons: Vec<String> = report.failed.iter().map(|(n, r)| explain(n, self.repair.target, r)).collect();
        for ((_, refusal), reason) in report.failed.iter().zip(&reasons) {
            launcher_log::append_line(&format!("Зависимости: {reason} ({refusal:?})"));
        }
        let offline = report.failed.iter().any(|(_, r)| matches!(r, Refusal::Offline(_)));
        if self.agreements.refused(self.row_id, &before, self.gap(&left), offline, self.now) {
            return Ok(Pass::AsIs { look_again: false });
        }
        Err(format!("{}. Нажми «Играть» ещё раз, и я запущу как есть.", reasons.join("; ")))
    }

    pub(super) async fn look_again(&self) {
        let missing = self.missing();
        let gap = self.gap(&missing);
        let (mut found, mut offline) = (false, false);
        for n in &missing {
            match self.repair.look(n, &|_: &str| {}).await {
                Ok(_) => found = true,
                Err(Refusal::Offline(_)) => offline = true,
                Err(_) => {}
            }
        }
        launcher_log::append_line(&format!(
            "Зависимости: поискал моды для «{}» в фоне — {}",
            self.row_id,
            if found { "нашёл, поставлю при следующем запуске" } else if offline { "нет сети" } else { "пока нет" }
        ));
        self.agreements.looked(self.row_id, &gap, found, offline);
    }
}

pub async fn before_launch(app: &AppHandle, row_id: &str, version_id: &str, game_dir: &Path) -> Result<(), String> {
    let target = content::target_for_version(version_id);
    if target.loader.is_none() {
        return Ok(());
    }
    if !install_control::row_idle_quiet(row_id) {
        return Ok(());
    }
    let (dir, loader) = (game_dir.to_path_buf(), target.loader.clone());
    let started = std::time::Instant::now();
    let missing: Vec<DepNeed> = tokio::task::spawn_blocking(move || missing_now(&dir, loader.as_deref()))
        .await
        .map_err(|e| e.to_string())?;
    launcher_log::append_line(&format!(
        "Зависимости: проверил моды «{row_id}» перед запуском за {} мс, не хватает: {}",
        started.elapsed().as_millis(),
        missing.len()
    ));
    if missing.is_empty() {
        Agreements::open()?.forget(row_id);
        return Ok(());
    }
    if instance_lock::is_locked(row_id) {
        launcher_log::append_line(&format!(
            "Зависимости: «{row_id}» под замком, ничего не ставлю. Не хватает: {}",
            missing.iter().map(label).collect::<Vec<_>>().join(", ")
        ));
        return Ok(());
    }
    install_missing(app, row_id, version_id, game_dir, &target).await
}

async fn install_missing(app: &AppHandle, row_id: &str, version_id: &str, game_dir: &Path, target: &InstanceTarget) -> Result<(), String> {
    let net = Stores::new()?;
    let agreements = Agreements::open()?;
    let gate = gate(&net, &agreements, row_id, version_id, game_dir, target);
    let tell = |name: &str| announce(app, "launch", name);
    let Pass::AsIs { look_again } = jobs::or_cancel(gate.pass(&tell)).await?? else {
        return Ok(());
    };
    launcher_log::append_line(&format!("Зависимости: «{row_id}» запускаю как есть, игрок уже согласился"));
    if look_again {
        let (row_id, version_id, game_dir, target) = (row_id.to_string(), version_id.to_string(), game_dir.to_path_buf(), target.clone());
        tauri::async_runtime::spawn(async move {
            gate_look(&row_id, &version_id, &game_dir, &target).await;
        });
    }
    Ok(())
}

fn gate<'a>(
    net: &'a Stores,
    agreements: &'a Agreements,
    row_id: &'a str,
    version_id: &'a str,
    game_dir: &'a Path,
    target: &'a InstanceTarget,
) -> Gate<'a, Stores> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let repair = Repair { net, game_dir, target, consent: Consent::AddOnly, locked: instance_lock::is_locked(row_id) };
    Gate { repair, agreements, row_id, version_id, now }
}

async fn gate_look(row_id: &str, version_id: &str, game_dir: &Path, target: &InstanceTarget) {
    if let (Ok(net), Ok(agreements)) = (Stores::new(), Agreements::open()) {
        gate(&net, &agreements, row_id, version_id, game_dir, target).look_again().await;
    }
}
