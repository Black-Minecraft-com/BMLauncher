mod find;
mod program;
mod source;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;
use tauri_plugin_dialog::DialogExt;

use crate::launcher::{launcher_log, paths};
use find::Editor;

const SYSTEM: &str = "system";
const CUSTOM: &str = "custom";

static LOCK: Mutex<()> = Mutex::new(());

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct EditorPrefs {
    choice: String,
    custom: Option<PathBuf>,
}

impl Default for EditorPrefs {
    fn default() -> Self {
        Self { choice: SYSTEM.into(), custom: None }
    }
}

#[derive(Debug, PartialEq)]
enum Pick {
    System,
    Program(PathBuf),
    Missing(String),
}

#[derive(Debug, Serialize)]
pub struct LogEditorState {
    choice: String,
    editors: Vec<Editor>,
    custom: Option<Editor>,
    missing: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct LogEditorOpened {
    missing: Option<String>,
}

impl EditorPrefs {
    fn path() -> Result<PathBuf, String> {
        Ok(paths::launcher_settings_dir()?.join("log_editor.json"))
    }

    fn load() -> Self {
        Self::path().map(|p| Self::load_from(&p)).unwrap_or_default()
    }

    fn load_from(path: &Path) -> Self {
        std::fs::read_to_string(path).ok().and_then(|raw| serde_json::from_str(&raw).ok()).unwrap_or_default()
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        let tmp = path.with_extension("tmp.json");
        let body = serde_json::to_vec_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    fn update(change: impl FnOnce(&mut Self) -> Result<(), String>) -> Result<Self, String> {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        let mut prefs = Self::load();
        change(&mut prefs)?;
        prefs.save_to(&Self::path()?)?;
        Ok(prefs)
    }

    fn choose(&mut self, id: &str) -> Result<(), String> {
        let ok = id == SYSTEM || (id == CUSTOM && self.custom.is_some()) || find::by_id(id).is_some();
        if !ok {
            return Err("Такого редактора нет в списке".into());
        }
        self.choice = id.into();
        Ok(())
    }

    fn choose_program(&mut self, path: PathBuf) -> Result<(), String> {
        if !find::is_program(&path) {
            return Err("Это не программа — выбери файл, которым запускается редактор".into());
        }
        self.custom = Some(path);
        self.choice = CUSTOM.into();
        Ok(())
    }

    fn custom_editor(&self) -> Option<Editor> {
        let path = self.custom.clone()?;
        let name = path.file_stem()?.to_string_lossy().into_owned();
        Some(Editor { id: CUSTOM.into(), name, path })
    }

    fn pick(&self) -> Pick {
        if self.choice == CUSTOM {
            return match self.custom_editor() {
                Some(e) if find::is_program(&e.path) => Pick::Program(e.path),
                Some(e) => Pick::Missing(e.name),
                None => Pick::System,
            };
        }
        match find::by_id(&self.choice) {
            Some(known) => match known.locate() {
                Some(e) => Pick::Program(e.path),
                None => Pick::Missing(known.name.into()),
            },
            None => Pick::System,
        }
    }

    fn state(&self) -> LogEditorState {
        let missing = match self.pick() {
            Pick::Missing(name) => Some(name),
            _ => None,
        };
        LogEditorState { choice: self.choice.clone(), editors: find::installed(), custom: self.custom_editor(), missing }
    }
}

fn open(row_id: &str, source: &str) -> Result<LogEditorOpened, String> {
    let pick = EditorPrefs::load().pick();
    if let Pick::Missing(name) = pick {
        launcher_log::append_line(&format!("Редактор логов «{name}» не найден на диске"));
        return Ok(LogEditorOpened { missing: Some(name) });
    }
    let file = source::readable_file(row_id, source)?;
    match pick {
        Pick::Program(path) => program::open_with(&path, &file)?,
        _ => program::open_with_system(&file)?,
    }
    Ok(LogEditorOpened { missing: None })
}

async fn blocking<T: Send + 'static>(task: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tokio::task::spawn_blocking(task).await.map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn log_editor_state() -> Result<LogEditorState, String> {
    blocking(|| Ok(EditorPrefs::load().state())).await
}

#[tauri::command]
pub async fn log_editor_choose(id: String) -> Result<LogEditorState, String> {
    blocking(move || Ok(EditorPrefs::update(|p| p.choose(&id))?.state())).await
}

#[tauri::command]
pub async fn log_editor_pick(app: AppHandle, title: String) -> Result<LogEditorState, String> {
    blocking(move || {
        let mut dialog = app.dialog().file().set_title(title);
        if cfg!(windows) {
            dialog = dialog.add_filter("*.exe", &["exe"]);
        } else if cfg!(target_os = "macos") {
            dialog = dialog.set_directory("/Applications");
        }
        let Some(picked) = dialog.blocking_pick_file() else {
            return Ok(EditorPrefs::load().state());
        };
        let path = picked.into_path().map_err(|e| e.to_string())?;
        Ok(EditorPrefs::update(|p| p.choose_program(path))?.state())
    })
    .await
}

#[tauri::command]
pub async fn log_editor_open(row_id: String, source: String) -> Result<LogEditorOpened, String> {
    blocking(move || open(row_id.trim(), &source)).await
}

#[cfg(test)]
mod tests {
    use super::*;

    pub struct Scratch(PathBuf);

    impl Scratch {
        pub fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("bm-log-editor-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        pub fn path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn system_editor_is_the_default() {
        assert_eq!(EditorPrefs::default().pick(), Pick::System);
        assert_eq!(EditorPrefs { choice: "unknown".into(), custom: None }.pick(), Pick::System);
    }

    #[test]
    fn only_listed_editors_can_be_chosen() {
        let mut prefs = EditorPrefs::default();
        assert!(prefs.choose("C:/evil.exe").is_err());
        assert!(prefs.choose(CUSTOM).is_err());
        assert!(prefs.choose("vscode").is_ok());
        assert_eq!(prefs.choice, "vscode");
    }

    #[test]
    fn own_program_works_until_it_disappears() {
        let own = std::env::current_exe().unwrap();
        let mut prefs = EditorPrefs::default();
        prefs.choose_program(own.clone()).unwrap();
        assert_eq!(prefs.pick(), Pick::Program(own));
        let dir = Scratch::new("gone");
        prefs.custom = Some(dir.path().join("MyEditor.exe"));
        assert_eq!(prefs.pick(), Pick::Missing("MyEditor".into()));
        assert_eq!(prefs.state().missing.as_deref(), Some("MyEditor"));
        assert!(prefs.choose_program(dir.path().join("MyEditor.exe")).is_err());
    }

    #[test]
    fn choice_survives_a_restart() {
        let dir = Scratch::new("prefs");
        let file = dir.path().join("log_editor.json");
        assert_eq!(EditorPrefs::load_from(&file), EditorPrefs::default());
        let prefs = EditorPrefs { choice: CUSTOM.into(), custom: Some(dir.path().join("a.exe")) };
        prefs.save_to(&file).unwrap();
        assert_eq!(EditorPrefs::load_from(&file), prefs);
        std::fs::write(&file, b"{").unwrap();
        assert_eq!(EditorPrefs::load_from(&file), EditorPrefs::default());
    }
}
