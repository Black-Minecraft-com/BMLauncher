use super::diagnosis::{CrashKind, Finding, Sure};
use super::mods::LOADER_IDS;
use super::text::{jar_name, mod_token, name_and_id, quoted_after};

fn between<'a>(l: &'a str, from: &str, to: &str) -> Option<&'a str> {
    let rest = &l[l.find(from)? + from.len()..];
    Some(rest[..rest.find(to)?].trim())
}

fn dependency(by: &str, dep: &str, need: &str, have: Option<&str>) -> Finding {
    let kind = if dep == "minecraft" || LOADER_IDS.contains(&dep) {
        CrashKind::WrongVersion
    } else if have.is_some() {
        CrashKind::OutdatedDependency
    } else {
        CrashKind::MissingDependency
    };
    let mut f = Finding::by_mod(kind, Sure::Sure, by);
    f.dep_id = Some(dep.to_string());
    f.need = (!need.is_empty() && need != "any").then(|| need.replace("or above", "or later"));
    f.have = have.map(str::to_string);
    f
}

fn modern(l: &str, next: Option<&String>) -> Option<Finding> {
    let next = next?;
    let currently = next.trim().strip_prefix("Currently,")?;
    let (_, now) = currently.split_once(" is ")?;
    let now = now.trim();
    let have = (now != "not installed").then_some(now);
    let rest = &l[l.find("Mod ")? + 4..];
    if let Some((by, tail)) = rest.split_once(" is incompatible with ") {
        let mut f = Finding::by_mod(CrashKind::Conflict, Sure::Sure, by.trim());
        f.dep_id = mod_token(tail);
        return Some(f);
    }
    let (by, tail) = rest.split_once(" requires ")?;
    let (dep, need) = tail.trim().split_once(' ').unwrap_or((tail.trim(), ""));
    Some(dependency(by.trim(), dep, need.trim(), have))
}

fn old_forge(l: &str) -> Vec<Finding> {
    if !l.contains("MissingModsException") {
        return Vec::new();
    }
    let Some(by) = between(l, "Mod ", " (") else { return Vec::new() };
    let Some(list) = l.find("requires [").map(|p| &l[p + "requires [".len()..]) else { return Vec::new() };
    list.split(", ")
        .filter_map(|item| {
            let item = item.trim_end_matches(']');
            let (dep, range) = item.split_once('@').unwrap_or((item, ""));
            mod_token(dep).map(|dep| dependency(by, &dep, "", None)).map(|f| Finding { need: (!range.is_empty()).then(|| range.to_string()), ..f })
        })
        .collect()
}

fn quilt(l: &str) -> Option<Finding> {
    let t = l.trim().trim_start_matches('-').trim();
    if t.contains("Mod '") || !t.ends_with("which is missing!") {
        return None;
    }
    let (by, tail) = t.split_once(" requires ")?;
    let (need, dep) = tail.split_once(" of ")?;
    let dep = mod_token(dep.trim_start_matches("mod "))?;
    let need = need.trim_start_matches("any version").trim_start_matches("at least").trim_start_matches("version").trim();
    let mut f = dependency(by, &dep, need, None);
    f.mod_name = f.mod_id.take();
    Some(f)
}

pub(super) fn missing(lines: &[String]) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let mut seen = old_forge(l);
        seen.extend(modern(l, lines.get(i + 1)));
        seen.extend(quilt(l));
        out.extend(seen.into_iter().filter(|f| !out.contains(f)).collect::<Vec<_>>());
    }
    out
}

fn named_file(l: &str) -> Option<String> {
    jar_name(&l[l.find("File ")?..])
}

fn foreign(l: &str) -> Option<Finding> {
    const LOADERS: &[&str] = &["is a Fabric mod", "is a Quilt mod", "is a LiteLoader mod", "is for Minecraft Forge", "is for an old", "is a Bukkit"];
    let kind = if l.contains("File ") && LOADERS.iter().any(|w| l.contains(w)) {
        CrashKind::WrongLoader
    } else if l.contains("is an incompatible version of OptiFine") {
        CrashKind::WrongVersion
    } else if l.contains("is not a jar file") || l.contains("is not a valid mod file") {
        CrashKind::CorruptFile
    } else {
        return None;
    };
    Some(Finding { mod_file: Some(named_file(l)?), dep_id: (kind == CrashKind::WrongVersion).then(|| "minecraft".into()), ..Finding::of(kind) })
}

fn language(l: &str) -> Option<Finding> {
    let at = l.find(" needs language provider ")?;
    let mut f = Finding::of(CrashKind::WrongVersion);
    f.mod_file = jar_name(l);
    let provider = &l[at + " needs language provider ".len()..];
    f.dep_id = provider.split(':').next().map(str::to_string);
    f.need = between(provider, ":", " to load").map(str::to_string);
    f.mod_file.is_some().then_some(f)
}

fn duplicate(l: &str, next: Option<&String>) -> Option<Finding> {
    let id = if l.contains(" from mod files:") {
        quoted_after(l, "Mod ID:").map(str::to_string).or_else(|| mod_token(&l[l.find("Mod ID:")? + 7..]))
    } else if l.contains("is present in multiple files") {
        between(l, "Mod ", " is present").map(str::to_string)
    } else if l.contains("Duplicate versions for mod ID") {
        quoted_after(l, "mod ID").map(str::to_string)
    } else {
        None
    };
    if let Some(id) = id {
        return Some(Finding::by_mod(CrashKind::DuplicateMod, Sure::Sure, &id));
    }
    let name = l[l.find("Duplicate mod: ")? + "Duplicate mod: ".len()..].trim();
    let mut f = Finding::of(CrashKind::DuplicateMod);
    f.mod_name = Some(name.to_string());
    f.mod_file = next.and_then(|n| jar_name(n));
    Some(f)
}

fn same_package(l: &str) -> Option<Finding> {
    if !l.contains("ResolutionException") {
        return None;
    }
    let rest = &l[l.find("Modules ")? + "Modules ".len()..];
    let (first, tail) = rest.split_once(" and ")?;
    let second = tail.split_once(" export package")?.0;
    let mut f = Finding::by_mod(CrashKind::Conflict, Sure::Sure, first.trim());
    f.dep_id = Some(second.trim().to_string());
    Some(f)
}

pub(super) fn find_files(lines: &[String]) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        let seen = foreign(l).or_else(|| language(l)).or_else(|| duplicate(l, lines.get(i + 1))).or_else(|| same_package(l));
        out.extend(seen.filter(|f| !out.contains(f)));
    }
    out
}

pub(super) fn find_named(lines: &[String]) -> Option<Finding> {
    const FAILED: &[&str] = &[
        "encountered an error during",
        "encountered an error while",
        "encountered an error processing",
        "has failed to load correctly",
        "has class loading errors",
    ];
    for l in lines {
        if let Some(id) = l.contains("Could not execute entrypoint").then(|| quoted_after(l, "provided by")).flatten() {
            return Some(Finding::by_mod(CrashKind::ModError, Sure::Sure, id));
        }
        let told = l
            .find("Caught exception from ")
            .map(|p| &l[p + "Caught exception from ".len()..])
            .or_else(|| FAILED.iter().find_map(|w| l.find(w)).map(|end| l[..end].rsplit(": ").next().unwrap_or("")));
        if let Some((name, id)) = told.and_then(name_and_id) {
            let mut f = Finding::by_mod(CrashKind::ModError, Sure::Sure, &id);
            f.mod_name = Some(name.trim_start_matches(['-', ' ', '\t']).to_string()).filter(|n| !n.is_empty());
            return Some(f);
        }
    }
    None
}
