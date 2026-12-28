use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::launcher::account_store::{self, VaultStatus};
use crate::launcher::home;
use crate::launcher::install_control;
use crate::launcher::long_paths;
use crate::launcher::paths::{self, DataLayout};

const PROGRESS_EVENT: &str = "storage-move-progress";
const SUBFOLDER: &str = "BM Launcher";
const SPACE_RESERVE: u64 = 256 * 1024 * 1024;
const CHUNK: usize = 1024 * 1024;
const EMIT_EVERY: Duration = Duration::from_millis(120);

static MOVING: AtomicBool = AtomicBool::new(false);
static CANCEL: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageError {
    Busy,
    GameRunning,
    SameFolder,
    InsideCurrent,
    NotEmpty,
    NoAccess,
    TooDeep,
    NoSpace,
    Cancelled,
    CopyFailed,
    SaveFailed,
}

impl StorageError {
    fn code(self) -> &'static str {
        match self {
            Self::Busy => "busy",
            Self::GameRunning => "gameRunning",
            Self::SameFolder => "sameFolder",
            Self::InsideCurrent => "insideCurrent",
            Self::NotEmpty => "notEmpty",
            Self::NoAccess => "noAccess",
            Self::TooDeep => "tooDeep",
            Self::NoSpace => "noSpace",
            Self::Cancelled => "cancelled",
            Self::CopyFailed => "copyFailed",
            Self::SaveFailed => "saveFailed",
        }
    }
}

