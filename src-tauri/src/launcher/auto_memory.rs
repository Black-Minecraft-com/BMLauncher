use std::path::Path;

use crate::launcher::commands::capped_memory;
use crate::launcher::cosmetics_mod::split_version;
use crate::launcher::launcher_log;
use crate::launcher::resource_load::{PackLoad, measure};

const GB: u32 = 1024;
const MODS_DIR: &str = "mods";

const MOD_NEEDS: [(usize, u32); 4] = [(200, 10 * GB), (100, 8 * GB), (30, 6 * GB), (1, 4 * GB)];
const RESOLUTION_EXTRA: [(u64, u32); 5] = [(2048, 16 * GB), (1024, 12 * GB), (512, 6 * GB), (256, 3 * GB), (128, GB)];
const BLIND_SIZE_EXTRA: [(u64, u32); 3] = [(2048, 6 * GB), (800, 3 * GB), (300, GB)];

fn number_after(text: &str, prefix: &str) -> Option<u32> {
    let rest = text.strip_prefix(prefix)?;
    let end = rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(rest.len());
    rest[..end].parse().ok()
}

fn is_ancient(game: &str) -> bool {
    ["rd", "c", "in", "inf", "a", "b"]
        .iter()
        .any(|p| game.strip_prefix(p).is_some_and(|rest| rest.starts_with(|c: char| c == '-' || c.is_ascii_digit())))
}

fn snapshot_year(game: &str) -> Option<u32> {
    let (year, week) = game.split_once('w')?;
    let two = |s: &str| s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit());
    (two(year) && two(week.get(..2)?)).then(|| year.parse().ok())?
}

fn version_mb(game: &str) -> u32 {
    if is_ancient(game) {
        return 2 * GB;
    }
    if let Some(year) = snapshot_year(game) {
        return match year {
            ..17 => 2 * GB,
            17..24 => 3 * GB,
            _ => 4 * GB,
        };
    }
    match number_after(game, "1.") {
        Some(..=12) => 2 * GB,
        Some(13..=20) => 3 * GB,
        _ => 4 * GB,
    }
}

fn step<N: PartialOrd + Copy>(table: &[(N, u32)], value: N) -> u32 {
    table.iter().find(|(from, _)| value >= *from).map_or(0, |(_, mb)| *mb)
}

fn wanted_mb(game: &str, mods: usize, packs: &PackLoad) -> u32 {
    let heavier = step(&RESOLUTION_EXTRA, u64::from(packs.resolution)).max(step(&BLIND_SIZE_EXTRA, packs.blind_size_mb));
    version_mb(game).max(step(&MOD_NEEDS, mods)) + heavier
}

fn count_mods(game_dir: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(game_dir.join(MODS_DIR)) else { return 0 };
    entries.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".jar")).count()
}

pub fn pick(version_id: &str, game_dir: &Path) -> Option<u32> {
    let (game, mods) = match split_version(version_id) {
        Some((game, _)) => (game, count_mods(game_dir)),
        None => (version_id, 0),
    };
    let packs = measure(game_dir);
    let mb = capped_memory(Some(wanted_mb(game, mods, &packs)));
    launcher_log::append_line(&format!("Память: автоматически {} МБ (версия {game}, модов {mods}, {packs:?})", mb.unwrap_or(0)));
    mb
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gb(game: &str, mods: usize, resolution: u32, blind_size_mb: u64) -> u32 {
        wanted_mb(game, mods, &PackLoad { resolution, blind_size_mb }) / GB
    }

    #[test]
    fn matches_what_pixel_recommends() {
        let plain = |game| gb(game, 0, 0, 0);
        for (game, want) in [("1.12.2", 2), ("b1.7.3", 2), ("inf-20100618", 2), ("13w41a", 2), ("1.16.5", 3), ("20w14infinite", 3), ("1.20.1", 3), ("1.21.4", 4), ("24w14a", 4), ("26.3", 4), ("26.3-snapshot-1", 4)] {
            assert_eq!(plain(game), want, "{game}");
        }
        assert_eq!([1, 30, 100, 250].map(|mods| gb("1.20.1", mods, 0, 0)), [4, 6, 8, 10]);
        assert_eq!([16, 128, 256, 512, 1024, 4096].map(|r| gb("26.3", 0, r, 0)), [4, 5, 7, 10, 16, 20]);
        assert_eq!(gb("26.3", 0, 0, 900), 7);
    }
}
