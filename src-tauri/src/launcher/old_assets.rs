use std::path::{Component, Path, PathBuf};

use serde_json::Value;

fn flag(index: &Value, name: &str) -> bool {
    index.get(name).and_then(Value::as_bool).unwrap_or(false)
}

fn inside(root: &Path, key: &str) -> Option<PathBuf> {
    let rel = Path::new(key);
    let plain = rel.components().all(|part| matches!(part, Component::Normal(_)));
    (plain && !key.is_empty()).then(|| root.join(rel))
}

fn place(source: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut name = target.file_name().unwrap_or_default().to_os_string();
    name.push(".part");
    let part = target.with_file_name(name);
    std::fs::copy(source, &part)?;
    std::fs::rename(&part, target).inspect_err(|_| {
        let _ = std::fs::remove_file(&part);
    })
}

pub fn lay(assets: &Path, game_dir: &Path, index_id: &str) -> Result<Option<(PathBuf, u32)>, String> {
    let raw = std::fs::read_to_string(assets.join("indexes").join(format!("{index_id}.json"))).map_err(|e| e.to_string())?;
    let index: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let root = if flag(&index, "map_to_resources") {
        game_dir.join("resources")
    } else if flag(&index, "virtual") {
        assets.join("virtual").join(index_id)
    } else {
        return Ok(None);
    };
    let mut added = 0;
    for (key, meta) in index["objects"].as_object().into_iter().flatten() {
        let Some(hash) = meta["hash"].as_str().filter(|h| h.len() == 40 && h.is_ascii()) else {
            continue;
        };
        let source = assets.join("objects").join(&hash[..2]).join(hash);
        let Some(target) = inside(&root, key).filter(|target| !target.exists() && source.is_file()) else {
            continue;
        };
        place(&source, &target).map_err(|e| format!("{key}: {e}"))?;
        added += 1;
    }
    Ok(Some((root, added)))
}

pub fn point_to(argv: &mut [String], root: &str) {
    if let Some(at) = argv.iter().position(|arg| arg == "--assetsDir") {
        if let Some(value) = argv.get_mut(at + 1) {
            *value = root.to_string();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const HASH: &str = "bdf48ef6b5d0d23bbb02e17d04865216179f510a";

    fn stage(name: &str, flags: Value) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-old-assets-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("assets/indexes")).unwrap();
        std::fs::create_dir_all(dir.join("assets/objects/bd")).unwrap();
        std::fs::write(dir.join("assets/objects/bd").join(HASH), b"sound").unwrap();
        let mut index = flags;
        index["objects"] = json!({
            "icons/icon_16x16.png": { "hash": HASH, "size": 5 },
            "../evil.txt": { "hash": HASH, "size": 5 },
            "music/lost.ogg": { "hash": "0".repeat(40), "size": 5 },
        });
        std::fs::write(dir.join("assets/indexes/old.json"), index.to_string()).unwrap();
        dir
    }

    #[test]
    fn oldest_games_find_sounds_in_resources() {
        let dir = stage("resources", json!({ "map_to_resources": true }));
        let (assets, game) = (dir.join("assets"), dir.join("game"));
        assert_eq!(lay(&assets, &game, "old").unwrap(), Some((game.join("resources"), 1)));
        let icon = game.join("resources/icons/icon_16x16.png");
        assert_eq!(std::fs::read(&icon).unwrap(), b"sound");
        assert!(!game.join("evil.txt").exists());
        std::fs::write(&icon, b"own").unwrap();
        assert_eq!(lay(&assets, &game, "old").unwrap().unwrap().1, 0);
        assert_eq!(std::fs::read(&icon).unwrap(), b"own");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn middle_games_get_a_shared_folder_and_new_ones_nothing() {
        let dir = stage("virtual", json!({ "virtual": true }));
        let (assets, game) = (dir.join("assets"), dir.join("game"));
        assert_eq!(lay(&assets, &game, "old").unwrap(), Some((assets.join("virtual/old"), 1)));
        assert!(!game.exists());
        std::fs::remove_dir_all(dir).unwrap();
        let dir = stage("modern", json!({}));
        assert_eq!(lay(&dir.join("assets"), &dir.join("game"), "old").unwrap(), None);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn only_the_assets_folder_is_replaced() {
        let mut argv = ["java", "--gameDir", "g", "--assetsDir", "a", "--x"].map(String::from).to_vec();
        point_to(&mut argv, "C:/My games/resources");
        assert_eq!(argv, ["java", "--gameDir", "g", "--assetsDir", "C:/My games/resources", "--x"]);
    }

    #[test]
    #[ignore]
    fn real_assets_land_for_a_real_old_game() {
        let assets = PathBuf::from(std::env::var("BM_ASSETS").unwrap());
        let game = std::env::temp_dir().join(format!("bm-old-game-{}", std::process::id()));
        let (root, added) = lay(&assets, &game, "pre-1.6").unwrap().unwrap();
        println!("{added} файлов");
        for file in ["icons/icon_16x16.png", "icons/icon_32x32.png", "music/calm1.ogg"] {
            assert!(root.join(file).metadata().unwrap().len() > 0, "{file}");
        }
        assert_eq!(lay(&assets, &game, "pre-1.6").unwrap().unwrap().1, 0);
        std::fs::remove_dir_all(game).unwrap();
    }
}
