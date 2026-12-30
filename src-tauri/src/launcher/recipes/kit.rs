use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::look::{plain, Looks, Part};
use crate::launcher::banners::art::{Files, RECIPES};
use crate::launcher::banners::names::Names;
use crate::launcher::banners::versions::Source;

const DATA: &str = "data/minecraft/";
const SKINS: &str = "assets/minecraft/textures/";
const FIRST_PACK: u64 = 4;
const TYPES: [&str; 9] =
    ["crafting_shaped", "crafting_shapeless", "smelting", "blasting", "smoking", "campfire_cooking", "stonecutting", "smithing", "smithing_transform"];
const BODIES: [&str; 5] = ["entity/chest/", "entity/shulker/", "entity/bed/", "entity/copper_golem/", "entity/decorated_pot/"];
pub const BODY: [&str; 17] = [
    "entity/banner_base",
    "entity/banner/base",
    "entity/banner/banner_base",
    "entity/shield_base_nopattern",
    "entity/shield/shield_base_nopattern",
    "entity/conduit/base",
    "entity/skeleton/skeleton",
    "entity/skeleton/wither_skeleton",
    "entity/zombie/zombie",
    "entity/creeper/creeper",
    "entity/enderdragon/dragon",
    "entity/piglin/piglin",
    "entity/player/wide/steve",
    "entity/steve",
    "block/furnace_front_on",
    "block/blast_furnace_front_on",
    "block/smoker_front_on",
];
const STATIONS: [&str; 7] = ["crafting_table", "furnace", "blast_furnace", "smoker", "campfire", "stonecutter", "smithing_table"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub parts: Vec<Part>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Folders {
    pub recipe: String,
    pub advancement: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecipeKit {
    pub version: String,
    pub pack: [u64; 2],
    pub folders: Folders,
    pub things: Vec<Thing>,
    pub shapes: BTreeMap<String, Value>,
    pub pictures: BTreeMap<String, String>,
    pub groups: BTreeMap<String, Vec<String>>,
    pub recipes: BTreeMap<String, Value>,
    pub stations: BTreeMap<String, String>,
}

pub fn folder(files: &Files, new: &str, old: &str) -> String {
    let fresh = !files.under(&format!("{DATA}{new}/"), ".json").is_empty();
    if fresh { new } else { old }.into()
}

fn has_recipes(files: &Files) -> bool {
    RECIPES.iter().any(|name| files.has(name))
}

pub fn json(files: &Files, path: &str) -> Option<Value> {
    serde_json::from_slice(&files.bytes(path)?).ok()
}

pub fn pack(files: &Files) -> [u64; 2] {
    let about = json(files, "version.json").and_then(|v| v.get("pack_version").cloned()).unwrap_or_default();
    let number = |key: &str| about.get(key).and_then(Value::as_u64);
    let major = about.as_u64().or_else(|| number("data")).or_else(|| number("data_major"));
    [major.unwrap_or(FIRST_PACK), number("data_minor").unwrap_or(0)]
}

struct Groups<'a> {
    files: &'a Files,
    dir: String,
    known: RefCell<BTreeMap<String, Vec<String>>>,
    open: RefCell<BTreeSet<String>>,
}

impl Groups<'_> {
    fn of(&self, name: &str) -> Vec<String> {
        if let Some(ready) = self.known.borrow().get(name) {
            return ready.clone();
        }
        if !self.open.borrow_mut().insert(name.to_owned()) {
            return Vec::new();
        }
        let about = json(self.files, &format!("{}{name}.json", self.dir)).unwrap_or_default();
        let mut ids: Vec<String> = Vec::new();
        for value in about.get("values").and_then(Value::as_array).into_iter().flatten() {
            let Some(text) = value.as_str().or_else(|| value.get("id")?.as_str()) else { continue };
            let found = match text.strip_prefix('#') {
                Some(link) => self.of(plain(link)),
                None => vec![plain(text).to_owned()],
            };
            for id in found {
                if !ids.contains(&id) {
                    ids.push(id);
                }
            }
        }
        self.known.borrow_mut().insert(name.to_owned(), ids.clone());
        ids
    }
}

pub fn groups(files: &Files) -> BTreeMap<String, Vec<String>> {
    let dir = format!("{DATA}tags/{}/", folder(files, "tags/item", "tags/items").trim_start_matches("tags/"));
    let names: Vec<String> = files.under(&dir, ".json").into_iter().map(str::to_owned).collect();
    let all = Groups { files, dir, known: RefCell::default(), open: RefCell::default() };
    names.into_iter().map(|n| (n.clone(), all.of(&n))).filter(|(_, ids)| !ids.is_empty()).collect()
}

fn recipes(files: &Files, dir: &str) -> BTreeMap<String, Value> {
    let root = format!("{DATA}{dir}/");
    files
        .under(&root, ".json")
        .into_iter()
        .filter_map(|id| Some((id.to_owned(), json(files, &format!("{root}{id}.json"))?)))
        .filter(|(_, r)| r.get("type").and_then(Value::as_str).is_some_and(|t| TYPES.contains(&plain(t))))
        .collect()
}

