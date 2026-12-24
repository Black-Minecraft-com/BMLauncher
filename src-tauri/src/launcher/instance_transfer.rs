use std::path::{Path, PathBuf};
use std::sync::Mutex;

use chrono::Local;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::launcher::file_copy::{self, CancelToken, CopyPlan};
use crate::launcher::game_options::{same_dir, GameOptions};
use crate::launcher::instances;
use crate::launcher::server_list;

const EVENT: &str = "transfer-progress";
const OPTIFINE_FILES: &[&str] = &["optionsof.txt", "optionsshaders.txt"];
const SHADER_CONFIGS: &[&str] = &["iris.properties", "oculus.properties"];

static RUNNING: Mutex<Option<CancelToken>> = Mutex::new(None);

#[derive(Debug, Clone, Copy, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferChoice {
    #[serde(default)]
    pub controls: bool,
    #[serde(default)]
    pub options: bool,
    #[serde(default)]
    pub optifine: bool,
    #[serde(default)]
    pub resourcepacks: bool,
    #[serde(default)]
    pub servers: bool,
    #[serde(default)]
    pub worlds: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferPreview {
    pub controls: bool,
    pub options: bool,
    pub optifine: bool,
    pub resourcepacks: u32,
    pub servers: u32,
    pub worlds: u32,
    pub target_options: bool,
    pub target_optifine: bool,
    pub resourcepack_conflicts: u32,
    pub servers_new: u32,
    pub world_conflicts: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferResult {
    pub files: u32,
    pub servers: u32,
    pub worlds: u32,
    pub backup: Option<String>,
}

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct TransferProgress {
    done: u64,
    size: u64,
}

struct Pair {
    from: PathBuf,
    to: PathBuf,
}

impl Pair {
    fn resolve(from_row: &str, to_row: &str) -> Result<Self, String> {
        if from_row == to_row {
            return Err("Это та же самая сборка".into());
        }
        let from = instances::existing_game_dir(from_row).ok_or_else(|| "В той сборке ещё ничего нет".to_string())?;
        let to = instances::browse_target_path(to_row, None)?;
        if same_dir(&from, &to) {
            return Err("Это та же самая сборка".into());
        }
        Ok(Self { from, to })
    }

    fn names(dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir)
            .map(|it| {
                it.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .filter(|n| !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default()
    }

    fn worlds(dir: &Path) -> Vec<String> {
        Self::names(&dir.join("saves"))
            .into_iter()
            .filter(|n| dir.join("saves").join(n).join("level.dat").is_file())
            .collect()
    }

    fn has_optifine(dir: &Path) -> bool {
        OPTIFINE_FILES.iter().any(|f| dir.join(f).is_file())
            || SHADER_CONFIGS.iter().any(|f| dir.join("config").join(f).is_file())
            || !Self::names(&dir.join("shaderpacks")).is_empty()
    }

    fn conflicts(&self, sub: &str) -> u32 {
        let mine = Self::names(&self.to.join(sub));
        Self::names(&self.from.join(sub)).iter().filter(|n| mine.contains(n)).count() as u32
    }

    fn preview(&self) -> TransferPreview {
        let source_options = GameOptions::read(&self.from);
        let mine = Self::worlds(&self.to);
        TransferPreview {
            controls: source_options.as_ref().is_some_and(GameOptions::has_controls),
            options: source_options.is_some(),
            optifine: Self::has_optifine(&self.from),
            resourcepacks: Self::names(&self.from.join("resourcepacks")).len() as u32,
            servers: server_list::entries(&self.from).len() as u32,
            worlds: Self::worlds(&self.from).len() as u32,
            target_options: GameOptions::read(&self.to).is_some(),
            target_optifine: Self::has_optifine(&self.to),
            resourcepack_conflicts: self.conflicts("resourcepacks"),
            servers_new: server_list::missing_in(&self.from, &self.to).len() as u32,
            world_conflicts: Self::worlds(&self.from).iter().filter(|w| mine.contains(w)).count() as u32,
        }
    }
}

struct Backup {
    root: PathBuf,
    kept: Vec<PathBuf>,
}

impl Backup {
    fn new(game_dir: &Path) -> Self {
        let stamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
        Self { root: game_dir.join(".blau").join("backup").join(stamp), kept: Vec::new() }
    }

    fn keep(&mut self, game_dir: &Path, rel: &Path) -> Result<(), String> {
        let src = game_dir.join(rel);
        if !src.exists() {
            return Ok(());
        }
        let dst = self.root.join(rel);
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        std::fs::rename(&src, &dst).map_err(|e| format!("{}: {e}", src.display()))?;
        self.kept.push(rel.to_path_buf());
        Ok(())
    }

    fn restore(&self, game_dir: &Path) {
        for rel in &self.kept {
            let now = game_dir.join(rel);
            if now.is_dir() {
                let _ = std::fs::remove_dir_all(&now);
            } else if now.exists() {
                let _ = std::fs::remove_file(&now);
            }
            let _ = std::fs::rename(self.root.join(rel), &now);
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }

    fn location(&self) -> Option<String> {
        (!self.kept.is_empty()).then(|| crate::launcher::paths::path_for_display(&self.root))
    }
}

struct Transfer<'a> {
    pair: &'a Pair,
    choice: TransferChoice,
    backup: Backup,
    plan: CopyPlan,
    new_worlds: Vec<PathBuf>,
}

impl<'a> Transfer<'a> {
    fn new(pair: &'a Pair, choice: TransferChoice) -> Self {
        Self { pair, choice, backup: Backup::new(&pair.to), plan: CopyPlan::new(), new_worlds: Vec::new() }
    }

    fn apply_options(&mut self) -> Result<u32, String> {
        let TransferChoice { controls, options, .. } = self.choice;
        if !controls && !options {
            return Ok(0);
        }
        let Some(source) = GameOptions::read(&self.pair.from) else { return Ok(0) };
        let current = GameOptions::read(&self.pair.to);
        let next = if controls && options {
            GameOptions::only(&source, |_| true)
        } else {
            let pick = move |k: &str| GameOptions::is_control(k) == controls;
            match current {
                Some(mut mine) => {
                    mine.take_from(&source, pick);
                    mine
                }
                None => GameOptions::only(&source, pick),
            }
        };
        self.backup.keep(&self.pair.to, Path::new(crate::launcher::game_options::OPTIONS_FILE))?;
        next.write(&self.pair.to)?;
        Ok(1)
    }

    fn replace_into(&mut self, rel: &Path) -> Result<(), String> {
        let src = self.pair.from.join(rel);
        if !src.exists() {
            return Ok(());
        }
        self.backup.keep(&self.pair.to, rel)?;
        let dst = self.pair.to.join(rel);
        self.plan.add_tree(&src, &dst, &|_| false, &CancelToken::default())
    }

    fn merge_folder(&mut self, sub: &str) -> Result<(), String> {
        for name in Pair::names(&self.pair.from.join(sub)) {
            self.replace_into(&Path::new(sub).join(name))?;
        }
        Ok(())
    }

    fn plan_files(&mut self) -> Result<(), String> {
        if self.choice.optifine {
            for f in OPTIFINE_FILES {
                self.replace_into(Path::new(f))?;
            }
            for f in SHADER_CONFIGS {
                self.replace_into(&Path::new("config").join(f))?;
            }
            self.merge_folder("shaderpacks")?;
        }
        if self.choice.resourcepacks {
            self.merge_folder("resourcepacks")?;
        }
        if self.choice.worlds {
            let saves = self.pair.to.join("saves");
            let mut taken: Vec<String> = Pair::worlds(&self.pair.to);
            for world in Pair::worlds(&self.pair.from) {
                let mut name = file_copy::free_name(&saves, &world);
                while taken.contains(&name) {
                    name = format!("{name} (2)");
                }
                taken.push(name.clone());
                let dst = saves.join(&name);
                self.plan.add_tree(&self.pair.from.join("saves").join(&world), &dst, &|p| p.file_name().is_some_and(|n| n == "session.lock"), &CancelToken::default())?;
                self.new_worlds.push(dst);
            }
        }
        Ok(())
    }

    fn rollback_worlds(&self) {
        for w in &self.new_worlds {
            let _ = std::fs::remove_dir_all(w);
        }
    }
}

struct RunGuard;

impl RunGuard {
    fn start() -> Result<(Self, CancelToken), String> {
        let mut slot = RUNNING.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_some() {
            return Err("Перенос уже идёт".into());
        }
        let token = CancelToken::default();
        *slot = Some(token.clone());
        Ok((Self, token))
    }
}

impl Drop for RunGuard {
    fn drop(&mut self) {
        *RUNNING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

pub fn preview(from_row: &str, to_row: &str) -> Result<TransferPreview, String> {
    Ok(Pair::resolve(from_row, to_row)?.preview())
}

pub fn cancel() {
    if let Some(token) = RUNNING.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        token.cancel();
    }
}

pub fn run(app: &AppHandle, from_row: &str, to_row: &str, choice: TransferChoice) -> Result<TransferResult, String> {
    let (_guard, token) = RunGuard::start()?;
    let pair = Pair::resolve(from_row, to_row)?;
    let mut job = Transfer::new(&pair, choice);
    if let Err(e) = job.plan_files() {
        job.backup.restore(&pair.to);
        return Err(e);
    }
    let plan = std::mem::replace(&mut job.plan, CopyPlan::new());
    let size = plan.total_bytes();
    let copied = plan.run(&token, |done, _| {
        let _ = app.emit(EVENT, TransferProgress { done, size });
    });
    let files = match copied {
        Ok(n) => n,
        Err(e) => {
            job.rollback_worlds();
            job.backup.restore(&pair.to);
            return Err(e);
        }
    };
    let options = job.apply_options()?;
    let servers = if choice.servers { server_list::merge(&pair.from, &pair.to)? } else { 0 };
    Ok(TransferResult {
        files: files + options,
        servers,
        worlds: job.new_worlds.len() as u32,
        backup: job.backup.location(),
    })
}
