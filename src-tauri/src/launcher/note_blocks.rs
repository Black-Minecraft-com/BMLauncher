use std::collections::BTreeMap;
use std::path::Path;

use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Serialize;
use serde_json::Value;

use super::banners::art::Files;
use super::banners::names::asset;
use super::banners::{aside, game_root, versions};
use super::datapack::{self, Pages, SONGS};
use super::recipes::kit::{folder, json, pack};
use super::recipes::WorldRecipes;
use super::{install_control, instance_lock, instances, jobs, launcher_log, pictures};

const WHAT: &str = "Мелодия в мир";
const SOUNDS: &str = "minecraft/sounds.json";
const EVENT: &str = "block.note_block.";
const MOST: usize = 256 * 1024;
const NAMES: [&str; 16] = [
    "harp", "flute", "bell", "guitar", "bass", "chime", "xylophone", "iron_xylophone", "cow_bell", "didgeridoo", "bit", "banjo", "pling", "basedrum", "snare", "hat",
];

#[derive(Debug, Clone, Serialize)]
pub struct SongKit {
    pub version: String,
    pub data: Option<u64>,
    pub pack: [u64; 2],
    pub folder: &'static str,
}

fn file_of(sounds: &Value, name: &str) -> Option<String> {
    let first = sounds.get(format!("{EVENT}{name}"))?.get("sounds")?.get(0)?;
    let path = first.as_str().or_else(|| first.get("name")?.as_str())?;
    Some(format!("minecraft/sounds/{}.ogg", path.trim_start_matches("minecraft:")))
}

fn sounds_in(root: &Path, index: &str) -> Option<BTreeMap<String, String>> {
    let (_, bytes) = asset(root, index, &[SOUNDS])?;
    let sounds: Value = serde_json::from_slice(&bytes).ok()?;
    let found = NAMES.iter().filter_map(|name| {
        let (_, ogg) = asset(root, index, &[&file_of(&sounds, name)?])?;
        (ogg.len() <= MOST && ogg.starts_with(b"OggS")).then(|| ((*name).to_owned(), STANDARD.encode(ogg)))
    });
    Some(found.collect::<BTreeMap<_, _>>()).filter(|all| all.len() == NAMES.len())
}

fn sounds(root: &Path) -> Option<BTreeMap<String, String>> {
    let entries = std::fs::read_dir(root.join("assets").join("indexes")).ok()?;
    let mut indexes: Vec<_> = entries
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path().file_name()?.to_str()?.strip_suffix(".json")?.to_owned())))
        .collect();
    indexes.sort();
    indexes.iter().rev().find_map(|(_, index)| sounds_in(root, index))
}

#[tauri::command]
pub async fn songs_sounds() -> Result<Option<BTreeMap<String, String>>, String> {
    aside(|| Ok(sounds(&game_root()?))).await
}

#[tauri::command]
pub async fn songs_kit(version: String) -> Result<SongKit, String> {
    aside(move || {
        let source = versions::find(&game_root()?, &version).ok_or("Версия не установлена")?;
        let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
        let fresh = folder(&files, "recipe", "recipes") == "recipe";
        Ok(SongKit {
            version: source.game,
            data: json(&files, "version.json").and_then(|v| v.get("world_version")?.as_u64()),
            pack: pack(&files),
            folder: if fresh { "function" } else { "functions" },
        })
    })
    .await
}

#[tauri::command]
pub async fn songs_world(row_id: String, world: String) -> Result<WorldRecipes, String> {
    aside(move || {
        let (_, game_dir) = instances::resolve_launch_target(row_id.trim())?;
        let shelf = datapack::Shelf::new(&SONGS, &game_dir, &world)?;
        Ok(WorldRecipes { book: shelf.book()?, open: shelf.open() })
    })
    .await
}

#[tauri::command]
pub async fn songs_world_put(row_id: String, world: String, pages: Pages) -> Result<(), String> {
    aside(move || {
        let row_id = row_id.trim();
        install_control::row_idle(row_id, WHAT)?;
        jobs::row_free(row_id)?;
        instance_lock::guard(row_id)?;
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        datapack::Shelf::new(&SONGS, &game_dir, &world)?.put(&pages)?;
        launcher_log::append_line(&format!("Мелодии в мире «{}» сборки {row_id}: файлов {}", world.trim(), pages.len()));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn songs_file(name: String, pages: Pages) -> Result<String, String> {
    aside(move || pictures::keep_file(&datapack::zipped(&SONGS, &pages)?, dirs::download_dir(), "song", &name, "zip")).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_block_sounds_come_from_the_newest_full_index() {
        let root = std::env::temp_dir().join("bm-launcher-tests").join("note-block-sounds");
        let _ = std::fs::remove_dir_all(&root);
        let assets = root.join("assets");
        std::fs::create_dir_all(assets.join("indexes")).unwrap();
        let keep = |hash: &str, bytes: &[u8]| {
            std::fs::create_dir_all(assets.join("objects").join(&hash[..2])).unwrap();
            std::fs::write(assets.join("objects").join(&hash[..2]).join(hash), bytes).unwrap();
        };
        let list: Vec<String> = NAMES
            .iter()
            .enumerate()
            .map(|(i, n)| if i % 2 == 0 { format!(r#""{EVENT}{n}":{{"sounds":["note/{n}"]}}"#) } else { format!(r#""{EVENT}{n}":{{"sounds":[{{"name":"minecraft:note/{n}"}}]}}"#) })
            .collect();
        keep("aa01", format!("{{{}}}", list.join(",")).as_bytes());
        keep("bb01", b"OggS sound");
        let sounds_file = |n: &str| format!(r#""minecraft/sounds/note/{n}.ogg":{{"hash":"bb01"}}"#);
        let full: Vec<String> = NAMES.iter().map(|n| sounds_file(n)).collect();
        let index = |files: &[String]| format!(r#"{{"objects":{{"{SOUNDS}":{{"hash":"aa01"}},{}}}}}"#, files.join(","));
        std::fs::write(assets.join("indexes/17.json"), index(&full)).unwrap();
        std::fs::write(assets.join("indexes/30.json"), index(&full[..3])).unwrap();
        assert!(sounds_in(&root, "30").is_none(), "недокачанная версия не подходит");
        let found = sounds(&root).unwrap();
        assert_eq!(found.len(), NAMES.len());
        assert_eq!(STANDARD.decode(&found["bell"]).unwrap(), b"OggS sound");
        let _ = std::fs::remove_dir_all(&root);
    }
}
