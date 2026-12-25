use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::Serialize;
use serde_json::Value;

use super::charms::{self, Charm, HATS};
use super::wear::{self, Suit, Trims};
use crate::launcher::banners::art::{Files, Format};
use crate::launcher::banners::names::Names;
use crate::launcher::banners::versions::Source;
use crate::launcher::recipes::kit::{json, BODY};
use crate::launcher::recipes::look::{Held, Looks, Part};

const SKINS: &str = "assets/minecraft/textures/";
const MATERIALS: [(&str, &str); 6] = [("wooden", "Wood"), ("stone", "Stone"), ("iron", "Iron"), ("golden", "Gold"), ("diamond", "Diamond"), ("leather", "Cloth")];
const KINDS: [(&str, &str); 9] = [
    ("sword", "sword"),
    ("pickaxe", "pickaxe"),
    ("axe", "hatchet"),
    ("shovel", "shovel"),
    ("hoe", "hoe"),
    ("helmet", "helmet"),
    ("chestplate", "chestplate"),
    ("leggings", "leggings"),
    ("boots", "boots"),
];
const HANDS: [&str; 16] = [
    "bow",
    "crossbow",
    "trident",
    "mace",
    "shield",
    "fishing_rod",
    "shears",
    "flint_and_steel",
    "brush",
    "carrot_on_a_stick",
    "warped_fungus_on_a_stick",
    "enchanted_book",
    "totem_of_undying",
    "spyglass",
    "stick",
    "torch",
];

#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Slot {
    Head,
    Chest,
    Legs,
    Feet,
    Hand,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub slot: Slot,
    pub parts: Vec<Part>,
    pub held: Option<Held>,
}

