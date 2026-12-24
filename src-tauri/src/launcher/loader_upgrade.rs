use std::fs;
use std::path::PathBuf;

use serde::Serialize;
use tauri::AppHandle;

use crate::launcher::content_updates::{InstanceContext, RowLock};
use crate::launcher::loader_catalog::LoaderPin;
use crate::launcher::loader_version::LoaderKind;
use crate::launcher::{home, jobs, vanilla_install};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoaderUpgrade {
    pub loader: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

struct ProfileBackup {
    path: PathBuf,
    body: Option<Vec<u8>>,
}

impl ProfileBackup {
    fn take(path: PathBuf, remove: bool) -> Result<Self, String> {
        let body = fs::read(&path).ok();
        if remove && body.is_some() {
            fs::remove_file(&path).map_err(|e| e.to_string())?;
        }
        Ok(Self { path, body })
    }

    fn restore(&self) {
        if let Some(body) = &self.body {
            let _ = fs::write(&self.path, body);
        }
    }
}

fn needs_fresh_profile(kind: LoaderKind) -> bool {
    !matches!(kind, LoaderKind::NeoForge)
}

pub async fn upgrade(app: &AppHandle, row_id: &str) -> Result<LoaderUpgrade, String> {
    run(app, row_id, None).await
}

pub async fn pin(app: &AppHandle, row_id: &str, version: Option<String>) -> Result<LoaderUpgrade, String> {
    run(app, row_id, Some(version)).await
}

async fn run(app: &AppHandle, row_id: &str, pin: Option<Option<String>>) -> Result<LoaderUpgrade, String> {
    let _lock = RowLock::acquire(row_id)?;
    let ctx = InstanceContext::load(row_id)?;
    let _version = jobs::hold(jobs::version_key(&ctx.version_id)).await?;
    let kind = ctx.loader.ok_or("В этой сборке нет загрузчика модов")?;
    let before = ctx.installed_loader_version();
    if let Some(Some(wanted)) = &pin {
        if before.as_deref() == Some(wanted.as_str()) {
            LoaderPin::set(&ctx.version_id, Some(wanted))?;
            return Ok(LoaderUpgrade { loader: kind.id().to_string(), before: before.clone(), after: before });
        }
    }
    let home = home::load_home()?;
    let previous_pin = LoaderPin::get(&ctx.version_id);
    if let Some(wanted) = &pin {
        LoaderPin::set(&ctx.version_id, wanted.as_deref())?;
    }
    let backup = ProfileBackup::take(ctx.profile_path()?, needs_fresh_profile(kind) || pin.is_some())?;
    let result = vanilla_install::ensure_vanilla_client(app, &ctx.version_id, &home).await;
    if let Err(e) = result {
        backup.restore();
        if pin.is_some() {
            let _ = LoaderPin::set(&ctx.version_id, previous_pin.as_deref());
        }
        return Err(e);
    }
    Ok(LoaderUpgrade {
        loader: kind.id().to_string(),
        before,
        after: ctx.installed_loader_version(),
    })
}