impl From<StorageError> for String {
    fn from(e: StorageError) -> Self {
        format!("storage:{}", e.code())
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
    pub portable: bool,
    pub portable_blocked: bool,
    pub data_root: String,
    pub games_root: String,
    pub is_default: bool,
    pub free_bytes: Option<u64>,
    pub vault: VaultStatus,
    pub moving: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MovePlan {
    pub target: String,
    pub need_bytes: u64,
    pub free_bytes: Option<u64>,
    pub fast: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub info: StorageInfo,
    pub leftovers: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct MoveProgress {
    phase: &'static str,
    done: u64,
    total: u64,
}

struct MovingGuard;

impl MovingGuard {
    fn acquire() -> Result<Self, StorageError> {
        MOVING
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .map_err(|_| StorageError::Busy)?;
        CANCEL.store(false, Ordering::SeqCst);
        Ok(Self)
    }
}

impl Drop for MovingGuard {
    fn drop(&mut self) {
        MOVING.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Destination {
    Custom,
    Default,
}

struct SourceTree {
    files: Vec<(PathBuf, u64)>,
    dirs: Vec<PathBuf>,
    bytes: u64,
}

impl SourceTree {
    fn scan(root: &Path) -> Result<Self, StorageError> {
        let mut tree = Self { files: Vec::new(), dirs: Vec::new(), bytes: 0 };
        if root.is_dir() {
            tree.walk(root, Path::new(""))?;
        }
        Ok(tree)
    }

    fn walk(&mut self, abs: &Path, rel: &Path) -> Result<(), StorageError> {
        let rd = fs::read_dir(abs).map_err(|_| StorageError::NoAccess)?;
        for entry in rd {
            let entry = entry.map_err(|_| StorageError::NoAccess)?;
            let meta = entry.path().symlink_metadata().map_err(|_| StorageError::NoAccess)?;
            let child = rel.join(entry.file_name());
            if meta.is_dir() {
                self.dirs.push(child.clone());
                self.walk(&entry.path(), &child)?;
            } else if meta.is_file() {
                self.bytes += meta.len();
                self.files.push((child, meta.len()));
            }
        }
        Ok(())
    }

    fn is_empty(&self) -> bool {
        self.files.is_empty() && self.dirs.is_empty()
    }
}

struct Throttle {
    app: AppHandle,
    last: Instant,
}

impl Throttle {
    fn new(app: &AppHandle) -> Self {
        Self { app: app.clone(), last: Instant::now() - EMIT_EVERY }
    }

    fn emit(&mut self, phase: &'static str, done: u64, total: u64, force: bool) {
        if !force && self.last.elapsed() < EMIT_EVERY {
            return;
        }
        self.last = Instant::now();
        let _ = self.app.emit(PROGRESS_EVENT, MoveProgress { phase, done, total });
    }
}

struct GamesMover {
    app: AppHandle,
    from: PathBuf,
    to: PathBuf,
    destination: Destination,
}

impl GamesMover {
    fn new(app: &AppHandle, picked: Option<&str>) -> Result<Self, String> {
        let from = current_games_root()?;
        let (to, destination) = match picked.map(str::trim).filter(|s| !s.is_empty()) {
            Some(p) => (choose_target(&PathBuf::from(p))?, Destination::Custom),
            None => (DataLayout::current().default_minecraft_root(), Destination::Default),
        };
        let mover = Self { app: app.clone(), from, to, destination };
        mover.validate()?;
        Ok(mover)
    }

    fn validate(&self) -> Result<(), StorageError> {
        let from = canonical(&self.from);
        let to = canonical(&self.to);
        if same_path(&from, &to) {
            return Err(StorageError::SameFolder);
        }
        if is_within(&to, &from) || is_within(&from, &to) {
            return Err(StorageError::InsideCurrent);
        }
        if !dir_is_empty(&self.to) {
            return Err(StorageError::NotEmpty);
        }
        if long_paths::root_too_deep(&to) {
            return Err(StorageError::TooDeep);
        }
        Ok(())
    }

    fn plan(&self) -> Result<MovePlan, StorageError> {
        let tree = SourceTree::scan(&self.from)?;
        Ok(MovePlan {
            target: paths::path_for_display(&self.to),
            need_bytes: tree.bytes,
            free_bytes: free_space(&self.to),
            fast: same_volume(&self.from, &self.to),
        })
    }

    fn run(self) -> Result<MoveResult, String> {
        let _guard = MovingGuard::acquire()?;
        if install_control::game_running() {
            return Err(StorageError::GameRunning.into());
        }
        let tree = SourceTree::scan(&self.from)?;
        let mut throttle = Throttle::new(&self.app);
        throttle.emit("prepare", 0, tree.bytes, true);
        let existed = self.to.exists();
        let leftovers = if tree.is_empty() {
            self.prepare_target()?;
            self.switch_setting()?;
            false
        } else if self.try_rename() {
            if let Err(e) = self.switch_setting() {
                let _ = fs::rename(&self.to, &self.from);
                if existed {
                    let _ = fs::create_dir_all(&self.to);
                }
                return Err(e.into());
            }
            false
        } else {
            self.copy_and_switch(&tree, &mut throttle, existed)?
        };
        throttle.emit("done", tree.bytes, tree.bytes, true);
        Ok(MoveResult { info: storage_info()?, leftovers })
    }

    fn prepare_target(&self) -> Result<(), StorageError> {
        fs::create_dir_all(&self.to).map_err(|_| StorageError::NoAccess)?;
        if paths::dir_is_writable(&self.to) {
            return Ok(());
        }
        let _ = fs::remove_dir(&self.to);
        Err(StorageError::NoAccess)
    }

    fn try_rename(&self) -> bool {
        if self.to.exists() && fs::remove_dir(&self.to).is_err() {
            return false;
        }
        let Some(parent) = self.to.parent() else {
            return false;
        };
        if fs::create_dir_all(parent).is_err() {
            return false;
        }
        fs::rename(&self.from, &self.to).is_ok()
    }

    fn copy_and_switch(&self, tree: &SourceTree, throttle: &mut Throttle, existed: bool) -> Result<bool, StorageError> {
        if let Err(e) = self.prepare_target() {
            self.rollback(existed);
            return Err(e);
        }
        if let Some(free) = free_space(&self.to) {
            if free < tree.bytes.saturating_add(SPACE_RESERVE) {
                self.rollback(existed);
                return Err(StorageError::NoSpace);
            }
        }
        if let Err(e) = self.copy_all(tree, throttle) {
            self.rollback(existed);
            return Err(e);
        }
        if let Err(e) = self.switch_setting() {
            self.rollback(existed);
            return Err(e);
        }
        throttle.emit("cleanup", tree.bytes, tree.bytes, true);
        Ok(!self.remove_source())
    }

    fn copy_all(&self, tree: &SourceTree, throttle: &mut Throttle) -> Result<(), StorageError> {
        for dir in &tree.dirs {
            fs::create_dir_all(self.to.join(dir)).map_err(|_| StorageError::CopyFailed)?;
        }
        let mut done = 0u64;
        let mut buf = vec![0u8; CHUNK];
        for (rel, size) in &tree.files {
            let dst = self.to.join(rel);
            copy_file(&self.from.join(rel), &dst, &mut buf, |n| {
                done += n;
                throttle.emit("copy", done, tree.bytes, false);
            })?;
            let copied = fs::metadata(&dst).map(|m| m.len()).map_err(|_| StorageError::CopyFailed)?;
            if copied != *size {
                return Err(StorageError::CopyFailed);
            }
        }
        throttle.emit("copy", tree.bytes, tree.bytes, true);
        Ok(())
    }

    fn rollback(&self, existed: bool) {
        if existed {
            let _ = fs::create_dir_all(&self.to);
            if let Ok(rd) = fs::read_dir(&self.to) {
                for entry in rd.flatten() {
                    let p = entry.path();
                    let _ = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
                }
            }
        } else {
            let _ = fs::remove_dir_all(&self.to);
        }
    }

    fn switch_setting(&self) -> Result<(), StorageError> {
        let mut state = home::load_home().map_err(|_| StorageError::SaveFailed)?;
        state.minecraft_directory = match self.destination {
            Destination::Default => None,
            Destination::Custom => Some(DataLayout::current().store_user_path(&self.to)),
        };
        home::save_home(&state).map_err(|_| StorageError::SaveFailed)
    }

    fn remove_source(&self) -> bool {
        fs::remove_dir_all(&self.from).is_ok() || dir_is_empty(&self.from)
    }
}

fn copy_file(
    src: &Path,
    dst: &Path,
    buf: &mut [u8],
    mut on_chunk: impl FnMut(u64),
) -> Result<(), StorageError> {
    let mut input = File::open(src).map_err(|_| StorageError::CopyFailed)?;
    let mut output = File::create(dst).map_err(|_| StorageError::CopyFailed)?;
    loop {
        if CANCEL.load(Ordering::SeqCst) {
            return Err(StorageError::Cancelled);
        }
        let n = input.read(buf).map_err(|_| StorageError::CopyFailed)?;
        if n == 0 {
            break;
        }
        output.write_all(&buf[..n]).map_err(|e| {
            if is_disk_full(&e) {
                StorageError::NoSpace
            } else {
                StorageError::CopyFailed
            }
        })?;
        on_chunk(n as u64);
    }
    output.sync_all().map_err(|_| StorageError::CopyFailed)?;
    if let Ok(modified) = fs::metadata(src).and_then(|m| m.modified()) {
        let _ = output.set_modified(modified);
    }
    Ok(())
}

fn is_disk_full(e: &std::io::Error) -> bool {
    matches!(e.raw_os_error(), Some(112) | Some(39) | Some(28))
}

fn current_games_root() -> Result<PathBuf, String> {
    let state = home::load_home()?;
    paths::resolve_minecraft_data_root(state.minecraft_directory.as_deref())
}

fn choose_target(picked: &Path) -> Result<PathBuf, StorageError> {
    if !picked.is_absolute() {
        return Err(StorageError::NoAccess);
    }
    if dir_is_empty(picked) && picked.parent().is_some() {
        return Ok(picked.to_path_buf());
    }
    Ok(picked.join(SUBFOLDER))
}

fn dir_is_empty(p: &Path) -> bool {
    match fs::read_dir(p) {
        Ok(mut rd) => rd.next().is_none(),
        Err(_) => !p.exists(),
    }
}

fn canonical(p: &Path) -> PathBuf {
    let mut existing = p.to_path_buf();
    let mut tail = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name().map(|n| n.to_os_string()) else {
            break;
        };
        tail.push(name);
        if !existing.pop() {
            break;
        }
    }
    let mut out = fs::canonicalize(&existing)
        .map(|c| PathBuf::from(paths::path_for_display(&c)))
        .unwrap_or(existing);
    for name in tail.into_iter().rev() {
        out.push(name);
    }
    out
}

fn path_key(p: &Path) -> String {
    let s = paths::path_for_display(p).replace('/', "\\");
    let s = s.trim_end_matches('\\').to_string();
    if cfg!(windows) {
        s.to_lowercase()
    } else {
        s
    }
}

fn same_path(a: &Path, b: &Path) -> bool {
    path_key(a) == path_key(b)
}

fn is_within(inner: &Path, outer: &Path) -> bool {
    let inner = path_key(inner);
    let outer = path_key(outer);
    inner.len() > outer.len() && inner.starts_with(&outer) && inner[outer.len()..].starts_with('\\')
}

fn disk_for(p: &Path) -> Option<(String, u64)> {
    let key = path_key(&canonical(p));
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    disks
        .iter()
        .map(|d| (path_key(d.mount_point()), d.available_space()))
        .filter(|(mount, _)| key == *mount || key.starts_with(&format!("{mount}\\")) || mount.is_empty())
        .max_by_key(|(mount, _)| mount.len())
}

pub(crate) fn free_space(p: &Path) -> Option<u64> {
    disk_for(p).map(|(_, free)| free)
}

fn same_volume(a: &Path, b: &Path) -> bool {
    match (disk_for(a), disk_for(b)) {
        (Some((x, _)), Some((y, _))) => x == y,
        _ => false,
    }
}

pub fn storage_info() -> Result<StorageInfo, String> {
    let layout = DataLayout::current();
    let state = home::load_home()?;
    let games = paths::resolve_minecraft_data_root(state.minecraft_directory.as_deref())?;
    Ok(StorageInfo {
        portable: layout.is_portable(),
        portable_blocked: layout.portable_blocked(),
        data_root: paths::path_for_display(layout.root()),
        games_root: paths::path_for_display(&games),
        is_default: same_path(&canonical(&games), &canonical(&layout.default_minecraft_root())),
        free_bytes: free_space(&games),
        vault: account_store::vault_status()?,
        moving: MOVING.load(Ordering::SeqCst),
    })
}

pub fn is_moving() -> bool {
    MOVING.load(Ordering::SeqCst)
}

pub fn plan_move(app: &AppHandle, picked: Option<&str>) -> Result<MovePlan, String> {
    Ok(GamesMover::new(app, picked)?.plan()?)
}

pub async fn move_games(app: AppHandle, picked: Option<String>) -> Result<MoveResult, String> {
    tauri::async_runtime::spawn_blocking(move || GamesMover::new(&app, picked.as_deref())?.run())
        .await
        .map_err(|_| String::from(StorageError::CopyFailed))?
}

pub fn cancel_move() {
    if MOVING.load(Ordering::SeqCst) {
        CANCEL.store(true, Ordering::SeqCst);
    }
}

pub async fn pick_folder(app: AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let picked = tauri::async_runtime::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
        .await
        .map_err(|e| e.to_string())?;
    Ok(picked
        .and_then(|p| p.into_path().ok())
        .map(|p| paths::path_for_display(&p)))
}