fn things(files: &Files, names: &Names, looks: &Looks) -> Vec<Thing> {
    let fresh = files.under("assets/minecraft/items/", ".json");
    let ids = if fresh.is_empty() { files.under("assets/minecraft/models/item/", ".json") } else { fresh };
    let mut found: Vec<Thing> = ids
        .into_iter()
        .filter(|id| *id != "air" && !id.contains('/'))
        .filter_map(|id| {
            Some(Thing {
                id: id.into(),
                name: names.first(&[format!("item.minecraft.{id}"), format!("block.minecraft.{id}")])?,
                parts: looks.of(id),
            })
        })
        .collect();
    found.sort_by_cached_key(|t| (t.name.to_lowercase(), t.id.clone()));
    found
}

pub fn read(root: &Path, source: &Source, language: &str) -> Result<RecipeKit, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    if !has_recipes(&files) {
        return Err("В этой версии рецепты поменять нельзя".into());
    }
    let names = Names::read(root, source.asset_index.as_deref(), language, |name| files.bytes(name));
    let looks = Looks::new(&files);
    let folders = Folders { recipe: folder(&files, "recipe", "recipes"), advancement: folder(&files, "advancement", "advancements") };
    let things = things(&files, &names, &looks);
    let mut wanted = looks.pictures.take();
    wanted.extend(BODY.iter().map(|b| (*b).to_owned()));
    for dir in BODIES {
        wanted.extend(files.under(&format!("{SKINS}{dir}"), ".png").into_iter().map(|n| format!("{dir}{n}")));
    }
    Ok(RecipeKit {
        version: source.game.clone(),
        pack: pack(&files),
        recipes: recipes(&files, &folders.recipe),
        folders,
        shapes: looks.shapes.take(),
        pictures: wanted.into_iter().filter_map(|n| files.picture(&format!("{SKINS}{n}.png")).map(|p| (n, p))).collect(),
        groups: groups(&files),
        stations: STATIONS.iter().filter_map(|id| Some(((*id).to_owned(), names.one(&format!("block.minecraft.{id}"))?))).collect(),
        things,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;
    use serde_json::json;

    fn kit(test: &str, files: &[(&str, &[u8])]) -> Result<RecipeKit, String> {
        let root = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let jar = root.join("v.jar");
        write_jar(&jar, files);
        read(&root, &Source::bare("v", &jar), "en")
    }

    #[test]
    fn old_version_reads_models_groups_and_recipes() {
        let kit = kit(
            "recipes-old",
            &[
                ("version.json", br#"{"pack_version":6}"#),
                ("assets/minecraft/lang/en_us.json", br#"{"item.minecraft.stick":"Stick","block.minecraft.oak_planks":"Oak Planks","block.minecraft.chest":"Chest"}"#),
                ("assets/minecraft/models/item/stick.json", br#"{"parent":"item/generated","textures":{"layer0":"item/stick"}}"#),
                ("assets/minecraft/models/item/generated.json", br#"{"parent":"builtin/generated"}"#),
                ("assets/minecraft/models/item/oak_planks.json", br#"{"parent":"block/oak_planks"}"#),
                ("assets/minecraft/models/item/chest.json", br#"{"parent":"builtin/entity","display":{"gui":{"scale":[1,1,1]}}}"#),
                ("assets/minecraft/models/item/bow_pulling_0.json", b"{}"),
                ("assets/minecraft/models/block/oak_planks.json", br##"{"parent":"minecraft:block/cube","textures":{"all":"minecraft:block/oak_planks","up":"#all"}}"##),
                ("assets/minecraft/models/block/cube.json", br##"{"elements":[{"from":[0,0,0],"to":[16,16,16],"faces":{"up":{"texture":"#up"}}}],"display":{"gui":{"rotation":[30,225,0]}}}"##),
                ("assets/minecraft/textures/item/stick.png", b"png"),
                ("assets/minecraft/textures/block/oak_planks.png", b"png"),
                ("assets/minecraft/textures/entity/chest/normal.png", b"png"),
                ("data/minecraft/recipes/crafting_table.json", br#"{"type":"minecraft:crafting_shaped"}"#),
                ("data/minecraft/recipes/dye.json", br#"{"type":"minecraft:crafting_special_armordye"}"#),
                ("data/minecraft/tags/items/wood.json", br##"{"values":["#minecraft:planks","minecraft:stick",{"id":"minecraft:gone","required":false}]}"##),
                ("data/minecraft/tags/items/planks.json", br##"{"values":["minecraft:oak_planks","#minecraft:wood"]}"##),
            ],
        )
        .unwrap();
        assert_eq!((kit.pack, kit.folders.recipe.as_str(), kit.folders.advancement.as_str()), ([6, 0], "recipes", "advancements"));
        assert_eq!(kit.things.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["chest", "oak_planks", "stick"]);
        assert_eq!(kit.things[2].parts, [Part::Flat { layers: vec!["item/stick".into()], tints: vec![] }]);
        let Part::Solid { shape, skins, gui, .. } = &kit.things[1].parts[0] else { panic!("блок без объёма") };
        assert_eq!((shape.as_str(), skins["up"].as_str(), &gui["rotation"]), ("block/cube", "block/oak_planks", &json!([30, 225, 0])));
        assert!(matches!(&kit.things[0].parts[0], Part::Special { gui, .. } if gui["scale"][0] == 1));
        assert!(kit.pictures.contains_key("entity/chest/normal") && kit.pictures.contains_key("block/oak_planks"));
        assert_eq!(kit.recipes.keys().collect::<Vec<_>>(), ["crafting_table"]);
        assert_eq!(kit.groups["wood"], ["oak_planks", "stick", "gone"]);
    }

    #[test]
    fn fresh_version_follows_item_descriptions() {
        let clock = br#"{"model":{"type":"minecraft:select","property":"minecraft:context_dimension","cases":[{"when":"minecraft:overworld","model":{"type":"range_dispatch","entries":[{"threshold":0.0,"model":{"type":"model","model":"item/clock_00"}}]}}],"fallback":{"type":"model","model":"item/none"}}}"#;
        let spear = br#"{"model":{"type":"select","property":"display_context","cases":[{"when":["gui","ground"],"model":{"type":"model","model":"item/spear","tints":[{"type":"constant","value":5}]}}],"fallback":{"type":"model","model":"item/none"}}}"#;
        let chest = br#"{"model":{"type":"special","base":"item/chest","model":{"type":"chest","texture":"normal"}}}"#;
        let kit = kit(
            "recipes-fresh",
            &[
                ("version.json", br#"{"pack_version":{"data_major":101,"data_minor":1}}"#),
                ("assets/minecraft/lang/en_us.json", br#"{"item.minecraft.clock":"Clock","item.minecraft.spear":"Spear","block.minecraft.chest":"Chest","block.minecraft.air":"Air"}"#),
                ("assets/minecraft/items/clock.json", clock),
                ("assets/minecraft/items/spear.json", spear),
                ("assets/minecraft/items/chest.json", chest),
                ("assets/minecraft/items/air.json", b"{}"),
                ("assets/minecraft/models/item/chest.json", br#"{"display":{"gui":{"scale":[0.6,0.6,0.6]}}}"#),
                ("assets/minecraft/models/item/clock_00.json", br#"{"parent":"builtin/generated","textures":{"layer0":"minecraft:item/clock_00"}}"#),
                ("assets/minecraft/models/item/spear.json", br#"{"parent":"builtin/generated","textures":{"layer0":{"sprite":"item/spear"}}}"#),
                ("data/minecraft/recipe/crafting_table.json", br#"{"type":"crafting_shaped"}"#),
                ("data/minecraft/advancement/a.json", b"{}"),
            ],
        )
        .unwrap();
        assert_eq!((kit.pack, kit.folders.recipe.as_str(), kit.folders.advancement.as_str()), ([101, 1], "recipe", "advancement"));
        assert_eq!(kit.things.len(), 3);
        assert_eq!(kit.things[1].parts, [Part::Flat { layers: vec!["item/clock_00".into()], tints: vec![] }]);
        assert_eq!(kit.things[2].parts, [Part::Flat { layers: vec!["item/spear".into()], tints: vec![json!({"type":"constant","value":5})] }]);
        assert!(matches!(&kit.things[0].parts[0], Part::Special { about, gui } if about["texture"] == "normal" && gui["scale"][0] == 0.6));
    }

    #[test]
    fn version_without_recipe_files_is_refused() {
        assert!(kit("recipes-none", &[("assets/minecraft/lang/en_us.json", b"{}")]).is_err());
    }

    #[test]
    #[ignore]
    fn real_versions() {
        let jars = std::env::var("BM_JARS").unwrap();
        let out = std::path::PathBuf::from(std::env::var("BM_KITS").unwrap());
        let root = std::path::PathBuf::from(std::env::var("BM_ROOT").unwrap_or_default());
        for (game, jar) in serde_json::from_str::<BTreeMap<String, String>>(&std::fs::read_to_string(jars).unwrap()).unwrap() {
            let source = crate::launcher::banners::versions::find(&root, &game).unwrap_or_else(|| Source::bare(&game, Path::new(&jar)));
            let start = std::time::Instant::now();
            let kit = read(&root, &source, "ru").unwrap();
            let text = serde_json::to_vec(&kit).unwrap();
            let blank: Vec<&str> = kit.things.iter().filter(|t| t.parts.is_empty()).map(|t| t.id.as_str()).collect();
            println!(
                "{game} {} мс, {} КБ, вещей {}, пустых {blank:?}, форм {}, картинок {}, групп {}, рецептов {}, пак {:?}, станки {}",
                start.elapsed().as_millis(),
                text.len() / 1024,
                kit.things.len(),
                kit.shapes.len(),
                kit.pictures.len(),
                kit.groups.len(),
                kit.recipes.len(),
                kit.pack,
                kit.stations.len()
            );
            std::fs::write(out.join(format!("{game}.json")), text).unwrap();
        }
    }
}
