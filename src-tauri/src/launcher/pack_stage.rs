use std::path::{Path, PathBuf};

use sha1::{Digest, Sha1};

use crate::launcher::content;
use crate::launcher::haul;
use crate::launcher::home;
use crate::launcher::instances;
use crate::launcher::jobs::{self, Hold};
use crate::launcher::paths;

pub(crate) struct PackStage {
    dir: PathBuf,
    zip: PathBuf,
    _turn: Option<Hold>,
}

fn root() -> Result<PathBuf, String> {
    let h = home::load_home()?;
    Ok(paths::resolve_minecraft_data_root(h.minecraft_directory.as_deref())?.join("home").join("_unfinished"))
}

fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let dest = to.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

pub(crate) fn sweep() {
    if let Ok(dir) = root() {
        haul::sweep_dir(&dir);
    }
}

impl PackStage {
    pub(crate) async fn open(key: &str) -> Result<Self, String> {
        let turn = jobs::hold(format!("pack:{key}")).await?;
        Self::open_in(&root()?, key).map(|stage| Self { _turn: Some(turn), ..stage })
    }

    pub(crate) fn open_in(root: &Path, key: &str) -> Result<Self, String> {
        let name = content::hex(&Sha1::digest(key.as_bytes()))[..12].to_string();
        let stage = Self { dir: root.join(&name), zip: root.join(format!("{name}.zip")), _turn: None };
        std::fs::create_dir_all(&stage.dir).map_err(|e| e.to_string())?;
        if let Some(job) = jobs::current() {
            job.leaves(&stage.dir);
            job.leaves(&stage.zip);
        }
        Ok(stage)
    }

    pub(crate) async fn of_file(bytes: &[u8], name: &str) -> Result<Self, String> {
        Self::open(&format!("file:{}:{name}", content::hex(&Sha1::digest(bytes)))).await
    }

    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    pub(crate) fn zip(&self) -> &Path {
        &self.zip
    }

    pub(crate) async fn has(dest: &Path, sha1: &str) -> bool {
        let sum = haul::Sum::sha1(sha1);
        if !dest.is_file() {
            return false;
        }
        if sum == haul::Sum::Unknown {
            return true;
        }
        let dest = dest.to_path_buf();
        let fits = jobs::blocking(move || Ok(std::fs::read(&dest).is_ok_and(|b| sum.fits(&b)))).await;
        fits.unwrap_or(false)
    }

    pub(crate) fn settle(self, vid: &str, label: &str, icon: Option<String>) -> Result<(String, PathBuf), String> {
        let (row_id, game_dir) = instances::create_empty_copy(vid, label, icon)?;
        if let Err(e) = self.move_to(&game_dir) {
            let _ = instances::delete_row(row_id);
            return Err(e);
        }
        Ok((row_id, game_dir))
    }

    pub(crate) fn move_to(self, game_dir: &Path) -> Result<(), String> {
        let _ = std::fs::remove_dir(game_dir);
        if std::fs::rename(&self.dir, game_dir).is_err() {
            copy_tree(&self.dir, game_dir).map_err(|e| e.to_string())?;
            let _ = std::fs::remove_dir_all(&self.dir);
        }
        let _ = std::fs::remove_file(&self.zip);
        Ok(())
    }
}
