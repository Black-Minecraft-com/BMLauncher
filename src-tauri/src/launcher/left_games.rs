use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};
use tauri::{AppHandle, Emitter};

use crate::launcher::{cosmetics, install_control, launcher_log, paths, play_stats, world_cloud, WindowKeeper};

const FILE: &str = "left-games.json";
const CHECK_EVERY: Duration = Duration::from_secs(3);
const CLOCK_SLIP: u64 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftGame {
    pub pid: u32,
    pub born: u64,
    pub row_id: String,
    pub version_id: String,
    pub game_dir: PathBuf,
    pub java: PathBuf,
    pub started: u64,
    pub count_time: bool,
}

impl LeftGame {
    fn alive(&self) -> bool {
        born(self.pid).is_some_and(|b| b.abs_diff(self.born) <= CLOCK_SLIP)
    }

    fn played(&self, ended: u64) -> u64 {
        if self.count_time {
            ended.saturating_sub(self.started)
        } else {
            0
        }
    }

    fn last_sign(&self) -> u64 {
        std::fs::metadata(self.game_dir.join("logs").join("latest.log"))
            .and_then(|m| m.modified())
            .map(seconds)
            .unwrap_or(self.started)
    }

    fn settle(&self, app: &AppHandle, ended: u64) {
        let played = self.played(ended);
        if played > 0 {
            play_stats::add_session(&self.row_id, played);
        }
        let _ = app.emit("play-stats-changed", &self.row_id);
        world_cloud::game_closed(app, &self.row_id, false);
    }
}

pub fn seconds(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn born(pid: u32) -> Option<u64> {
    let mut sys = System::new().ok()?;
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(ProcessesToUpdate::Some(&[pid]), true, ProcessRefreshKind::nothing());
    sys.process(pid).map(|p| p.start_time())
}

fn write(file: &Path, games: &[LeftGame]) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(games).map_err(|e| e.to_string())?;
    cosmetics::write_atomic(file, &text)
}

fn read(file: &Path) -> Vec<LeftGame> {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join(FILE))
}

pub fn remember(games: &[LeftGame]) -> Result<(), String> {
    write(&file()?, games)
}

pub fn meet_again(app: &AppHandle) {
    let Ok(file) = file() else { return };
    let games = read(&file);
    if games.is_empty() {
        return;
    }
    let (alive, gone): (Vec<_>, Vec<_>) = games.into_iter().partition(LeftGame::alive);
    for game in &alive {
        launcher_log::append_line(&format!("Игра «{}» (PID {}) ещё идёт с прошлого раза, сборка занята", game.row_id, game.pid));
        install_control::adopt(game);
        WindowKeeper::on_game_started();
    }
    crate::launcher::tray::games_changed(app);
    let app = app.clone();
    std::thread::spawn(move || {
        for game in &gone {
            game.settle(&app, game.last_sign());
        }
        let mut alive = alive;
        if !gone.is_empty() {
            let _ = write(&file, &alive);
        }
        while !alive.is_empty() {
            std::thread::sleep(CHECK_EVERY);
            let (still, over): (Vec<_>, Vec<_>) = alive.into_iter().partition(LeftGame::alive);
            alive = still;
            if over.is_empty() {
                continue;
            }
            let _ = write(&file, &alive);
            for game in over {
                launcher_log::append_line(&format!("Игра «{}» (PID {}) закрыта", game.row_id, game.pid));
                install_control::forget(game.pid);
                crate::launcher::tray::games_changed(&app);
                game.settle(&app, seconds(SystemTime::now()));
                WindowKeeper::on_game_finished(&app, false, false, false);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(pid: u32, born: u64) -> LeftGame {
        LeftGame {
            pid,
            born,
            row_id: "проба".into(),
            version_id: "1.21.1".into(),
            game_dir: PathBuf::from("нет такой папки"),
            java: PathBuf::from("java"),
            started: 100,
            count_time: true,
        }
    }

    #[test]
    fn knows_a_living_game_from_a_stranger_with_the_same_number() {
        let me = std::process::id();
        let born = born(me).unwrap();
        assert!(game(me, born).alive());
        assert!(!game(me, born - 60).alive());
        assert!(!game(u32::MAX - 7, born).alive());
    }

    #[test]
    fn time_is_counted_only_when_asked() {
        assert_eq!(game(1, 1).played(160), 60);
        assert_eq!(game(1, 1).played(40), 0);
        assert_eq!(LeftGame { count_time: false, ..game(1, 1) }.played(160), 0);
        assert_eq!(game(1, 1).played(game(1, 1).last_sign()), 0);
    }

    #[test]
    fn list_survives_the_disk() {
        let file = std::env::temp_dir().join(format!("bm-left-games-{}.json", std::process::id()));
        write(&file, &[game(5, 7)]).unwrap();
        assert_eq!(read(&file), vec![game(5, 7)]);
        std::fs::write(&file, "мусор").unwrap();
        assert!(read(&file).is_empty());
        let _ = std::fs::remove_file(file);
    }
}
