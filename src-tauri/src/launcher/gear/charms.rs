use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use super::kit::Things;
use crate::launcher::banners::art::{Files, Format};
use crate::launcher::banners::names::Names;
use crate::launcher::recipes::kit::json;
use crate::launcher::recipes::look::plain;

const DATA: &str = "data/minecraft/enchantment/";
const TREASURE: &str = "data/minecraft/tags/enchantment/treasure.json";

struct Known {
    id: &'static str,
    number: Option<u16>,
    old: &'static str,
    most: u32,
    weight: u32,
    fits: &'static str,
    side: &'static str,
    treasure: bool,
}

const fn row(id: &'static str, number: i16, old: &'static str, most: u32, weight: u32, fits: &'static str, side: &'static str, treasure: bool) -> Known {
    Known { id, number: if number < 0 { None } else { Some(number as u16) }, old, most, weight, fits, side, treasure }
}

const KNOWN: [Known; 44] = [
    row("protection", 0, "protect.all", 4, 1, "armor", "armor", false),
    row("fire_protection", 1, "protect.fire", 4, 2, "armor", "armor", false),
    row("feather_falling", 2, "protect.fall", 4, 2, "feet", "", false),
    row("blast_protection", 3, "protect.explosion", 4, 4, "armor", "armor", false),
    row("projectile_protection", 4, "protect.projectile", 4, 2, "armor", "armor", false),
    row("respiration", 5, "oxygen", 3, 4, "head", "", false),
    row("aqua_affinity", 6, "waterWorker", 1, 4, "head", "", false),
    row("thorns", 7, "thorns", 3, 8, "armor", "", false),
    row("depth_strider", 8, "waterWalker", 3, 4, "feet", "boots", false),
    row("frost_walker", 9, "frostWalker", 2, 4, "feet", "boots", true),
    row("binding_curse", 10, "binding_curse", 1, 8, "worn", "", true),
    row("sharpness", 16, "damage.all", 5, 1, "sharp", "damage", false),
    row("smite", 17, "damage.undead", 5, 2, "weapon", "damage", false),
    row("bane_of_arthropods", 18, "damage.arthropods", 5, 2, "weapon", "damage", false),
    row("knockback", 19, "knockback", 2, 2, "sword", "", false),
    row("fire_aspect", 20, "fire", 2, 4, "burning", "", false),
    row("looting", 21, "lootBonus", 3, 4, "sword", "", false),
    row("sweeping", 22, "sweeping", 3, 4, "sword", "", false),
    row("sweeping_edge", -1, "", 3, 4, "sword", "", false),
    row("efficiency", 32, "digging", 5, 1, "mining", "", false),
    row("silk_touch", 33, "untouching", 1, 8, "tool", "mining", false),
    row("unbreaking", 34, "durability", 3, 2, "lasting", "", false),
    row("fortune", 35, "lootBonusDigger", 3, 4, "tool", "mining", false),
    row("power", 48, "arrowDamage", 5, 1, "bow", "", false),
    row("punch", 49, "arrowKnockback", 2, 4, "bow", "", false),
    row("flame", 50, "arrowFire", 1, 4, "bow", "", false),
    row("infinity", 51, "arrowInfinite", 1, 8, "bow", "bow", false),
    row("luck_of_the_sea", 61, "lootBonusFishing", 3, 4, "rod", "", false),
    row("lure", 62, "fishingSpeed", 3, 4, "rod", "", false),
    row("mending", 70, "mending", 1, 4, "lasting", "bow", true),
    row("vanishing_curse", 71, "vanishing_curse", 1, 8, "any", "", true),
    row("loyalty", -1, "", 3, 2, "trident", "", false),
    row("impaling", -1, "", 5, 4, "trident", "damage", false),
    row("riptide", -1, "", 3, 4, "trident", "", false),
    row("channeling", -1, "", 1, 8, "trident", "", false),
    row("multishot", -1, "", 1, 4, "crossbow", "crossbow", false),
    row("quick_charge", -1, "", 3, 2, "crossbow", "", false),
    row("piercing", -1, "", 4, 1, "crossbow", "crossbow", false),
    row("soul_speed", -1, "", 3, 8, "feet", "", true),
    row("swift_sneak", -1, "", 3, 8, "legs", "", true),
    row("density", -1, "", 5, 2, "mace", "damage", false),
    row("breach", -1, "", 4, 4, "mace", "damage", false),
    row("wind_burst", -1, "", 3, 4, "mace", "", true),
    row("lunge", -1, "", 3, 2, "spear", "", false),
];

const WATER: [&str; 2] = ["loyalty", "channeling"];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Charm {
    pub id: String,
    pub number: Option<u16>,
    pub name: String,
    pub most: u32,
    pub weight: u32,
    pub fits: Vec<String>,
    pub rivals: Vec<String>,
    pub treasure: bool,
    pub curse: bool,
}

pub const HATS: [&str; 3] = ["skeleton_skull", "wither_skeleton_skull", "carved_pumpkin"];
const SPOILS: [&str; 2] = ["looting", "luck_of_the_sea"];

