use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use tauri::AppHandle;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::content;
use crate::launcher::launcher_log;

use super::api::{opt_url, text};
use super::files::file_sha1;
use super::ids::class_slug;

const MANUAL_WAIT: Duration = Duration::from_secs(15 * 60);

pub(super) struct ManualFile {
    pub(super) name: String,
    pub(super) page: String,
    pub(super) file_name: String,
    pub(super) sha1: String,
    pub(super) size: u64,
    pub(super) dest: PathBuf,
}

pub(super) fn manual_page(m: &Value, file_id: u64) -> String {
    let slug = m["slug"].as_str().unwrap_or_default();
    format!("https://www.curseforge.com/minecraft/{}/{slug}/download/{file_id}", class_slug(m["classId"].as_u64().unwrap_or(6)))
}

fn sha1_of(path: &Path) -> Option<String> {
    let bytes = std::fs::read(path).ok()?;
    Some(content::hex(&Sha1::digest(&bytes)))
}

fn find_download(dir: &Path, want: &ManualFile, since: std::time::SystemTime) -> Option<PathBuf> {
    let exact = dir.join(&want.file_name);
    if exact.is_file() && (want.sha1.is_empty() || sha1_of(&exact).as_deref() == Some(want.sha1.as_str())) {
        return Some(exact);
    }
    if want.sha1.is_empty() {
        return None;
    }
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        let Ok(meta) = std::fs::metadata(p) else { return false };
        meta.is_file()
            && meta.len() == want.size
            && meta.modified().map(|t| t >= since).unwrap_or(false)
            && sha1_of(p).as_deref() == Some(want.sha1.as_str())
    })
}

fn place(found: &Path, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    std::fs::copy(found, dest).map_err(|e| e.to_string())?;
    Ok(())
}

pub(super) async fn fetch_manual(app: &AppHandle, files: Vec<ManualFile>, channel: &str) -> Result<(), String> {
    if files.is_empty() {
        return Ok(());
    }
    let dir = dirs::download_dir().or_else(dirs::desktop_dir).or_else(dirs::home_dir).ok_or("Не нашёл папку «Загрузки»")?;
    let since = std::time::SystemTime::now() - Duration::from_secs(24 * 3600);
    let mut left: Vec<ManualFile> = Vec::new();
    for f in files {
        match find_download(&dir, &f, since) {
            Some(found) => place(&found, &f.dest)?,
            None => left.push(f),
        }
    }
    for f in &left {
        launcher_log::append_line(&format!("CurseForge: «{}» нельзя скачать из лаунчера — открыл страницу {}", f.name, f.page));
        let _ = crate::launcher::shell_open::open_url(&f.page);
    }
    let total = left.len() as u32;
    let started = Instant::now();
    while !left.is_empty() {
        let names = left.iter().map(|f| f.name.as_str()).collect::<Vec<_>>().join(", ");
        console_bus::emit_progress_with_variant(
            app,
            channel,
            total - left.len() as u32,
            total.max(1),
            console_bus::tr("progress.cfManualWait", json!({ "names": names, "n": left.len() })),
            ProgressVariant::Indeterminate,
        );
        if started.elapsed() > MANUAL_WAIT {
            return Err(format!("Не дождался файлов в «Загрузках»: {names}. Скачай их со страниц CurseForge и попробуй ещё раз"));
        }
        crate::launcher::jobs::or_cancel(tokio::time::sleep(Duration::from_secs(2))).await?;
        let mut still = Vec::new();
        for f in left {
            match find_download(&dir, &f, since) {
                Some(found) => place(&found, &f.dest)?,
                None => still.push(f),
            }
        }
        left = still;
    }
    Ok(())
}

pub(super) async fn get_file(app: &AppHandle, client: &reqwest::Client, m: &Value, file: &Value, dest: &Path, channel: &str) -> Result<(), String> {
    let sha1 = file_sha1(file);
    if let Some(url) = opt_url(&file["downloadUrl"]) {
        return content::download_verified(client, &[url], &sha1, dest).await;
    }
    let manual = ManualFile {
        name: text(&m["name"]),
        page: manual_page(m, file["id"].as_u64().unwrap_or(0)),
        file_name: text(&file["fileName"]),
        sha1,
        size: file["fileLength"].as_u64().unwrap_or(0),
        dest: dest.to_path_buf(),
    };
    fetch_manual(app, vec![manual], channel).await
}
