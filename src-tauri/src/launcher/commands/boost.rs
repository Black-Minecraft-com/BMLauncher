use tauri::AppHandle;

use crate::launcher::boost::{self, BoostView};
use crate::launcher::install_control;
use crate::launcher::jobs::{self, Kind, Spec, Task};

#[tauri::command]
pub async fn boost_plan(row_id: String) -> Result<BoostView, String> {
    boost::view(row_id.trim()).await
}

#[tauri::command]
pub async fn boost_install(app: AppHandle, row_id: String, slots: Vec<String>, title: String) -> Result<Vec<String>, String> {
    let rid = row_id.trim();
    let again = Task::Boost { row_id: rid.into(), slots: slots.clone(), title: title.clone() };
    let spec = Spec::new(Kind::Mod, title).on_row(rid).retry(again);
    jobs::run(&app, spec, async {
        install_control::row_idle(rid, "Установка мода")?;
        boost::install(&app, rid, &slots).await
    })
    .await
}

#[tauri::command]
pub async fn boost_remove(row_id: String) -> Result<usize, String> {
    let rid = row_id.trim().to_string();
    install_control::row_idle(&rid, "Удаление модов")?;
    jobs::row_free(&rid)?;
    crate::launcher::instance_lock::guard(&rid)?;
    tokio::task::spawn_blocking(move || boost::remove(&rid)).await.map_err(|e| e.to_string())?
}