fn suits(want: &str, id: &str, hoes: bool) -> bool {
    let is = |tail: &str| id.ends_with(tail);
    let tool = is("_pickaxe") || is("_axe") || is("_shovel") || (hoes && is("_hoe"));
    let armor = is("_helmet") || is("_chestplate") || is("_leggings") || is("_boots");
    let single = ["bow", "crossbow", "trident", "mace", "shield", "elytra", "fishing_rod", "shears", "flint_and_steel", "carrot_on_a_stick", "warped_fungus_on_a_stick", "brush"].contains(&id);
    let lasting = tool || armor || single || is("_hoe") || is("_sword") || is("_spear");
    let hat = is("_head") || HATS.contains(&id);
    match want {
        "armor" => armor,
        "head" => is("_helmet"),
        "legs" => is("_leggings"),
        "feet" => is("_boots"),
        "worn" => armor || hat || id == "elytra",
        "sword" => is("_sword"),
        "burning" => is("_sword") || id == "mace",
        "sharp" => is("_sword") || is("_axe"),
        "weapon" => is("_sword") || is("_axe") || id == "mace",
        "mining" => tool || id == "shears",
        "tool" => tool,
        "lasting" => lasting,
        "any" => lasting || hat || id == "compass",
        "rod" => id == "fishing_rod",
        "spear" => is("_spear"),
        other => id == other,
    }
}

fn clash(a: &Known, b: &Known, sea: bool) -> bool {
    match (a.id, b.id) {
        ("riptide", other) | (other, "riptide") => WATER.contains(&other),
        ("silk_touch", other) | (other, "silk_touch") if SPOILS.contains(&other) => true,
        ("impaling", _) | (_, "impaling") if !sea => false,
        _ => !a.side.is_empty() && a.side == b.side && a.id != b.id,
    }
}

fn rivals_of(one: &Known, sea: bool) -> Vec<String> {
    let with = |other: &&Known| clash(one, other, sea);
    KNOWN.iter().filter(with).map(|k| k.id.to_owned()).collect()
}

fn from_code(names: &Names, things: &Things, hoes: bool, sea: bool) -> Vec<Charm> {
    let fresh = names.one("enchantment.minecraft.sweeping_edge").is_some();
    let list: Vec<Charm> = KNOWN
        .iter()
        .filter(|k| k.id != "sweeping" || !fresh)
        .filter_map(|k| {
            let old = if k.old.is_empty() { None } else { names.one(&format!("enchantment.{}", k.old)) };
            let name = names.one(&format!("enchantment.minecraft.{}", k.id)).or(old)?;
            let fits: Vec<String> = things.iter().filter(|t| suits(k.fits, &t.id, hoes)).map(|t| t.id.clone()).collect();
            Some(Charm {
                id: k.id.into(),
                number: k.number,
                name,
                most: k.most,
                weight: k.weight,
                fits,
                rivals: rivals_of(k, sea),
                treasure: k.treasure,
                curse: k.id.ends_with("_curse"),
            })
        })
        .filter(|c| !c.fits.is_empty())
        .collect();
    let ids: Vec<String> = list.iter().map(|c| c.id.clone()).collect();
    list.into_iter().map(|c| Charm { rivals: c.rivals.iter().filter(|r| ids.contains(r)).cloned().collect(), ..c }).collect()
}

fn listed(files: &Files, dir: &str, value: Option<&Value>) -> Vec<String> {
    let open = |text: &str| match text.strip_prefix('#') {
        Some(tag) => {
            let about = json(files, &format!("data/minecraft/tags/{dir}/{}.json", plain(tag))).unwrap_or_default();
            listed(files, dir, about.get("values"))
        }
        None => vec![plain(text).to_owned()],
    };
    match value {
        Some(Value::String(one)) => open(one),
        Some(Value::Array(many)) => many.iter().filter_map(|v| v.as_str().or_else(|| v.get("id")?.as_str())).flat_map(open).collect(),
        _ => Vec::new(),
    }
}

fn from_files(files: &Files, names: &Names, things: &Things) -> Vec<Charm> {
    let treasure = listed(files, "enchantment", json(files, TREASURE).as_ref().and_then(|t| t.get("values")));
    let mut found: BTreeMap<String, (Charm, Vec<String>)> = BTreeMap::new();
    for id in files.under(DATA, ".json") {
        let Some(about) = json(files, &format!("{DATA}{id}.json")) else { continue };
        let number = |key: &str| about.get(key).and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(1);
        let key = about.pointer("/description/translate").and_then(Value::as_str).unwrap_or_default();
        let Some(name) = names.one(key) else { continue };
        let supported = listed(files, "item", about.get("supported_items"));
        let charm = Charm {
            id: id.into(),
            number: None,
            name,
            most: number("max_level"),
            weight: number("anvil_cost"),
            fits: things.iter().filter(|t| supported.contains(&t.id)).map(|t| t.id.clone()).collect(),
            rivals: Vec::new(),
            treasure: treasure.iter().any(|t| t == id),
            curse: id.ends_with("_curse"),
        };
        if !charm.fits.is_empty() {
            found.insert(id.into(), (charm, listed(files, "enchantment", about.get("exclusive_set"))));
        }
    }
    let sides: BTreeMap<String, Vec<String>> = found.iter().map(|(id, (_, set))| (id.clone(), set.clone())).collect();
    let against = |a: &str, b: &str| sides.get(a).is_some_and(|set| set.iter().any(|x| x == b));
    let place = |id: &str| KNOWN.iter().position(|k| k.id == id).unwrap_or(KNOWN.len());
    let mut list: Vec<Charm> = found
        .into_values()
        .map(|(charm, _)| {
            let rivals = sides.keys().filter(|other| **other != charm.id && (against(&charm.id, other) || against(other, &charm.id))).cloned().collect();
            Charm { rivals, ..charm }
        })
        .collect();
    list.sort_by_key(|c| (place(&c.id), c.id.clone()));
    list
}

pub fn read(files: &Files, names: &Names, things: &Things) -> Vec<Charm> {
    if files.under(DATA, ".json").is_empty() {
        let hoes = things.iter().any(|t| t.id == "netherite_hoe");
        from_code(names, things, hoes, files.format() == Format::Components)
    } else {
        from_files(files, names, things)
    }
}
