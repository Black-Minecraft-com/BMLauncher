use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::launcher::{launcher_log, paths, whole_file};

#[cfg(windows)]
mod container;

pub const NO_FRIENDS: &str = "Эта сборка в песочнице, игра с друзьями в ней пока не работает. Выключи песочницу у этой сборки и запусти её заново";
const BAD_FOLDER: &str = "Эту папку песочнице открывать нельзя: в ней лежат пароли, входы или сама система. Выбери папку поуже";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OpenFolder {
    pub path: String,
    #[serde(default)]
    pub write: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SandboxPrefs {
    pub on: bool,
    pub rows: BTreeMap<String, bool>,
    pub downloads: bool,
    pub documents: bool,
    pub folders: Vec<OpenFolder>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SandboxState {
    pub supported: bool,
    #[serde(flatten)]
    pub prefs: SandboxPrefs,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase", tag = "what")]
pub enum SandboxChange {
    On { on: bool },
    Row { row_id: String, on: Option<bool> },
    Downloads { on: bool },
    Documents { on: bool },
    Write { path: String, on: bool },
    Forget { path: String },
}

pub enum GameChild {
    Plain(Child),
    #[cfg(windows)]
    Boxed(container::BoxedChild),
}

type Pipe = Box<dyn Read + Send>;

static TURN: Mutex<()> = Mutex::new(());

impl SandboxPrefs {
    fn path() -> Result<PathBuf, String> {
        Ok(paths::launcher_settings_dir()?.join("sandbox.json"))
    }

    fn load() -> Self {
        Self::path().ok().and_then(|p| std::fs::read(p).ok()).and_then(|raw| serde_json::from_slice(&raw).ok()).unwrap_or_default()
    }

    fn save(&self) -> Result<(), String> {
        whole_file::write(&Self::path()?, &serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?)
    }

    fn covers(&self, row: &str) -> bool {
        self.rows.get(row).copied().unwrap_or(self.on)
    }

    fn doors(&self) -> Vec<(PathBuf, bool)> {
        let mut out = Vec::new();
        if self.downloads {
            out.extend(dirs::download_dir().map(|d| (d, false)));
        }
        if self.documents {
            out.extend(dirs::document_dir().map(|d| (d, false)));
        }
        out.extend(self.folders.iter().map(|f| (PathBuf::from(&f.path), f.write)));
        out
    }

    fn apply(&mut self, change: SandboxChange) {
        match change {
            SandboxChange::On { on } => self.on = on,
            SandboxChange::Row { row_id, on: Some(on) } => {
                self.rows.insert(row_id, on);
            }
            SandboxChange::Row { row_id, on: None } => {
                self.rows.remove(&row_id);
            }
            SandboxChange::Downloads { on } => self.downloads = on,
            SandboxChange::Documents { on } => self.documents = on,
            SandboxChange::Write { path, on } => {
                for folder in self.folders.iter_mut().filter(|f| f.path == path) {
                    folder.write = on;
                }
            }
            SandboxChange::Forget { path } => self.folders.retain(|f| f.path != path),
        }
    }
}

pub fn supported() -> bool {
    cfg!(windows)
}

pub fn wanted(row: &str) -> bool {
    supported() && SandboxPrefs::load().covers(row)
}

#[cfg(windows)]
fn build_name(row: &str) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(row.as_bytes()).iter().take(12).map(|b| format!("{b:02x}")).collect()
}

fn inside(path: &Path, parent: &Path) -> bool {
    let low = |p: &Path| p.to_string_lossy().replace('/', "\\").trim_end_matches('\\').to_lowercase();
    let (path, parent) = (low(path), low(parent));
    path == parent || path.strip_prefix(&parent).is_some_and(|rest| rest.starts_with('\\'))
}

fn forbidden(path: &Path) -> bool {
    if path.parent().is_none() {
        return true;
    }
    let env = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let secret: Vec<PathBuf> = [dirs::config_dir(), dirs::data_local_dir(), env("SystemRoot"), env("ProgramData"), env("ProgramFiles"), env("ProgramFiles(x86)")]
        .into_iter()
        .flatten()
        .chain(dirs::home_dir().into_iter().flat_map(|h| [h.join("AppData"), h.join(".ssh"), h.join(".gnupg"), h.join(".aws")]))
        .collect();
    let holds_secret = |p: &PathBuf| inside(path, p) || inside(p, path);
    dirs::home_dir().is_some_and(|home| inside(&home, path)) || secret.iter().any(holds_secret)
}

#[cfg(windows)]
fn files_named_in(argv: &[String]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for arg in argv {
        let value = match arg.strip_prefix("-javaagent:").or_else(|| arg.strip_prefix('@')) {
            Some(rest) => rest,
            None if arg.starts_with('-') => arg.split_once('=').map_or("", |(_, v)| v),
            None => arg,
        };
        for piece in value.split(';') {
            let whole = PathBuf::from(piece);
            let found = if whole.is_absolute() && whole.exists() { Some(whole) } else { piece.split_once('=').map(|(p, _)| PathBuf::from(p)).filter(|p| p.is_absolute() && p.exists()) };
            out.extend(found.filter(|p| !out.contains(p)));
        }
    }
    out
}

#[cfg(windows)]
fn libraries_of(files: &[PathBuf]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = Vec::new();
    for file in files {
        let home = file.ancestors().find(|p| p.file_name().is_some_and(|n| n.eq_ignore_ascii_case("libraries")));
        if let Some(home) = home.filter(|h| !out.iter().any(|p| p == h)) {
            out.push(home.to_path_buf());
        }
    }
    out
}

impl GameChild {
    pub fn id(&self) -> u32 {
        match self {
            GameChild::Plain(child) => child.id(),
            #[cfg(windows)]
            GameChild::Boxed(child) => child.pid,
        }
    }

    pub fn outputs(&mut self) -> (Option<Pipe>, Option<Pipe>) {
        match self {
            GameChild::Plain(child) => (child.stdout.take().map(|o| Box::new(o) as Pipe), child.stderr.take().map(|e| Box::new(e) as Pipe)),
            #[cfg(windows)]
            GameChild::Boxed(child) => (child.stdout.take().map(|o| Box::new(o) as Pipe), child.stderr.take().map(|e| Box::new(e) as Pipe)),
        }
    }

    pub fn wait(&mut self) -> Option<i32> {
        match self {
            GameChild::Plain(child) => child.wait().ok().and_then(|s| s.code()),
            #[cfg(windows)]
            GameChild::Boxed(child) => child.wait(),
        }
    }
}

pub fn start_plain(mut command: Command) -> std::io::Result<GameChild> {
    command.spawn().map(GameChild::Plain)
}

#[cfg(windows)]
pub fn start_boxed(row: &str, mut argv: Vec<String>, java: &Path, env: &[(String, String)], game_dir: &Path) -> Result<GameChild, String> {
    let prefs = SandboxPrefs::load();
    let trouble = |e: String| format!("Песочница не запустилась, поэтому игру я не открыла: {e}. Можно выключить песочницу у этой сборки и играть без неё.");
    let room = paths::launcher_dir().map_err(trouble)?.join("sandbox");
    let child = container::start(&build_name(row), &mut argv, java, env, game_dir, &room, &prefs.doors()).map_err(trouble)?;
    Ok(GameChild::Boxed(child))
}

#[cfg(not(windows))]
pub fn start_boxed(_row: &str, _argv: Vec<String>, _java: &Path, _env: &[(String, String)], _game_dir: &Path) -> Result<GameChild, String> {
    Err("Песочница пока работает только в Windows".into())
}

fn state(prefs: SandboxPrefs) -> SandboxState {
    SandboxState { supported: supported(), prefs }
}

fn change_doors(act: impl FnOnce(&mut SandboxPrefs) -> Result<(), String>) -> Result<SandboxState, String> {
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    let mut prefs = SandboxPrefs::load();
    let before = prefs.doors();
    act(&mut prefs)?;
    prefs.save()?;
    let after = prefs.doors();
    #[cfg(windows)]
    for (path, _) in before.iter().filter(|(path, write)| !after.iter().any(|(p, w)| p == path && w == write)) {
        container::close_door(path);
    }
    let _ = (before, after);
    launcher_log::append_line(&format!("Песочница: общая {}, своих решений у сборок {}, открытых папок {}", prefs.on, prefs.rows.len(), prefs.doors().len()));
    Ok(state(prefs))
}

#[tauri::command]
pub fn sandbox_state() -> SandboxState {
    state(SandboxPrefs::load())
}

#[tauri::command]
pub async fn sandbox_change(change: SandboxChange) -> Result<SandboxState, String> {
    tokio::task::spawn_blocking(move || {
        change_doors(|prefs| {
            prefs.apply(change);
            Ok(())
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn sandbox_folder_add(app: AppHandle) -> Result<SandboxState, String> {
    let Some(picked) = crate::launcher::storage::pick_folder(app).await? else {
        return Ok(sandbox_state());
    };
    if forbidden(Path::new(&picked)) {
        return Err(BAD_FOLDER.into());
    }
    tokio::task::spawn_blocking(move || {
        change_doors(|prefs| {
            if !prefs.folders.iter().any(|f| f.path == picked) {
                prefs.folders.push(OpenFolder { path: picked, write: false });
            }
            Ok(())
        })
    })
    .await
    .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_build_follows_the_launcher_until_it_has_its_own_choice() {
        let mut prefs = SandboxPrefs::default();
        assert!(!prefs.covers("a"));
        prefs.apply(SandboxChange::On { on: true });
        prefs.apply(SandboxChange::Row { row_id: "b".into(), on: Some(false) });
        assert!(prefs.covers("a") && !prefs.covers("b"));
        prefs.apply(SandboxChange::Row { row_id: "b".into(), on: None });
        assert!(prefs.covers("b"));
    }

    #[test]
    fn documents_are_never_open_for_writing() {
        let prefs = SandboxPrefs { documents: true, downloads: true, ..SandboxPrefs::default() };
        assert!(prefs.doors().iter().all(|(_, write)| !write));
    }

    #[cfg(windows)]
    #[test]
    fn folders_with_passwords_and_the_system_stay_closed() {
        let home = dirs::home_dir().unwrap();
        for bad in [home.clone(), home.parent().unwrap().to_path_buf(), PathBuf::from("C:\\"), home.join("AppData"), home.join("AppData\\Local\\Google"), home.join(".ssh"), PathBuf::from("C:\\Windows\\Temp")] {
            assert!(forbidden(&bad), "{}", bad.display());
        }
        for good in [home.join("Pictures"), home.join("Desktop\\schematics"), PathBuf::from("D:\\Minecraft")] {
            assert!(!forbidden(&good), "{}", good.display());
        }
    }

    #[cfg(windows)]
    #[test]
    fn every_file_the_game_is_started_with_is_found() {
        let dir = std::env::temp_dir().join(format!("bm-box-args-{}", std::process::id()));
        let lib = dir.join("libraries").join("a");
        std::fs::create_dir_all(&lib).unwrap();
        for name in ["one.jar", "two.jar", "agent.jar"] {
            std::fs::write(lib.join(name), "x").unwrap();
        }
        let at = |name: &str| lib.join(name).to_string_lossy().to_string();
        let argv = [format!("-javaagent:{}=ely.by", at("agent.jar")), "-cp".into(), format!("{};{}", at("one.jar"), at("two.jar")), "--username".into(), "Steve".into(), "-Xmx2G".into()];
        let found = files_named_in(&argv);
        assert_eq!(found.len(), 3);
        assert_eq!(libraries_of(&found), [dir.join("libraries")]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
