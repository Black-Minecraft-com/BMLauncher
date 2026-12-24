use crate::launcher::install_control;
use crate::launcher::launcher_log;
use crate::launcher::server_catalog;

#[tauri::command]
pub fn games_running_now() -> usize {
    install_control::games_running()
}

#[tauri::command]
pub async fn games_close_all() -> Result<usize, String> {
    let pids = install_control::running_pids();
    for pid in &pids {
        crate::launcher::kid_guard::force_kill(*pid);
    }
    launcher_log::append_line(&format!("Ссылка: закрываю игр — {}, чтобы зайти на сервер", pids.len()));
    for _ in 0..50 {
        if install_control::games_running() == 0 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
    }
    Ok(pids.len())
}

#[tauri::command]
pub async fn servers_details(project_id: String) -> Result<server_catalog::ServerDetails, String> {
    server_catalog::details(&project_id).await
}

#[tauri::command]
pub async fn servers_search(request: server_catalog::ServerQuery) -> Result<server_catalog::ServerPage, String> {
    server_catalog::search(&request).await
}
