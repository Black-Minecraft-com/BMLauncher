use std::path::{Path, PathBuf};

use crate::launcher::packs::{self, Flaw, Side};
use crate::launcher::resource_load;

use super::diagnosis::{CrashKind, Diagnosis, Finding, Sure};
use super::jar_book::JarBook;

pub(super) const BIG: &str = "big";
pub(super) const CORRUPT: &str = "corrupt";
pub(super) const MISSING: &str = "missing";
pub(super) const EMPTY: &str = "empty";
pub(super) const NESTED: &str = "nested";
pub(super) const FORMAT: &str = "format";
pub(super) const COMPILE: &str = "compile";

const OPENED: [&str; 2] = ["Starting integrated minecraft server", "Connecting to "];
const STUCK: [&str; 4] = ["Failed to load datapacks", "Failed to load level data or datapacks", "Registry loading errors", "Unbound values in registry"];
const FROM_FILE: &str = "from pack file/";
const FROM_PACK: &str = "from pack ";
const REGISTRY: &str = "Unbound values in registry ";
const CYCLE: &str = "Feature order cycle found";
const BIOME: &str = "minecraft:worldgen/biome / ";
const PACK_DIR: &str = "resourcepacks/";
const SHADERS_FAILED: &str = "Failed to create shader rendering pipeline";
const SHADERS_CHOSEN: &str = "Using shaderpack: ";

fn is_chat(l: &str) -> bool {
    l.contains("[CHAT]")
}

fn with_flaw(kind: CrashKind, sure: Sure, file: Option<String>, flaw: &str) -> Finding {
    Finding { path: file, flaw: Some(flaw.to_string()), ..Finding::with(kind, sure) }
}

fn space_of(id: &str) -> Option<String> {
    let space = id.trim().split(':').next()?;
    let good = !space.is_empty() && space != "minecraft" && space.chars().all(|c| c.is_ascii_alphanumeric() || "_-.".contains(c));
    good.then(|| space.to_string())
}

fn lost_space(lines: &[String]) -> Option<String> {
    lines.iter().filter_map(|l| l.split_once(REGISTRY)).find_map(|(_, rest)| space_of(rest.split_once("]: [")?.1.split([',', ']']).next()?))
}

fn pack_from(lines: &[String]) -> Option<String> {
    lines.iter().filter_map(|l| l.split_once(FROM_FILE)).map(|(_, name)| name.trim().to_string()).find(|n| !n.is_empty() && !n.contains(['/', '\\', ':']))
}

fn mod_from(lines: &[String], book: &JarBook) -> Option<String> {
    let id = |rest: &str| rest.trim().trim_start_matches("mod/").trim_start_matches("mod:").to_string();
    lines.iter().filter_map(|l| l.split_once(FROM_PACK)).map(|(_, rest)| id(rest)).find(|id| book.by_id(id).is_some())
}

fn worlds(game_dir: &Path) -> Vec<(String, PathBuf)> {
    let dirs = std::fs::read_dir(game_dir.join("saves")).into_iter().flatten().flatten().map(|e| (e.file_name().to_string_lossy().into_owned(), e.path()));
    let mut out: Vec<_> = dirs.filter(|(_, p)| p.join("level.dat").is_file()).collect();
    out.sort();
    out
}

fn world_with(game_dir: &Path, pack: &str) -> Option<String> {
    let mut found: Vec<_> = worlds(game_dir).into_iter().filter(|(_, p)| p.join("datapacks").join(pack).exists()).collect();
    if found.len() == 1 { found.pop().map(|(name, _)| name) } else { None }
}

fn only_world(game_dir: &Path) -> Option<String> {
    let mut all = worlds(game_dir);
    if all.len() == 1 { all.pop().map(|(name, _)| name) } else { None }
}

fn for_other_game(path: &Path, game: Option<&str>, side: Side) -> bool {
    let fits = || Some(packs::look(path).ok()?.range?.fits(packs::wanted(game?, side)?));
    fits() == Some(false)
}

