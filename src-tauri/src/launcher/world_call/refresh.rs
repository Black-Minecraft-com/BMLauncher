use std::collections::HashSet;
use std::path::{Path, PathBuf};

use rand::RngCore;
use serde::Serialize;
use sha1::{Digest, Sha1};

use crate::launcher::content;
use crate::launcher::crash_doctor::jar_mod_ids;
use crate::launcher::launcher_log;

use super::recipe::{local_mods, Recipe, RecipeMod};

const ORIGIN: &str = "world-origin";
const INCOMING: &str = "friend-incoming";

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Changes {
    pub add: usize,
    pub remove: usize,
}

pub fn origin_of(game_dir: &Path, row_id: &str) -> Option<String> {
    let path = game_dir.join(".blau").join(ORIGIN);
    let known = std::fs::read_to_string(&path).ok().filter(|t| t.len() == 32 && t.bytes().all(|b| b.is_ascii_hexdigit()));
    let seed = match known {
        Some(seed) => seed,
        None => {
            let mut fresh = [0u8; 16];
            rand::rngs::OsRng.fill_bytes(&mut fresh);
            let seed = content::hex(&fresh);
            std::fs::create_dir_all(path.parent()?).ok()?;
            std::fs::write(&path, &seed).ok()?;
            seed
        }
    };
    Some(content::hex(&Sha1::digest(format!("{seed}|{row_id}").as_bytes())))
}

fn same(a: &str, b: &str) -> bool {
    a.eq_ignore_ascii_case(b)
}

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub bring: Vec<RecipeMod>,
    pub drop: Vec<RecipeMod>,
    pub ours: Vec<RecipeMod>,
}

impl Plan {
    pub fn make(game_dir: &Path, old: &[RecipeMod], recipe: &Recipe) -> Result<Self, String> {
        let here = local_mods(&game_dir.join("mods"))?;
        let lies = |sha1: &str| here.iter().any(|m| same(&m.sha1, sha1));
        let needed = |sha1: &str| recipe.mods.iter().any(|m| same(&m.sha1, sha1)) || recipe.gifts.iter().any(|g| same(&g.sha1, sha1));
        let bring: Vec<RecipeMod> = recipe.mods.iter().filter(|m| !lies(&m.sha1)).cloned().collect();
        let drop = old.iter().filter(|m| !needed(&m.sha1) && here.iter().any(|h| h.file == m.file && same(&h.sha1, &m.sha1))).cloned().collect();
        let ours = recipe.mods.iter().filter(|m| old.iter().chain(&bring).any(|o| same(&o.sha1, &m.sha1))).cloned().collect();
        Ok(Self { bring, drop, ours })
    }

    pub fn changes(&self) -> Changes {
        Changes { add: self.bring.len(), remove: self.drop.len() }
    }

    pub fn incoming(game_dir: &Path) -> PathBuf {
        game_dir.join(".blau").join(INCOMING)
    }

    pub fn staged(game_dir: &Path, m: &RecipeMod) -> PathBuf {
        Self::incoming(game_dir).join(format!("{}.jar", m.sha1.to_lowercase()))
    }

    pub fn apply(&self, game_dir: &Path, recipe: &Recipe) -> Result<(), String> {
        let mods = game_dir.join("mods");
        std::fs::create_dir_all(&mods).map_err(|e| e.to_string())?;
        if let Some(lost) = self.bring.iter().find(|m| !Self::staged(game_dir, m).is_file()) {
            return Err(format!("Мод {} не докачался", lost.file));
        }
        for m in &self.drop {
            std::fs::remove_file(mods.join(&m.file)).map_err(|e| format!("{}: {e}", m.file))?;
        }
        let ids = |path: &Path| jar_mod_ids(path).into_iter().map(|(id, _)| id);
        let fresh: HashSet<String> = self.bring.iter().flat_map(|m| ids(&Self::staged(game_dir, m))).collect();
        for m in local_mods(&mods)? {
            let path = mods.join(&m.file);
            let known = recipe.mods.iter().any(|r| same(&r.sha1, &m.sha1)) || recipe.gifts.iter().any(|g| same(&g.sha1, &m.sha1));
            let taken = self.bring.iter().any(|b| b.file.eq_ignore_ascii_case(&m.file));
            if taken || (!known && ids(&path).any(|id| fresh.contains(&id))) {
                set_aside(&path)?;
            }
        }
        for m in &self.bring {
            std::fs::rename(Self::staged(game_dir, m), mods.join(&m.file)).map_err(|e| format!("{}: {e}", m.file))?;
        }
        let _ = std::fs::remove_dir_all(Self::incoming(game_dir));
        Ok(())
    }
}

fn set_aside(path: &Path) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).ok_or("Странное имя файла у мода")?;
    let free = (0..1000)
        .map(|n| path.with_file_name(if n == 0 { format!("{name}.disabled") } else { format!("{name}.{n}.disabled") }))
        .find(|p| !p.exists())
        .ok_or("Не вышло отложить старый мод")?;
    launcher_log::append_line(&format!("Мир друга: мод {name} выключен, у друга другая версия"));
    std::fs::rename(path, free).map_err(|e| format!("{name}: {e}"))
}