pub type Things = [Thing];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Shine {
    pub item: Option<String>,
    pub armor: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GearKit {
    pub version: String,
    pub format: Format,
    pub data: Option<u32>,
    pub things: Vec<Thing>,
    pub templates: Vec<Thing>,
    pub charms: Vec<Charm>,
    pub suits: BTreeMap<String, Suit>,
    pub trims: Trims,
    pub wings: Option<String>,
    pub shine: Shine,
    pub shapes: BTreeMap<String, Value>,
    pub pictures: BTreeMap<String, String>,
}

fn slot_of(id: &str) -> Option<Slot> {
    let is = |tail: &str| id.ends_with(tail);
    if is("_helmet") || is("_head") || HATS.contains(&id) {
        Some(Slot::Head)
    } else if is("_chestplate") || id == "elytra" {
        Some(Slot::Chest)
    } else if is("_leggings") {
        Some(Slot::Legs)
    } else if is("_boots") {
        Some(Slot::Feet)
    } else {
        let tool = ["_sword", "_pickaxe", "_axe", "_shovel", "_hoe", "_spear"].iter().any(|t| is(t));
        (tool || HANDS.contains(&id)).then_some(Slot::Hand)
    }
}

fn old_key(id: &str) -> String {
    let split = id.split_once('_').and_then(|(material, kind)| {
        let kind = KINDS.iter().find(|(k, _)| *k == kind)?.1;
        let armor = ["helmet", "chestplate", "leggings", "boots"].contains(&kind);
        let material = if material == "chainmail" { "Chain" } else { MATERIALS.iter().find(|(m, _)| *m == material)?.1 };
        (armor || material != "Cloth").then(|| format!("item.{kind}{material}.name"))
    });
    split.unwrap_or_else(|| match id {
        "totem_of_undying" => "item.totem.name".into(),
        "torch" => "tile.torch.name".into(),
        _ => {
            let mut words = id.split('_');
            let first = words.next().unwrap_or_default().to_owned();
            let rest = words.map(|w| w[..1].to_uppercase() + &w[1..]).collect::<String>();
            format!("item.{first}{rest}.name")
        }
    })
}

fn keys(id: &str) -> Vec<String> {
    let mut keys = vec![format!("item.minecraft.{id}"), format!("block.minecraft.{id}")];
    keys.push(if id.ends_with("_smithing_template") { "item.minecraft.smithing_template".into() } else { old_key(id) });
    keys
}

fn is_out(files: &Files, id: &str) -> bool {
    let tag = |name: &str| ["item", "items"].iter().any(|dir| files.has(&format!("data/minecraft/tags/{dir}/{name}.json")));
    match id {
        "mace" => tag("enchantable/mace"),
        "brush" => !files.under("data/minecraft/trim_pattern/", ".json").is_empty(),
        _ => true,
    }
}

fn thing(files: &Files, names: &Names, looks: &Looks, id: &str, slot: Slot) -> Option<Thing> {
    let name = names.first(&keys(id))?;
    let parts = looks.of(id);
    let held = (slot == Slot::Hand || files.format() != Format::Numeric).then(|| looks.held(id));
    (!parts.is_empty()).then(|| Thing { id: id.into(), name, slot, parts, held })
}

fn things(files: &Files, names: &Names, looks: &Looks) -> Vec<Thing> {
    let fresh = files.under("assets/minecraft/items/", ".json");
    let ids = if fresh.is_empty() { files.under("assets/minecraft/models/item/", ".json") } else { fresh };
    let mut found: Vec<Thing> = ids
        .into_iter()
        .filter(|id| !id.contains('/') && is_out(files, id))
        .filter_map(|id| thing(files, names, looks, id, slot_of(id)?))
        .collect();
    found.sort_by(|a, b| a.id.cmp(&b.id));
    found
}

fn templates(files: &Files, names: &Names, looks: &Looks, trims: &Trims) -> Vec<Thing> {
    let wanted = trims.patterns.iter().filter_map(|p| p.item.as_deref()).chain(trims.materials.iter().filter_map(|m| m.item.as_deref()));
    wanted.filter_map(|id| thing(files, names, looks, id, Slot::Hand)).map(|t| Thing { held: None, ..t }).collect()
}

fn data_version(files: &Files) -> Option<u32> {
    json(files, "version.json")?.get("world_version")?.as_u64()?.try_into().ok()
}

pub fn read(root: &Path, source: &Source, language: &str) -> Result<GearKit, String> {
    let files = Files::new(&source.jar).ok_or("Не удалось открыть файлы этой версии")?;
    let names = Names::read(root, source.asset_index.as_deref(), language, |name| files.bytes(name));
    let looks = Looks::new(&files);
    let things = things(&files, &names, &looks);
    if things.is_empty() {
        return Err("В этой версии не нашлось снаряжения".into());
    }
    let suits = wear::suits(&files);
    let trims = wear::trims(&files, &names, &things);
    let templates = templates(&files, &names, &looks, &trims);
    let first = |list: &[&str]| list.iter().find(|n| files.has(&format!("{SKINS}{n}.png"))).map(|n| (*n).to_owned());
    let wings = first(&["entity/equipment/wings/elytra", "entity/elytra"]);
    let shine = Shine {
        item: first(&["misc/enchanted_glint_item", "misc/enchanted_item_glint"]),
        armor: first(&["misc/enchanted_glint_armor", "misc/enchanted_glint_entity", "misc/enchanted_item_glint"]),
    };
    let mut wanted: BTreeSet<String> = looks.pictures.take();
    wanted.extend(BODY.iter().chain(&["entity/trident", "entity/trident/trident"]).map(|b| (*b).to_owned()));
    wanted.extend(suits.values().flat_map(|s| s.outer.iter().chain(&s.inner)).map(|l| l.skin.clone()));
    wanted.extend(trims.skins().cloned());
    wanted.extend(wings.iter().chain(&shine.item).chain(&shine.armor).cloned());
    Ok(GearKit {
        version: source.game.clone(),
        format: files.format(),
        data: data_version(&files),
        charms: charms::read(&files, &names, &things),
        things,
        templates,
        suits,
        trims,
        wings,
        shine,
        shapes: looks.shapes.take(),
        pictures: wanted.into_iter().filter_map(|n| files.picture(&format!("{SKINS}{n}.png")).map(|p| (n, p))).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launcher::banners::art::tests::write_jar;

    fn kit(test: &str, files: &[(&str, &[u8])]) -> Result<GearKit, String> {
        let root = std::env::temp_dir().join("bm-launcher-tests").join(test);
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let jar = root.join("v.jar");
        write_jar(&jar, files);
        read(&root, &Source::bare("v", &jar), "en")
    }

    fn charm<'a>(kit: &'a GearKit, id: &str) -> &'a Charm {
        kit.charms.iter().find(|c| c.id == id).unwrap()
    }

    #[test]
    fn fresh_version_reads_charms_trims_and_armor() {
        let kit = kit(
            "gear-fresh",
            &[
                ("version.json", br#"{"world_version":5000}"#),
                (
                    "assets/minecraft/lang/en_us.json",
                    br#"{"item.minecraft.iron_helmet":"Iron Helmet","item.minecraft.iron_sword":"Iron Sword","item.minecraft.apple":"Apple","e.sharp":"Sharpness","e.smite":"Smite","p.sentry":"Sentry","m.gold":"Gold","item.minecraft.gold_ingot":"Gold Ingot"}"#,
                ),
                ("assets/minecraft/models/item/iron_helmet.json", br#"{"textures":{"layer0":"item/iron_helmet"}}"#),
                ("assets/minecraft/models/item/iron_sword.json", br#"{"textures":{"layer0":"item/iron_sword"},"display":{"thirdperson_righthand":{"scale":[0.85,0.85,0.85]}}}"#),
                ("assets/minecraft/models/item/gold_ingot.json", br#"{"textures":{"layer0":"item/gold_ingot"}}"#),
                ("assets/minecraft/items/iron_helmet.json", br#"{"model":{"type":"model","model":"item/iron_helmet"}}"#),
                ("assets/minecraft/items/iron_sword.json", br#"{"model":{"type":"model","model":"item/iron_sword"}}"#),
                ("assets/minecraft/items/gold_ingot.json", br#"{"model":{"type":"model","model":"item/gold_ingot"}}"#),
                ("assets/minecraft/items/apple.json", br#"{"model":{"type":"model","model":"item/apple"}}"#),
                ("assets/minecraft/textures/entity/equipment/humanoid/iron.png", b"png"),
                ("assets/minecraft/textures/entity/equipment/humanoid_leggings/iron.png", b"png"),
                ("assets/minecraft/textures/trims/entity/humanoid/sentry.png", b"png"),
                ("assets/minecraft/textures/trims/entity/humanoid_leggings/sentry.png", b"png"),
                ("assets/minecraft/textures/palettes/trim/gold.png", b"png"),
                ("assets/minecraft/textures/palettes/trim_base.png", b"png"),
                ("data/minecraft/trim_pattern/sentry.json", br#"{"asset_id":"minecraft:sentry","description":{"translate":"p.sentry"}}"#),
                ("data/minecraft/trim_material/gold.json", br##"{"palette_id":"minecraft:trim/gold","description":{"translate":"m.gold","color":"#DEB12D"}}"##),
                ("data/minecraft/enchantment/sharpness.json", br##"{"description":{"translate":"e.sharp"},"max_level":5,"anvil_cost":1,"supported_items":"#minecraft:swords","exclusive_set":"#minecraft:damage"}"##),
                ("data/minecraft/enchantment/smite.json", br##"{"description":{"translate":"e.smite"},"max_level":5,"anvil_cost":2,"supported_items":["minecraft:iron_sword"]}"##),
                ("data/minecraft/tags/item/swords.json", br#"{"values":["minecraft:iron_sword",{"id":"minecraft:gone","required":false}]}"#),
                ("data/minecraft/tags/enchantment/damage.json", br#"{"values":["minecraft:sharpness","minecraft:smite"]}"#),
                ("data/minecraft/tags/enchantment/treasure.json", br#"{"values":["minecraft:smite"]}"#),
            ],
        )
        .unwrap();
        assert_eq!(kit.things.iter().map(|t| (t.id.as_str(), t.slot)).collect::<Vec<_>>(), [("iron_helmet", Slot::Head), ("iron_sword", Slot::Hand)]);
        assert_eq!(kit.things[1].held.as_ref().unwrap().right["scale"][0], 0.85);
        assert_eq!((charm(&kit, "sharpness").most, charm(&kit, "sharpness").fits.clone()), (5, vec!["iron_sword".to_owned()]));
        assert_eq!((charm(&kit, "sharpness").rivals.clone(), charm(&kit, "smite").rivals.clone()), (vec!["smite".to_owned()], vec!["sharpness".to_owned()]));
        assert!(charm(&kit, "smite").treasure && !charm(&kit, "sharpness").treasure);
        assert_eq!((kit.trims.patterns[0].id.as_str(), kit.trims.materials[0].item.as_deref()), ("sentry", Some("gold_ingot")));
        assert_eq!(kit.templates.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(), ["gold_ingot"]);
        assert_eq!(kit.suits["iron"].inner[0].skin, "entity/equipment/humanoid_leggings/iron");
        assert!(kit.pictures.contains_key("palettes/trim/gold") && kit.pictures.contains_key("palettes/trim_base"));
    }

    #[test]
    fn numeric_version_knows_old_names_and_numbers() {
        let kit = kit(
            "gear-numeric",
            &[
                (
                    "assets/minecraft/lang/en_US.lang",
                    b"item.swordDiamond.name=Diamond Sword\nitem.hatchetGold.name=Golden Axe\nitem.leggingsCloth.name=Leather Pants\nitem.fishingRod.name=Fishing Rod\nenchantment.damage.all=Sharpness\nenchantment.damage.undead=Smite\nenchantment.durability=Unbreaking\nenchantment.digging=Efficiency",
                ),
                ("assets/minecraft/models/item/diamond_sword.json", br#"{"textures":{"layer0":"items/diamond_sword"}}"#),
                ("assets/minecraft/models/item/golden_axe.json", br#"{"textures":{"layer0":"items/gold_axe"}}"#),
                ("assets/minecraft/models/item/fishing_rod.json", br#"{"textures":{"layer0":"items/fishing_rod"}}"#),
                ("assets/minecraft/models/item/leather_leggings.json", br#"{"textures":{"layer0":"items/leather_leggings","layer1":"items/leather_leggings_overlay"}}"#),
                ("assets/minecraft/textures/models/armor/leather_layer_1.png", b"png"),
                ("assets/minecraft/textures/models/armor/leather_layer_1_overlay.png", b"png"),
                ("assets/minecraft/textures/models/armor/leather_layer_2.png", b"png"),
            ],
        )
        .unwrap();
        assert_eq!(kit.things.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["Diamond Sword", "Fishing Rod", "Golden Axe", "Leather Pants"]);
        let sharp = charm(&kit, "sharpness");
        assert_eq!((sharp.number, sharp.fits.clone()), (Some(16), vec!["diamond_sword".to_owned(), "golden_axe".to_owned()]));
        assert_eq!(charm(&kit, "unbreaking").fits.len(), 4);
        assert_eq!(charm(&kit, "efficiency").fits, ["golden_axe"]);
        assert!(kit.trims.patterns.is_empty() && kit.format == Format::Numeric);
        assert!(kit.suits["leather"].outer[0].dyed && !kit.suits["leather"].outer[1].dyed);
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
            println!(
                "{game} {} мс, {} КБ, вещей {}, чар {}, костюмов {}, отделок {}x{} (без вещи {}), образцов {}, картинок {}",
                start.elapsed().as_millis(),
                text.len() / 1024,
                kit.things.len(),
                kit.charms.len(),
                kit.suits.len(),
                kit.trims.patterns.len(),
                kit.trims.materials.len(),
                kit.trims.materials.iter().filter(|m| m.item.is_none()).count(),
                kit.templates.len(),
                kit.pictures.len()
            );
            std::fs::write(out.join(format!("{game}.json")), text).unwrap();
        }
    }
}