pub(super) fn closed_world(lines: &[String]) -> Option<&[String]> {
    let stuck = |l: &String| !is_chat(l) && STUCK.iter().any(|s| l.contains(s));
    let opens = |l: &String| !is_chat(l) && OPENED.iter().any(|o| l.contains(o));
    let last = lines.iter().rposition(stuck)?;
    let opened = lines.iter().rposition(opens).unwrap_or(0);
    (opened <= last).then(|| &lines[opened..])
}

pub(super) fn find_closed_world(game_dir: &Path, game: Option<&str>, zone: &[String], book: &JarBook) -> Finding {
    if let Some(pack) = pack_from(zone) {
        let world = world_with(game_dir, &pack);
        let path = world.as_ref().map(|w| game_dir.join("saves").join(w).join("datapacks").join(&pack));
        let flaw = path.filter(|p| for_other_game(p, game, Side::Data)).map(|_| FORMAT.to_string());
        return Finding { world, flaw, path: Some(pack), ..Finding::with(CrashKind::WorldPack, Sure::Sure) };
    }
    if let Some(id) = mod_from(zone, book) {
        return Finding::by_mod(CrashKind::ModError, Sure::Likely, &id);
    }
    if let Some(space) = lost_space(zone) {
        if book.by_id(&space).is_some() {
            return Finding::by_mod(CrashKind::ModError, Sure::Guess, &space);
        }
        return Finding { dep_id: Some(space), world: only_world(game_dir), ..Finding::with(CrashKind::WorldNeeds, Sure::Likely) };
    }
    Finding { world: only_world(game_dir), ..Finding::with(CrashKind::WorldPack, Sure::Guess) }
}

pub(super) fn find_cycle(lines: &[String], book: &JarBook) -> Option<Finding> {
    let (_, sources) = lines.iter().find_map(|l| l.split_once(CYCLE))?;
    let mut spaces: Vec<String> = sources.split(BIOME).skip(1).filter_map(space_of).collect();
    spaces.sort();
    spaces.dedup();
    let mut known = spaces.iter().filter(|s| book.by_id(s).is_some());
    let first = known.next()?;
    let Some(second) = known.next() else { return Some(Finding::by_mod(CrashKind::ModError, Sure::Likely, first)) };
    Some(Finding { dep_id: Some(second.clone()), ..Finding::by_mod(CrashKind::Conflict, Sure::Likely, first) })
}

pub(super) fn find_resource_pack(game_dir: &Path, lines: &[String]) -> Option<Finding> {
    let active = packs::active(game_dir);
    let named = |l: &String| {
        let l = l.replace('\\', "/");
        let rest = l.split_once(PACK_DIR)?.1.to_string();
        active.iter().find(|p| rest.starts_with(p.as_str())).cloned()
    };
    let zip_failed = lines.iter().any(|l| l.contains("java.util.zip.Zip"));
    if let Some(pack) = lines.iter().find_map(named).filter(|_| zip_failed) {
        return Some(with_flaw(CrashKind::ResourcePack, Sure::Likely, Some(pack), CORRUPT));
    }
    if !lines.iter().any(|l| l.contains("StitcherException") || l.contains("Unable to fit: ")) {
        return None;
    }
    let pack = resource_load::heaviest(game_dir)?;
    let sure = if active.len() == 1 { Sure::Likely } else { Sure::Guess };
    Some(with_flaw(CrashKind::ResourcePack, sure, Some(pack), BIG))
}

fn shader_flaw(game_dir: &Path, pack: &str) -> Option<&'static str> {
    let path = game_dir.join("shaderpacks").join(pack);
    match packs::look(&path) {
        Err(Flaw::Missing) => Some(MISSING),
        Err(Flaw::Corrupt) => Some(CORRUPT),
        Ok(_) if !path.exists() => Some(MISSING),
        Ok(seen) if !(seen.shaders_on_top || seen.shaders && path.is_file()) => Some(EMPTY),
        Ok(_) => None,
    }
}

