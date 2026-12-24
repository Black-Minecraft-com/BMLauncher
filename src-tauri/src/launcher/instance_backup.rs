use std::fs::{self, File};
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::Local;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tauri::AppHandle;
use zip::ZipArchive;

use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::jobs::{self, Kind, Spec};
use crate::launcher::pack_export::names;
use crate::launcher::pack_export::sink::{ExportSink, ZipSink};
use crate::launcher::paths::{self, DataLayout};
use crate::launcher::{folder_pick, home, install_control, instances, shell_open, storage};

const PHASE: &str = "backup";
const META: &str = "bm-backup.json";
const FORMAT: u32 = 1;
const SKIP_TOP: &[&str] = &["logs", "crash-reports"];
const SPARE: u64 = 64 * 1024 * 1024;
const CANCELLED: &str = "Отменено";

static RUNNING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

struct Job;

impl Job {
    fn start() -> Result<Self, String> {
        RUNNING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| "Бэкап уже идёт — подожди, пока закончится".to_string())?;
        CANCEL.store(false, Ordering::SeqCst);
        Ok(Self)
    }

    fn check() -> Result<(), String> {
        if CANCEL.load(Ordering::SeqCst) || jobs::cancelled() {
            Err(CANCELLED.into())
        } else {
            Ok(())
        }
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        CANCEL.store(false, Ordering::SeqCst);
        RUNNING.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BackupMeta {
    format: u32,
    row_id: String,
    label: String,
    source_version_id: String,
    icon_url: Option<String>,
    created_at: i64,
    files: u32,
    bytes: u64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupEntry {
    pub path: String,
    pub file_name: String,
    pub label: String,
    pub created_at: i64,
    pub size: u64,
    pub bytes: u64,
    pub files: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupsOverview {
    pub dir: String,
    pub free_bytes: Option<u64>,
    pub need_bytes: u64,
    pub backups: Vec<BackupEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupCreated {
    pub entry: BackupEntry,
    pub skipped: u32,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct BackupPrefs {
    dir: Option<String>,
}

fn prefs_path() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("backups.json"))
}

fn load_prefs() -> BackupPrefs {
    prefs_path()
        .ok()
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save_prefs(prefs: &BackupPrefs) -> Result<(), String> {
    let p = prefs_path()?;
    if let Some(parent) = p.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let body = serde_json::to_vec_pretty(prefs).map_err(|e| e.to_string())?;
    fs::write(p, body).map_err(|e| e.to_string())
}

fn data_root() -> Result<PathBuf, String> {
    let h = home::load_home()?;
    paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref())
}

fn backup_dir() -> Result<PathBuf, String> {
    match load_prefs().dir.filter(|d| !d.trim().is_empty()) {
        Some(d) => Ok(DataLayout::current().resolve_user_path(d.trim())),
        None => Ok(data_root()?.join("backups")),
    }
}

fn same_or_inside(inner: &Path, outer: &Path) -> bool {
    let canon = |p: &Path| fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    canon(inner).starts_with(canon(outer))
}

pub(crate) fn human_size(n: u64) -> String {
    const GB: f64 = 1024.0 * 1024.0 * 1024.0;
    const MB: f64 = 1024.0 * 1024.0;
    let n = n as f64;
    if n >= GB {
        format!("{:.1} ГБ", n / GB)
    } else {
        format!("{:.0} МБ", (n / MB).max(1.0))
    }
}

pub(crate) fn check_space(dir: &Path, need: u64) -> Result<(), String> {
    let need = need.saturating_add(SPARE);
    match storage::free_space(dir) {
        Some(free) if free < need => Err(format!(
            "На диске не хватает места: нужно около {}, а свободно {}. Освободи место или выбери другую папку",
            human_size(need),
            human_size(free)
        )),
        _ => Ok(()),
    }
}

struct Source {
    rel: String,
    abs: PathBuf,
    size: u64,
}

#[derive(Default)]
struct Collected {
    files: Vec<Source>,
    skipped: u32,
}

impl Collected {
    fn bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

fn collect(root: &Path) -> Result<Collected, String> {
    let mut out = Collected::default();
    walk(root, "", &mut out).map_err(|e| format!("Не получилось прочитать папку сборки: {e}"))?;
    Ok(out)
}

fn walk(dir: &Path, prefix: &str, out: &mut Collected) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let Ok(name) = entry.file_name().into_string() else {
            out.skipped += 1;
            continue;
        };
        if prefix.is_empty() && (name == META || SKIP_TOP.iter().any(|s| s.eq_ignore_ascii_case(&name))) {
            continue;
        }
        let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
        let Ok(kind) = entry.file_type() else {
            out.skipped += 1;
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        if kind.is_dir() {
            if walk(&entry.path(), &rel, out).is_err() {
                out.skipped += 1;
            }
        } else if kind.is_file() {
            let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
            out.files.push(Source { rel, abs: entry.path(), size });
        }
    }
    Ok(())
}

fn read_meta<R: Read + io::Seek>(zip: &mut ZipArchive<R>) -> Option<BackupMeta> {
    let mut raw = String::new();
    zip.by_name(META).ok()?.read_to_string(&mut raw).ok()?;
    serde_json::from_str(&raw).ok()
}

fn entry_for(path: &Path, meta: &BackupMeta) -> BackupEntry {
    BackupEntry {
        path: path.to_string_lossy().into_owned(),
        file_name: path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        label: meta.label.clone(),
        created_at: meta.created_at,
        size: fs::metadata(path).map(|m| m.len()).unwrap_or(0),
        bytes: meta.bytes,
        files: meta.files,
    }
}

fn read_entry(path: &Path) -> Option<(BackupMeta, BackupEntry)> {
    let mut zip = ZipArchive::new(BufReader::new(File::open(path).ok()?)).ok()?;
    let meta = read_meta(&mut zip)?;
    let entry = entry_for(path, &meta);
    Some((meta, entry))
}

fn backups_of(dir: &Path, row_id: &str) -> Vec<BackupEntry> {
    let Ok(rd) = fs::read_dir(dir) else { return Vec::new() };
    let mut list: Vec<BackupEntry> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip")))
        .filter_map(|p| read_entry(&p))
        .filter(|(meta, _)| meta.row_id == row_id)
        .map(|(_, entry)| entry)
        .collect();
    list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    list
}

fn checked_backup(path: &str) -> Result<PathBuf, String> {
    let p = PathBuf::from(path.trim());
    let dir = backup_dir()?;
    let parent_ok = p.parent().is_some_and(|parent| same_or_inside(parent, &dir) && same_or_inside(&dir, parent));
    let zip_ok = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip"));
    if !parent_ok || !zip_ok || !p.is_file() {
        return Err("Не нашёл этот бэкап — обнови список".into());
    }
    Ok(p)
}

fn step(app: &AppHandle, key: &'static str, done: u32, total: u32) {
    if done == total || done.is_multiple_of(32) {
        console_bus::emit_progress(app, PHASE, done, total, console_bus::tr(key, json!({ "done": done, "total": total })));
    }
}

fn row_info(row_id: &str) -> Result<(String, PathBuf, String, Option<String>), String> {
    let (version_id, game_dir) = instances::resolve_launch_target(row_id)?;
    let row = instances::library_snapshot()?.rows.into_iter().find(|r| r.row_id == row_id);
    let label = row
        .as_ref()
        .map(|r| r.label.trim().to_string())
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| version_id.clone());
    let icon_url = row.and_then(|r| r.icon_url);
    Ok((version_id, game_dir, label, icon_url))
}

pub async fn overview(row_id: String) -> Result<BackupsOverview, String> {
    tokio::task::spawn_blocking(move || {
        let row_id = row_id.trim();
        let (_, game_dir, _, _) = row_info(row_id)?;
        let dir = backup_dir()?;
        let need_bytes = collect(&game_dir).map(|c| c.bytes()).unwrap_or(0);
        let free_bytes = storage::free_space(&dir);
        Ok(BackupsOverview {
            dir: paths::path_for_display(&dir),
            free_bytes,
            need_bytes,
            backups: backups_of(&dir, row_id),
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

pub async fn create(app: AppHandle, row_id: String) -> Result<BackupCreated, String> {
    let row_id = row_id.trim().to_string();
    let spec = Spec::new(Kind::Backup, "").on_row(&row_id);
    jobs::run(&app, spec, async {
        install_control::row_idle(&row_id, "Бэкап")?;
        let _one = Job::start()?;
        let (task_app, row_id) = (app.clone(), row_id.clone());
        let done = jobs::blocking(move || write_backup(&task_app, &row_id)).await?;
        let text = console_bus::tr("progress.backupDone", json!({ "file": done.entry.file_name }));
        console_bus::emit_progress_with_variant(&app, PHASE, 1, 1, text, ProgressVariant::Success);
        Ok(done)
    })
    .await
}

fn write_backup(app: &AppHandle, row_id: &str) -> Result<BackupCreated, String> {
    let (version_id, game_dir, label, icon_url) = row_info(row_id)?;
    let dir = backup_dir()?;
    if same_or_inside(&dir, &game_dir) {
        return Err("Папка для бэкапов лежит внутри самой сборки — выбери другую".into());
    }
    fs::create_dir_all(&dir).map_err(|e| format!("Не получилось создать папку для бэкапов: {e}"))?;
    console_bus::emit_progress_with_variant(
        app,
        PHASE,
        0,
        1,
        console_bus::tr("progress.backupCollecting", json!({ "name": label })),
        ProgressVariant::Indeterminate,
    );
    let collected = collect(&game_dir)?;
    let bytes = collected.bytes();
    check_space(&dir, bytes)?;
    Job::check()?;
    let now = Local::now();
    let meta = BackupMeta {
        format: FORMAT,
        row_id: row_id.to_string(),
        label: label.clone(),
        source_version_id: version_id,
        icon_url,
        created_at: now.timestamp(),
        files: collected.files.len() as u32,
        bytes,
    };
    let stem = names::file_stem(&format!("{label} {}", now.format("%Y-%m-%d %H-%M")), "backup");
    let dest = names::unique_path(&dir, &stem, Some("zip"));
    let mut sink: Box<dyn ExportSink> = Box::new(ZipSink::create(dest)?);
    let body = serde_json::to_vec_pretty(&meta).map_err(|e| e.to_string())?;
    sink.add_bytes(META, &body)?;
    let total = collected.files.len() as u32;
    let mut skipped = collected.skipped;
    for (i, f) in collected.files.iter().enumerate() {
        Job::check()?;
        if !sink.add_file(&f.rel, &f.abs)? {
            skipped += 1;
        }
        step(app, "progress.backupWriting", i as u32 + 1, total);
    }
    let path = sink.finish()?;
    Ok(BackupCreated { entry: entry_for(&path, &meta), skipped })
}

pub async fn restore(app: AppHandle, path: String, label: String) -> Result<String, String> {
    let spec = Spec::new(Kind::Backup, label.clone());
    jobs::run(&app, spec, async {
        let _one = Job::start()?;
        let (task_app, name) = (app.clone(), label.clone());
        let row_id = jobs::blocking(move || restore_backup(&task_app, &path, &name)).await?;
        if let Some(job) = jobs::current() {
            job.belongs_to(&row_id, &label);
        }
        console_bus::emit_progress_with_variant(&app, PHASE, 1, 1, console_bus::tr("progress.restoreDone", json!({})), ProgressVariant::Success);
        Ok(row_id)
    })
    .await
}

fn restore_backup(app: &AppHandle, path: &str, label: &str) -> Result<String, String> {
    let path = checked_backup(path)?;
    let broken = || "Бэкап повреждён — открыть его не получилось".to_string();
    let file = File::open(&path).map_err(|e| e.to_string())?;
    let mut zip = ZipArchive::new(BufReader::new(file)).map_err(|_| broken())?;
    let meta = read_meta(&mut zip).ok_or_else(broken)?;
    if meta.format > FORMAT {
        return Err("Этот бэкап сделан более новой версией лаунчера — обнови лаунчер".into());
    }
    let unpacked: u64 = (0..zip.len()).filter_map(|i| zip.by_index_raw(i).ok().map(|e| e.size())).sum();
    check_space(&data_root()?, unpacked)?;
    let label: String = {
        let l = label.trim();
        let l = if l.is_empty() { meta.label.as_str() } else { l };
        l.chars().take(120).collect()
    };
    let (id, dir) = instances::create_empty_copy(&meta.source_version_id, &label, meta.icon_url.clone())?;
    if let Err(e) = unpack(app, &mut zip, &dir) {
        let _ = instances::delete_row(id);
        return Err(e);
    }
    Ok(id)
}

fn unpack<R: Read + io::Seek>(app: &AppHandle, zip: &mut ZipArchive<R>, dir: &Path) -> Result<(), String> {
    let total = zip.len() as u32;
    for i in 0..zip.len() {
        Job::check()?;
        let mut entry = zip.by_index(i).map_err(|e| format!("Бэкап повреждён: {e}"))?;
        let name = entry.name().map(|n| n.into_owned()).unwrap_or_default();
        if name == META {
            continue;
        }
        let Some(rel) = entry.enclosed_name() else { continue };
        let out = dir.join(rel);
        if entry.is_dir() {
            fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut target = File::create(&out).map_err(|e| format!("Не получилось записать {name}: {e}"))?;
        io::copy(&mut entry, &mut target).map_err(|e| format!("Не получилось распаковать {name}: {e}"))?;
        step(app, "progress.restoreWriting", i as u32 + 1, total);
    }
    Ok(())
}

pub fn cancel() {
    if RUNNING.load(Ordering::SeqCst) {
        CANCEL.store(true, Ordering::SeqCst);
    }
}

pub fn delete(path: String) -> Result<(), String> {
    if RUNNING.load(Ordering::SeqCst) {
        return Err("Сейчас идёт бэкап — подожди, пока закончится".into());
    }
    let p = checked_backup(&path)?;
    fs::remove_file(p).map_err(|e| format!("Не получилось удалить бэкап: {e}"))
}

pub fn reveal() -> Result<(), String> {
    let dir = backup_dir()?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    shell_open::reveal_path(&dir)
}

pub async fn choose_dir(app: AppHandle, title: String) -> Result<Option<String>, String> {
    if RUNNING.load(Ordering::SeqCst) {
        return Err("Сейчас идёт бэкап — подожди, пока закончится".into());
    }
    let Some(dir) = folder_pick::pick_folder(&app, &title).await? else { return Ok(None) };
    if !paths::dir_is_writable(&dir) {
        return Err("В эту папку нельзя записывать — выбери другую".into());
    }
    save_prefs(&BackupPrefs { dir: Some(DataLayout::current().store_user_path(&dir)) })?;
    Ok(Some(paths::path_for_display(&dir)))
}

#[tauri::command]
pub async fn instance_backups(row_id: String) -> Result<BackupsOverview, String> {
    overview(row_id).await
}

#[tauri::command]
pub async fn instance_backup_create(app: AppHandle, row_id: String) -> Result<BackupCreated, String> {
    create(app, row_id).await
}

#[tauri::command]
pub async fn instance_backup_restore(app: AppHandle, path: String, label: String) -> Result<String, String> {
    restore(app, path, label).await
}

#[tauri::command]
pub fn instance_backup_cancel() {
    cancel();
}

#[tauri::command]
pub fn instance_backup_delete(path: String) -> Result<(), String> {
    delete(path)
}

#[tauri::command]
pub fn instance_backup_dir() -> Result<String, String> {
    Ok(paths::path_for_display(&backup_dir()?))
}

#[tauri::command]
pub fn instance_backup_reveal() -> Result<(), String> {
    reveal()
}

#[tauri::command]
pub async fn instance_backup_choose_dir(app: AppHandle, title: String) -> Result<Option<String>, String> {
    choose_dir(app, title).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("bm-backup-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn collects_everything_but_logs() {
        let root = tmp("collect");
        fs::create_dir_all(root.join("mods")).unwrap();
        fs::create_dir_all(root.join("saves/World/region")).unwrap();
        fs::create_dir_all(root.join("logs")).unwrap();
        fs::create_dir_all(root.join("crash-reports")).unwrap();
        fs::write(root.join("mods/a.jar"), b"jar").unwrap();
        fs::write(root.join("saves/World/region/r.0.0.mca"), b"region").unwrap();
        fs::write(root.join("options.txt"), b"fov:70").unwrap();
        fs::write(root.join("logs/latest.log"), b"log").unwrap();
        fs::write(root.join("crash-reports/c.txt"), b"crash").unwrap();
        let c = collect(&root).unwrap();
        let mut rels: Vec<&str> = c.files.iter().map(|f| f.rel.as_str()).collect();
        rels.sort();
        assert_eq!(rels, ["mods/a.jar", "options.txt", "saves/World/region/r.0.0.mca"]);
        assert_eq!(c.bytes(), 3 + 6 + 6);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn round_trips_through_zip() {
        let root = tmp("round");
        let src = root.join("src");
        fs::create_dir_all(src.join("config/sub")).unwrap();
        fs::write(src.join("config/sub/x.toml"), b"a = 1").unwrap();
        fs::write(src.join("options.txt"), "язык: ru").unwrap();
        let c = collect(&src).unwrap();
        let dest = root.join("b.zip");
        let mut sink: Box<dyn ExportSink> = Box::new(ZipSink::create(dest.clone()).unwrap());
        let meta = BackupMeta {
            format: FORMAT,
            row_id: "r".into(),
            label: "L".into(),
            source_version_id: "26.3".into(),
            icon_url: None,
            created_at: 1,
            files: c.files.len() as u32,
            bytes: c.bytes(),
        };
        sink.add_bytes(META, &serde_json::to_vec(&meta).unwrap()).unwrap();
        for f in &c.files {
            assert!(sink.add_file(&f.rel, &f.abs).unwrap());
        }
        sink.finish().unwrap();
        let mut zip = ZipArchive::new(BufReader::new(File::open(&dest).unwrap())).unwrap();
        assert_eq!(read_meta(&mut zip).unwrap().source_version_id, "26.3");
        let out = root.join("out");
        fs::create_dir_all(&out).unwrap();
        for i in 0..zip.len() {
            let mut e = zip.by_index(i).unwrap();
            if e.name().map(|n| n == META).unwrap_or(false) {
                continue;
            }
            let p = out.join(e.enclosed_name().unwrap());
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            io::copy(&mut e, &mut File::create(p).unwrap()).unwrap();
        }
        assert_eq!(fs::read_to_string(out.join("config/sub/x.toml")).unwrap(), "a = 1");
        assert_eq!(fs::read_to_string(out.join("options.txt")).unwrap(), "язык: ru");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn sizes_read_like_a_person() {
        assert_eq!(human_size(5 * 1024 * 1024), "5 МБ");
        assert_eq!(human_size(3 * 1024 * 1024 * 1024 / 2), "1.5 ГБ");
    }
}
