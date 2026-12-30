use std::collections::BTreeMap;

use serde::Serialize;

use super::banners::art::Files;
use super::banners::names::Names;
use super::banners::{aside, game_root, shelf, versions, BannerVersion};
use super::datapack::{self, Pages, BOSSES};
use super::recipes::kit::{folder, json, pack};
use super::recipes::WorldRecipes;
use super::{install_control, instance_lock, instances, jobs, launcher_log, pictures};

const SHELF: &str = "bosses.json";
const WHAT: &str = "Босс в мир";
const ALTAR: &str = "gold_block";
const SKINS: &str = "assets/minecraft/textures/entity/";

const MOBS: [(&str, &str, &str, &[&str]); 13] = [
    ("zombie", "zombie/zombie", "", &[]),
    ("skeleton", "skeleton/skeleton", "", &[]),
    ("wither_skeleton", "skeleton/wither_skeleton", "", &[]),
    ("piglin_brute", "piglin/piglin_brute", "", &[]),
    ("spider", "spider/spider", "", &["spider/spider_eyes", "spider_eyes"]),
    ("ravager", "illager/ravager", "", &[]),
    ("warden", "warden/warden", "", &["warden/warden_bioluminescent_layer"]),
    ("vindicator", "illager/vindicator", "", &[]),
    ("drowned", "zombie/drowned", "zombie/drowned_outer_layer", &[]),
    ("husk", "zombie/husk", "", &[]),
    ("frostbite", "zombie/frostbite", "zombie/frostbite_outer_layer", &[]),
    ("stray", "skeleton/stray", "skeleton/stray_overlay", &[]),
    ("bogged", "skeleton/bogged", "skeleton/bogged_overlay", &[]),
];

const LOOT: [&str; 28] = [
    "diamond",
    "emerald",
    "netherite_ingot",
    "gold_ingot",
    "iron_ingot",
    "golden_apple",
    "enchanted_golden_apple",
    "totem_of_undying",
    "nether_star",
    "elytra",
    "trident",
    "mace",
    "heavy_core",
    "experience_bottle",
    "ender_pearl",
    "blaze_rod",
    "echo_shard",
    "heart_of_the_sea",
    "shulker_shell",
    "saddle",
    "name_tag",
    "music_disc_pigstep",
    "cake",
    "cookie",
    "bone",
    "rotten_flesh",
    "gunpowder",
    "arrow",
];

