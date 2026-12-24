use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter};

use crate::launcher::commands;
use crate::launcher::install_control;
use crate::launcher::jobs::{self, Spec};
use crate::launcher::launcher_log;

use super::diagnosis::Diagnosis;
use super::steps::Step;
use super::{actions, publish};

const LONGEST_START: Duration = Duration::from_secs(600);

#[derive(Clone)]
pub(crate) struct Relaunch {
    pub(crate) nick: String,
    pub(crate) server: Option<String>,
    pub(crate) server_name: Option<String>,
    pub(crate) world: Option<String>,
}

#[derive(Default)]
pub(super) struct Chances {
    launches: Option<HashMap<String, Relaunch>>,
    spent: Option<HashSet<String>>,
}

static CHANCES: Mutex<Chances> = Mutex::new(Chances { launches: None, spent: None });

impl Chances {
    pub(super) fn remember(&mut self, row_id: &str, how: Option<Relaunch>) {
        self.restore(row_id);
        let launches = self.launches.get_or_insert_default();
        match how {
            Some(h) => launches.insert(row_id.to_string(), h),
            None => launches.remove(row_id),
        };
    }

    pub(super) fn restore(&mut self, row_id: &str) {
        self.spent.get_or_insert_default().remove(row_id);
    }

    pub(super) fn take(&mut self, diag: &Diagnosis, played: Duration) -> Option<(Relaunch, Step)> {
        let step = diag.steps.first().filter(|s| s.safe)?.clone();
        if diag.locked || played > LONGEST_START {
            return None;
        }
        let how = self.launches.as_ref()?.get(&diag.row_id)?.clone();
        self.spent.get_or_insert_default().insert(diag.row_id.clone()).then_some((how, step))
    }
}

fn chances() -> std::sync::MutexGuard<'static, Chances> {
    CHANCES.lock().unwrap_or_else(|p| p.into_inner())
}

pub(crate) fn remember(row_id: &str, how: Option<Relaunch>) {
    chances().remember(row_id, how);
}

pub(super) fn restore(row_id: &str) {
    chances().restore(row_id);
}

pub(super) fn start(app: &AppHandle, diag: &Diagnosis, played: Duration) -> bool {
    let Some((how, step)) = chances().take(diag, played) else {
        return false;
    };
    launcher_log::append_line(&format!("Пиксель-доктор: «{}» чиню сам ({:?}) и один раз запускаю снова", diag.row_id, step.action));
    let (app, diag) = (app.clone(), diag.clone());
    let _ = app.emit("doctor-mending", serde_json::json!({ "diagnosis": &diag, "step": &step }));
    tauri::async_runtime::spawn(async move {
        let done = mend_and_run(&app, &diag, &step, how).await;
        if done.is_ok() {
            let _ = app.emit("doctor-mended", &diag.row_id);
        }
        if let Err(e) = done {
            launcher_log::append_line(&format!("Пиксель-доктор: «{}» сам не починил — {e}. Показываю карточку", diag.row_id));
            publish(&app, diag);
        }
    });
    true
}

async fn mend_and_run(app: &AppHandle, diag: &Diagnosis, step: &Step, how: Relaunch) -> Result<(), String> {
    let row_id = diag.row_id.as_str();
    jobs::run(app, Spec::launch(row_id), async {
        install_control::row_idle(row_id, "Починка сборки")?;
        actions::run(app, diag, step, true).await?;
        install_control::row_idle(row_id, "Повторный запуск")?;
        commands::relaunch(app.clone(), row_id.to_string(), how).await
    })
    .await
}

#[cfg(test)]
pub(super) fn nick_launch() -> Relaunch {
    Relaunch { nick: "Nick".into(), server: None, server_name: None, world: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::crash_doctor::diagnosis::{CrashKind, Finding};
    use crate::launcher::crash_doctor::exam::blank;
    use crate::launcher::crash_doctor::steps::Action;

    fn diag(safe: bool) -> Diagnosis {
        let mut d = blank("row", Finding::of(CrashKind::MissingDependency));
        d.steps = vec![Step { action: Action::InstallMissing, file: None, name: None, also: Vec::new(), also_files: Vec::new(), version: None, mb: None, safe }];
        d
    }

    fn ready() -> Chances {
        let mut c = Chances::default();
        c.remember("row", Some(nick_launch()));
        c
    }

    const SOON: Duration = Duration::from_secs(20);

    #[test]
    fn game_is_restarted_exactly_once() {
        let mut c = ready();
        assert!(c.take(&diag(true), SOON).is_some());
        assert!(c.take(&diag(true), SOON).is_none());
        c.restore("row");
        assert!(c.take(&diag(true), SOON).is_some());
        c.remember("row", Some(nick_launch()));
        assert!(c.take(&diag(true), SOON).is_some());
    }

    #[test]
    fn lock_risky_step_and_long_game_do_not_restart() {
        let mut c = ready();
        let locked = Diagnosis { locked: true, ..diag(true) };
        assert!(c.take(&locked, SOON).is_none());
        assert!(c.take(&diag(false), SOON).is_none());
        assert!(c.take(&diag(true), LONGEST_START * 2).is_none());
        assert!(c.take(&diag(true), SOON).is_some());
    }

    #[test]
    fn kid_launch_does_not_restart() {
        let mut c = ready();
        c.remember("row", None);
        assert!(c.take(&diag(true), SOON).is_none());
    }
}