fn failed_to_compile(lines: &[String], pack: &str) -> bool {
    let last = |mark: &str| lines.iter().rposition(|l| l.contains(mark));
    let chosen = lines.iter().rposition(|l| l.split_once(SHADERS_CHOSEN).is_some_and(|(_, name)| name.trim() == pack));
    let whole = format!("Failed to load the shaderpack \"{pack}\"!");
    last(&whole) > chosen || chosen.is_some() && last(SHADERS_FAILED) > chosen
}

fn resource_flaw(game_dir: &Path, game: Option<&str>, pack: &str) -> Option<&'static str> {
    let path = game_dir.join("resourcepacks").join(pack);
    match packs::look(&path) {
        Err(Flaw::Missing) => None,
        Err(Flaw::Corrupt) => Some(CORRUPT),
        Ok(seen) if seen.nested() => Some(NESTED),
        Ok(seen) if seen.root.is_none() => Some(EMPTY),
        Ok(_) => game.is_some_and(|g| packs::will_be_dropped(game_dir, g, pack)).then_some(FORMAT),
    }
}

fn data_flaw(path: &Path) -> Option<&'static str> {
    match packs::look(path) {
        Err(Flaw::Corrupt) => Some(CORRUPT),
        Ok(seen) if seen.nested() => Some(NESTED),
        _ => None,
    }
}

fn silent_datapack(game_dir: &Path) -> Option<Finding> {
    worlds(game_dir).into_iter().find_map(|(world, dir)| {
        let zips = std::fs::read_dir(dir.join("datapacks")).ok()?.flatten().filter(|e| e.file_name().to_string_lossy().to_ascii_lowercase().ends_with(".zip"));
        let (name, flaw) = zips.filter_map(|e| Some((e.file_name().to_string_lossy().into_owned(), data_flaw(&e.path())?))).next()?;
        Some(Finding { world: Some(world), ..with_flaw(CrashKind::SilentPack, Sure::Sure, Some(name), flaw) })
    })
}

pub(super) fn find_quiet(game_dir: &Path, game: Option<&str>, log: &[String]) -> Option<Finding> {
    if let Some(pack) = packs::active_shader(game_dir) {
        let compile = || failed_to_compile(log, &pack).then_some(COMPILE);
        if let Some(flaw) = shader_flaw(game_dir, &pack).or_else(compile) {
            let sure = if flaw == COMPILE { Sure::Likely } else { Sure::Sure };
            return Some(with_flaw(CrashKind::Shaders, sure, Some(pack), flaw));
        }
    }
    let bad = packs::active(game_dir).into_iter().find_map(|p| resource_flaw(game_dir, game, &p).map(|flaw| (p, flaw)));
    bad.map(|(pack, flaw)| with_flaw(CrashKind::ResourcePack, Sure::Sure, Some(pack), flaw)).or_else(|| silent_datapack(game_dir))
}

pub(super) fn is_gone(game_dir: &Path, game: Option<&str>, d: &Diagnosis) -> bool {
    let Some(pack) = d.path.as_deref() else { return false };
    let in_world = |w: &str| game_dir.join("saves").join(w).join("datapacks").join(pack);
    match d.kind {
        CrashKind::Shaders => packs::active_shader(game_dir).as_deref() != Some(pack),
        CrashKind::ResourcePack if d.flaw.as_deref() == Some(BIG) => !packs::active(game_dir).iter().any(|p| p == pack),
        CrashKind::ResourcePack => !packs::active(game_dir).iter().any(|p| p == pack) || resource_flaw(game_dir, game, pack).is_none(),
        CrashKind::SilentPack => d.world.as_deref().is_none_or(|w| !in_world(w).exists() || data_flaw(&in_world(w)).is_none()),
        CrashKind::WorldPack => d.world.as_deref().is_some_and(|w| !in_world(w).exists()),
        _ => false,
    }
}