#[derive(Debug, Clone, Serialize)]
pub struct Mob {
    pub name: String,
    pub skin: String,
    pub over: Option<String>,
    pub eyes: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Loot {
    pub id: String,
    pub name: String,
    pub icon: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Folders {
    pub function: &'static str,
    pub loot: &'static str,
}

#[derive(Debug, Clone, Serialize)]
pub struct BossKit {
    pub version: String,
    pub data: Option<u64>,
    pub pack: [u64; 2],
    pub folders: Folders,
    pub mobs: BTreeMap<String, Mob>,
    pub loot: Vec<Loot>,
    pub altar: Option<Loot>,
}

fn loot(files: &Files, names: &Names, id: &str) -> Option<Loot> {
    let drawn = if id == "enchanted_golden_apple" { "golden_apple" } else { id };
    let icon = ["item", "block"].iter().find_map(|kind| files.picture(&format!("assets/minecraft/textures/{kind}/{drawn}.png")))?;
    let name = names.first(&[format!("item.minecraft.{id}"), format!("block.minecraft.{id}")])?;
    Some(Loot { id: id.into(), name, icon })
}

fn read(files: &Files, names: &Names, version: &str) -> BossKit {
    let skin = |name: &str| (!name.is_empty()).then(|| files.picture(&format!("{SKINS}{name}.png"))).flatten();
    let mobs = MOBS.iter().filter_map(|(id, body, over, eyes)| {
        let name = names.one(&format!("entity.minecraft.{id}")).unwrap_or_else(|| (*id).into());
        Some(((*id).to_owned(), Mob { name, skin: skin(body)?, over: skin(over), eyes: eyes.iter().find_map(|e| skin(e)) }))
    });
    let fresh = folder(files, "recipe", "recipes") == "recipe";
    BossKit {
        version: version.into(),
        data: json(files, "version.json").and_then(|v| v.get("world_version")?.as_u64()),
        pack: pack(files),
        folders: if fresh { Folders { function: "function", loot: "loot_table" } } else { Folders { function: "functions", loot: "loot_tables" } },
        mobs: mobs.collect(),
        loot: LOOT.iter().filter_map(|id| loot(files, names, id)).collect(),
        altar: loot(files, names, ALTAR),
    }
}

#[tauri::command]
pub async fn bosses_versions() -> Result<Vec<BannerVersion>, String> {
    aside(|| Ok(versions::with_bosses(&game_root()?))).await
}

#[tauri::command]
pub async fn bosses_kit(version: String, language: String) -> Result<BossKit, String> {
    aside(move || {
        let root = game_root()?;
        let source = versions::find(&root, &version).ok_or("Версия не установлена")?;
        let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
        let names = Names::read(&root, source.asset_index.as_deref(), &language, |name| files.bytes(name));
        Ok(read(&files, &names, &source.game))
    })
    .await
}

#[tauri::command]
pub async fn bosses_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn bosses_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[tauri::command]
pub async fn bosses_world(row_id: String, world: String) -> Result<WorldRecipes, String> {
    aside(move || {
        let (_, game_dir) = instances::resolve_launch_target(row_id.trim())?;
        let shelf = datapack::Shelf::new(&BOSSES, &game_dir, &world)?;
        Ok(WorldRecipes { book: shelf.book()?, open: shelf.open() })
    })
    .await
}

#[tauri::command]
pub async fn bosses_world_put(row_id: String, world: String, pages: Pages) -> Result<(), String> {
    aside(move || {
        let row_id = row_id.trim();
        install_control::row_idle(row_id, WHAT)?;
        jobs::row_free(row_id)?;
        instance_lock::guard(row_id)?;
        let (_, game_dir) = instances::resolve_launch_target(row_id)?;
        datapack::Shelf::new(&BOSSES, &game_dir, &world)?.put(&pages)?;
        launcher_log::append_line(&format!("Боссы в мире «{}» сборки {row_id}: файлов {}", world.trim(), pages.len()));
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn bosses_file(name: String, pages: Pages) -> Result<String, String> {
    aside(move || pictures::keep_file(&datapack::zipped(&BOSSES, &pages)?, dirs::download_dir(), "boss", &name, "zip")).await
}

#[cfg(test)]
mod tests {
    use super::super::banners::art::tests::write_jar;
    use super::*;

    fn kit(test: &str, files: &[(&str, &[u8])]) -> BossKit {
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let jar = dir.join("v.jar");
        write_jar(&jar, files);
        let files = Files::new(&jar).unwrap();
        let names = Names::read(&dir, None, "en", |name| files.bytes(name));
        let kit = read(&files, &names, "v");
        drop(files);
        let _ = std::fs::remove_dir_all(&dir);
        kit
    }

    #[test]
    fn only_mobs_and_loot_of_this_version_are_offered() {
        let old = kit("bosses-old", &[
            ("version.json", br#"{"world_version":3465,"pack_version":{"resource":15,"data":15}}"#),
            ("data/minecraft/recipes/a.json", b"{}"),
            ("assets/minecraft/lang/en_us.json", br#"{"entity.minecraft.zombie":"Zombie","item.minecraft.diamond":"Diamond","block.minecraft.gold_block":"Block of Gold"}"#),
            ("assets/minecraft/textures/entity/zombie/zombie.png", b"z"),
            ("assets/minecraft/textures/entity/spider/spider.png", b"s"),
            ("assets/minecraft/textures/entity/spider_eyes.png", b"e"),
            ("assets/minecraft/textures/item/diamond.png", b"d"),
            ("assets/minecraft/textures/block/gold_block.png", b"g"),
        ]);
        assert_eq!(old.mobs.keys().collect::<Vec<_>>(), ["spider", "zombie"]);
        assert_eq!(old.mobs["zombie"].name, "Zombie");
        assert!(old.mobs["spider"].eyes.is_some());
        assert_eq!((old.data, old.pack, old.folders.function, old.folders.loot), (Some(3465), [15, 0], "functions", "loot_tables"));
        assert_eq!(old.loot.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["diamond"]);
        assert_eq!(old.altar.unwrap().name, "Block of Gold");
        let new = kit("bosses-new", &[("version.json", br#"{"world_version":5141,"pack_version":{"data_major":129,"data_minor":0}}"#), ("data/minecraft/recipe/a.json", b"{}")]);
        assert_eq!((new.pack, new.folders.function, new.folders.loot), ([129, 0], "function", "loot_table"));
    }
}
