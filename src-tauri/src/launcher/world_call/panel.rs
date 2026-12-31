use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::host::Phase;

const STATE: &str = "state.json";
const NEAR: &str = "near.json";
const ASK: &str = "ask.json";
const ASK_LIMIT: u64 = 4096;

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Knock {
    pub id: String,
    pub nick: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct State {
    pub phase: Phase,
    pub copies: u64,
    pub here: usize,
    pub knock: Option<Knock>,
}

#[derive(Serialize)]
struct Near {
    beat: u64,
}

#[derive(Serialize)]
struct Beating<'a> {
    beat: u64,
    #[serde(flatten)]
    state: &'a State,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "do", rename_all = "lowercase")]
pub enum Ask {
    Hello,
    Copy,
    Yes { id: String },
    No { id: String },
}

pub struct Panel(PathBuf);

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn say_near(game_dir: &Path) -> std::io::Result<()> {
    let folder = game_dir.join(".blau").join("friends");
    std::fs::create_dir_all(&folder)?;
    let fresh = folder.join("near.json.tmp");
    std::fs::write(&fresh, serde_json::to_vec(&Near { beat: now() })?)?;
    std::fs::rename(fresh, folder.join(NEAR))
}

impl Panel {
    pub fn new(game_dir: &Path) -> Self {
        let panel = Self(game_dir.join(".blau").join("friends"));
        let _ = std::fs::remove_file(panel.0.join(ASK));
        panel
    }

    pub fn show(&self, state: &State) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.0)?;
        let fresh = self.0.join("state.json.tmp");
        std::fs::write(&fresh, serde_json::to_vec(&Beating { beat: now(), state })?)?;
        std::fs::rename(fresh, self.0.join(STATE))
    }

    pub fn asked(&self) -> Option<Ask> {
        let path = self.0.join(ASK);
        let size = std::fs::metadata(&path).ok()?.len();
        let body = if size <= ASK_LIMIT { std::fs::read(&path).ok() } else { None };
        let _ = std::fs::remove_file(&path);
        serde_json::from_slice(&body?).ok()
    }

    pub fn hide(&self) {
        let _ = std::fs::remove_file(self.0.join(STATE));
        let _ = std::fs::remove_file(self.0.join(ASK));
    }
}
