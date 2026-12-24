use crate::launcher::mod_requires::{self, DepNeed};

use super::diagnosis::{CrashKind, Finding, Sure};
use super::mods::LOADER_IDS;
use super::text::quoted_after;
use super::words;

fn fabric_mod(l: &str) -> Option<(String, String, &str)> {
    let s = &l[l.find("Mod '")? + 5..];
    let name_end = s.find("' (")?;
    let s2 = &s[name_end + 3..];
    let id_end = s2.find(')')?;
    Some((s[..name_end].to_string(), s2[..id_end].to_string(), &s2[id_end + 1..]))
}

fn fabric_dep(after: &str) -> Option<(Option<String>, String)> {
    let a = after.trim_start();
    let a = a.strip_prefix("mod ").unwrap_or(a);
    if let Some(body) = a.strip_prefix('\'') {
        let name_end = body.find('\'')?;
        let name = body[..name_end].to_string();
        let tail = &body[name_end..];
        let id = tail.find('(').and_then(|o| tail[o + 1..].find(')').map(|c| tail[o + 1..o + 1 + c].to_string()));
        return Some((Some(name.clone()), id.unwrap_or(name)));
    }
    let id: String = a.chars().take_while(|c| !matches!(c, ',' | ' ' | '!')).collect();
    (!id.is_empty()).then_some((None, id))
}

fn fabric_requires(name: String, id: String, rest: &str) -> Option<Finding> {
    let req = rest.find("requires")?;
    let req_part = &rest[req + "requires".len()..];
    let of = req_part.find(" of ")?;
    let need = req_part[..of].trim().trim_start_matches("version").trim().to_string();
    let (dep_name, dep_id) = fabric_dep(&req_part[of + 4..])?;
    let have = req_part
        .find("present:")
        .map(|p| req_part[p + 8..].trim().trim_end_matches('!').trim().to_string());
    let missing = req_part.contains("which is missing");
    let mut f = Finding { sure: Sure::Sure, ..Finding::default() };
    f.mod_id = Some(id);
    f.mod_name = Some(name);
    f.need = (!need.is_empty() && !need.starts_with("any")).then_some(need);
    f.have = have;
    if dep_id == "java" {
        f.kind = Some(CrashKind::Java);
        f.java = f.need.as_deref().and_then(|n| n.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok());
    } else if dep_id == "minecraft" || LOADER_IDS.contains(&dep_id.as_str()) {
        f.kind = Some(CrashKind::WrongVersion);
        f.dep_id = Some(dep_id);
        f.dep_name = dep_name;
    } else {
        f.kind = Some(if missing { CrashKind::MissingDependency } else { CrashKind::OutdatedDependency });
        f.dep_id = Some(dep_id);
        f.dep_name = dep_name;
    }
    Some(f)
}

pub(super) fn finding_of_need(n: &DepNeed) -> Finding {
    let mut f = Finding::of(if n.outdated() { CrashKind::OutdatedDependency } else { CrashKind::MissingDependency });
    f.mod_name = n.by.first().cloned();
    f.dep_id = Some(n.id.clone());
    f.dep_name = n.name.clone();
    f.need = n.min.clone().or_else(|| n.need.clone());
    f.have = n.have.clone();
    f
}

pub(super) fn log_needs(lines: &[String], quilt: bool) -> Vec<DepNeed> {
    let mut out: Vec<DepNeed> = Vec::new();
    let mut add = |f: Finding| {
        if !matches!(f.kind, Some(CrashKind::MissingDependency | CrashKind::OutdatedDependency)) {
            return;
        }
        let Some(dep) = f.dep_id.clone() else { return };
        let by = f.mod_name.clone().or_else(|| f.mod_id.clone());
        let need = mod_requires::from_log(&dep, f.dep_name.clone(), f.need.clone(), f.have.clone(), by, quilt);
        mod_requires::merge(&mut out, vec![need]);
    };
    for l in lines {
        let t = l.trim().trim_start_matches('-').trim();
        if let Some((name, id, rest)) = fabric_mod(t) {
            if !t.starts_with("Remove mod '") && !t.starts_with("Replace mod '") {
                if let Some(f) = fabric_requires(name, id, rest) {
                    add(f);
                }
            }
            continue;
        }
        find_forge(std::slice::from_ref(l)).into_iter().for_each(&mut add);
    }
    words::missing(lines).into_iter().for_each(&mut add);
    out
}

fn swap_for_hint(mut f: Finding, hint: &(String, String)) -> Finding {
    let (name, id) = hint;
    if f.dep_id.as_deref() == Some(id.as_str()) {
        std::mem::swap(&mut f.mod_id, &mut f.dep_id);
        std::mem::swap(&mut f.mod_name, &mut f.dep_name);
    } else if f.mod_id.as_deref() != Some(id.as_str()) {
        f.dep_id = f.mod_id.take();
        f.dep_name = f.mod_name.take();
        f.mod_id = Some(id.clone());
        f.mod_name = Some(name.clone());
    }
    f
}

pub(super) fn find_fabric(lines: &[String]) -> Vec<Finding> {
    let mut hint: Option<(String, String)> = None;
    let mut out: Vec<Finding> = Vec::new();
    for l in lines {
        let t = l.trim().trim_start_matches('-').trim();
        if t.starts_with("Remove mod '") {
            let as_mod = t.replacen("Remove mod '", "Mod '", 1);
            if let Some((name, id, _)) = fabric_mod(&as_mod) {
                hint.get_or_insert((name, id));
            }
            continue;
        }
        if t.starts_with("Replace mod '") {
            continue;
        }
        let Some((name, id, rest)) = fabric_mod(t) else {
            continue;
        };
        let found = match rest.find("is incompatible with") {
            Some(pos) => {
                let after = &rest[pos + "is incompatible with".len()..];
                let (dep_name, dep_id) = after.find(" of ").and_then(|o| fabric_dep(&after[o + 4..])).unzip();
                Some(Finding { mod_name: Some(name), dep_id, dep_name: dep_name.flatten(), ..Finding::by_mod(CrashKind::Conflict, Sure::Sure, &id) })
            }
            None => fabric_requires(name, id, rest),
        };
        out.extend(found.filter(|f| !out.contains(f)));
    }
    let pointed = |f: Finding| match &hint {
        Some(h) if f.kind == Some(CrashKind::Conflict) => swap_for_hint(f, h),
        _ => f,
    };
    out.into_iter().map(pointed).collect()
}

pub(super) fn find_forge(lines: &[String]) -> Vec<Finding> {
    let mut out: Vec<Finding> = Vec::new();
    for l in lines.iter().filter(|l| l.contains("Mod ID:") && l.contains("Requested by:")) {
        let (Some(dep), Some(by)) = (quoted_after(l, "Mod ID:"), quoted_after(l, "Requested by:")) else {
            continue;
        };
        let actual = quoted_after(l, "Actual version:").unwrap_or("");
        let missing = actual.contains("MISSING");
        let kind = if dep == "minecraft" || LOADER_IDS.contains(&dep) {
            CrashKind::WrongVersion
        } else if missing {
            CrashKind::MissingDependency
        } else {
            CrashKind::OutdatedDependency
        };
        let mut f = Finding::by_mod(kind, Sure::Sure, by);
        f.dep_id = Some(dep.to_string());
        f.need = quoted_after(l, "Expected range:").map(str::to_string);
        f.have = (!missing).then(|| actual.to_string());
        if !out.contains(&f) {
            out.push(f);
        }
    }
    out
}
