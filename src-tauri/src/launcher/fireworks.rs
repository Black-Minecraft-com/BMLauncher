use std::collections::BTreeMap;

use serde::Serialize;

use super::banners::art::{Files, Format};
use super::banners::names::Names;
use super::banners::{aside, game_root, shelf, versions};

const SHELF: &str = "fireworks.json";

const DYES: [(&str, &str, &str, &str); 16] = [
    ("white", "white", "bone_meal", "white"),
    ("orange", "orange", "orange_dye", "orange"),
    ("magenta", "magenta", "magenta_dye", "magenta"),
    ("light_blue", "lightBlue", "light_blue_dye", "light_blue"),
    ("yellow", "yellow", "dandelion_yellow", "yellow"),
    ("lime", "lime", "lime_dye", "lime"),
    ("pink", "pink", "pink_dye", "pink"),
    ("gray", "gray", "gray_dye", "gray"),
    ("light_gray", "silver", "light_gray_dye", "silver"),
    ("cyan", "cyan", "cyan_dye", "cyan"),
    ("purple", "purple", "purple_dye", "purple"),
    ("blue", "blue", "lapis_lazuli", "blue"),
    ("brown", "brown", "cocoa_beans", "brown"),
    ("green", "green", "cactus_green", "green"),
    ("red", "red", "rose_red", "red"),
    ("black", "black", "ink_sac", "black"),
];

const THINGS: [(&str, &str, &str); 9] = [
    ("firework_rocket", "item.fireworks.name", "fireworks"),
    ("paper", "item.paper.name", "paper"),
    ("gunpowder", "item.sulphur.name", "gunpowder"),
    ("diamond", "item.diamond.name", "diamond"),
    ("glowstone_dust", "item.yellowDust.name", "glowstone_dust"),
    ("fire_charge", "item.fireball.name", "fireball"),
    ("gold_nugget", "item.goldNugget.name", "gold_nugget"),
    ("feather", "item.feather.name", "feather"),
    ("creeper_head", "item.skull.creeper.name", "skull_creeper"),
];

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Thing {
    pub name: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct FireworkKit {
    pub version: String,
    pub format: Format,
    pub dyes: BTreeMap<String, Thing>,
    pub things: BTreeMap<String, Thing>,
}

fn picture(files: &Files, names: &[&str]) -> Option<String> {
    names.iter().find_map(|name| {
        ["item", "items"].iter().find_map(|folder| files.picture(&format!("assets/minecraft/textures/{folder}/{name}.png")))
    })
}

fn read(files: &Files, names: &Names, version: &str) -> FireworkKit {
    let dyes = DYES
        .iter()
        .map(|(id, ancient, middle, drawn)| {
            let own = format!("{id}_dye");
            let thing = Thing {
                name: names.first(&[format!("item.minecraft.{own}"), format!("item.minecraft.{middle}"), format!("item.dyePowder.{ancient}.name")]),
                icon: picture(files, &[&own, middle, &format!("dye_powder_{drawn}")]),
            };
            (id.to_string(), thing)
        })
        .collect();
    let things = THINGS
        .iter()
        .map(|(id, ancient, drawn)| {
            let thing = Thing {
                name: names.first(&[format!("item.minecraft.{id}"), format!("block.minecraft.{id}"), ancient.to_string()]),
                icon: picture(files, &[id, drawn]),
            };
            (id.to_string(), thing)
        })
        .collect();
    FireworkKit { version: version.into(), format: files.format(), dyes, things }
}

#[tauri::command]
pub async fn fireworks_kit(version: String, language: String) -> Result<FireworkKit, String> {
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
pub async fn fireworks_shelf() -> Result<serde_json::Value, String> {
    aside(|| shelf::load(&shelf::path(SHELF)?)).await
}

#[tauri::command]
pub async fn fireworks_shelf_save(shelf: serde_json::Value) -> Result<(), String> {
    aside(move || shelf::save(&shelf::path(SHELF)?, &shelf)).await
}

#[cfg(test)]
mod tests {
    use super::super::banners::art::tests::write_jar;
    use super::*;

    fn kit(test: &str, files: &[(&str, &[u8])]) -> FireworkKit {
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
    fn new_and_old_names_lead_to_the_same_things() {
        let new = kit("fireworks-new", &[
            ("assets/minecraft/lang/en_us.json", br#"{"item.minecraft.red_dye":"Red Dye","item.minecraft.gunpowder":"Gunpowder","block.minecraft.creeper_head":"Creeper Head"}"#),
            ("assets/minecraft/textures/item/red_dye.png", b"red"),
        ]);
        assert_eq!(new.dyes["red"].name.as_deref(), Some("Red Dye"));
        assert!(new.dyes["red"].icon.is_some());
        assert_eq!(new.things["creeper_head"], Thing { name: Some("Creeper Head".into()), icon: None });
        let old = kit("fireworks-old", &[
            ("assets/minecraft/lang/en_us.lang", b"item.dyePowder.silver.name=Light Gray Dye\nitem.sulphur.name=Gunpowder\n"),
            ("assets/minecraft/textures/items/dye_powder_silver.png", b"gray"),
            ("assets/minecraft/textures/items/fireball.png", b"fire"),
        ]);
        assert_eq!(old.dyes["light_gray"].name.as_deref(), Some("Light Gray Dye"));
        assert!(old.dyes["light_gray"].icon.is_some());
        assert_eq!(old.things["gunpowder"].name.as_deref(), Some("Gunpowder"));
        assert!(old.things["fire_charge"].icon.is_some());
        assert_eq!(old.dyes.len(), 16);
    }

    #[test]
    #[ignore]
    fn kits_of_installed_versions() {
        let root = game_root().unwrap();
        for version in versions::list(&root) {
            let source = versions::find(&root, &version.id).unwrap();
            let files = Files::new(&source.jar).unwrap();
            let names = Names::read(&root, source.asset_index.as_deref(), "ru", |name| files.bytes(name));
            let kit = read(&files, &names, &source.game);
            let lost: Vec<_> = kit.dyes.iter().chain(&kit.things).filter(|(_, t)| t.name.is_none() || t.icon.is_none()).map(|(id, _)| id).collect();
            println!("{} {:?} {:?} {:?}", kit.version, kit.format, kit.dyes["red"].name, lost);
        }
    }
}
