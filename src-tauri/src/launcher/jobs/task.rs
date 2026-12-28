use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::launcher::{commands, java_runtime, updates_commands};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub(crate) enum Task {
    Version { version_id: String },
    MojangUpdate { version_id: String },
    Content { row_id: String, project_id: String, project_type: String, version_id: Option<String>, title: Option<String> },
    Boost { row_id: String, slots: Vec<String>, title: String },
    Datapack { row_id: String, project_id: String, world: Option<String>, title: Option<String> },
    Modpack { project_id: String, title: String, version_id: Option<String>, name: Option<String> },
    ModpackFile { path: String, name: Option<String> },
    Updates { row_id: String, paths: Vec<String> },
    Java { meta_key: String },
    JavaVendor { vendor: String, major: u32 },
}

impl Task {
    pub(super) async fn start(self, app: AppHandle) -> Result<(), String> {
        match self {
            Task::Version { version_id } => commands::minecraft_install_vanilla(app, version_id).await,
            Task::MojangUpdate { version_id } => commands::minecraft_apply_official_version_update(app, version_id).await,
            Task::Content { row_id, project_id, project_type, version_id, title } => {
                commands::content_install(app, row_id, project_id, project_type, version_id, title).await.map(drop)
            }
            Task::Boost { row_id, slots, title } => commands::boost_install(app, row_id, slots, title).await.map(drop),
            Task::Datapack { row_id, project_id, world, title } => {
                commands::datapack_install(app, row_id, project_id, world, title).await.map(drop)
            }
            Task::Modpack { project_id, title, version_id, name } => {
                commands::modpack_install(app, project_id, title, version_id, name).await.map(drop)
            }
            Task::ModpackFile { path, name } => commands::modpack_install_file(app, path, name).await.map(drop),
            Task::Updates { row_id, paths } => updates_commands::content_updates_apply(app, row_id, paths).await.map(drop),
            Task::Java { meta_key } => java_runtime::install_runtime(&app, meta_key).await,
            Task::JavaVendor { vendor, major } => java_runtime::install_vendor_runtime(&app, vendor, major).await,
        }
    }
}
