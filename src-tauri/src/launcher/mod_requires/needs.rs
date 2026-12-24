use std::collections::HashMap;

use super::jar::ModJar;
use super::model::{BUILT_IN, DepNeed, Flavor};
use super::ranges::{is_any, minimum, want_ok};

pub(crate) fn fabric_api_module(id: &str) -> bool {
    id == "fabric" || id == "fabric-api" || (id.starts_with("fabric-") && !matches!(id, "fabric-language-kotlin" | "fabric-loader"))
}

fn group_of(id: &str, quilt: bool) -> (String, Option<String>) {
    let lower = id.to_ascii_lowercase();
    if fabric_api_module(&lower) {
        return if quilt {
            ("qsl".into(), Some("Quilted Fabric API".into()))
        } else {
            ("fabric-api".into(), Some("Fabric API".into()))
        };
    }
    (lower, None)
}

pub(super) fn known_names(mod_id: &str, quilt: bool) -> Vec<String> {
    let id = mod_id.trim().to_lowercase();
    let mut out = Vec::new();
    let mut add = |s: String| {
        if !s.is_empty() && !out.contains(&s) {
            out.push(s);
        }
    };
    if fabric_api_module(&id) {
        add(if quilt { "qsl".into() } else { "fabric-api".into() });
    }
    if id == "qsl" || id.starts_with("quilted_fabric_api") {
        add("qsl".into());
    }
    match id.as_str() {
        "cloth-config2" | "cloth_config" => add("cloth-config".into()),
        "forgeconfigapiport" => add("forge-config-api-port".into()),
        "architectury" => add("architectury-api".into()),
        "geckolib3" => add("geckolib".into()),
        "mts" => add("immersive-vehicles".into()),
        _ => {}
    }
    out
}

pub(super) fn own_names(mod_id: &str) -> Vec<String> {
    let id = mod_id.trim().to_lowercase();
    let mut out = vec![id.clone()];
    let dashed = id.replace('_', "-");
    if dashed != id {
        out.push(dashed);
    }
    out.retain(|s| !s.is_empty());
    out
}

fn add_need(out: &mut Vec<DepNeed>, mut n: DepNeed) {
    if fabric_api_module(&n.id) || n.id == "qsl" {
        n.need = None;
        n.min = None;
        n.ranges.clear();
    }
    if let Some(existing) = out.iter_mut().find(|e| e.id == n.id) {
        for b in n.by.drain(..) {
            if !existing.by.contains(&b) {
                existing.by.push(b);
            }
        }
        for f in n.by_files.drain(..) {
            if !existing.by_files.contains(&f) {
                existing.by_files.push(f);
            }
        }
        if existing.have.is_none() {
            existing.have = n.have.take();
        }
        if existing.have_file.is_none() {
            existing.have_file = n.have_file.take();
        }
        if existing.need.is_none() {
            existing.need = n.need.take();
        }
        if existing.min.is_none() {
            existing.min = n.min.take();
        }
        if existing.name.is_none() {
            existing.name = n.name.take();
        }
        for r in n.ranges.drain(..) {
            if !existing.ranges.contains(&r) {
                existing.ranges.push(r);
            }
        }
        return;
    }
    out.push(n);
}

pub(crate) fn check(jars: &[ModJar], loader: Option<&str>) -> Vec<DepNeed> {
    let quilt = loader == Some("quilt");
    let mut provided: HashMap<String, (Option<String>, String, Option<String>)> = HashMap::new();
    for j in jars {
        for p in j.info.own.iter().chain(j.info.nested.iter()) {
            provided.entry(p.id.to_ascii_lowercase()).or_insert((p.version.clone(), j.file.clone(), p.name.clone()));
        }
    }
    let fabric_api_present = provided.contains_key("fabric-api") || provided.contains_key("quilted_fabric_api");
    let mut out: Vec<DepNeed> = Vec::new();
    for j in jars {
        let Some(me) = j.info.own.first() else { continue };
        let by = me.name.clone().unwrap_or_else(|| me.id.clone());
        let Some(source) = j.info.read_by(loader) else { continue };
        for w in j.info.wants.iter().filter(|w| w.source == source) {
            let id = w.id.to_ascii_lowercase();
            if BUILT_IN.contains(&id.as_str()) {
                continue;
            }
            let range_text = w.any_of.join(" || ");
            let any = is_any(w);
            let (group, group_name) = group_of(&id, quilt);
            match provided.get(&id) {
                Some((Some(version), file, name)) if !want_ok(w, version) => {
                    let n = DepNeed {
                        id: group,
                        name: group_name.or_else(|| name.clone()),
                        need: Some(range_text.clone()),
                        min: w.any_of.first().and_then(|r| minimum(r, w.flavor == Flavor::Maven)),
                        have: Some(version.clone()),
                        have_file: Some(file.clone()),
                        by: vec![by.clone()],
                        by_files: vec![j.file.clone()],
                        ranges: vec![(range_text, w.flavor == Flavor::Maven)],
                    };
                    add_need(&mut out, n);
                }
                Some(_) => {}
                None => {
                    if fabric_api_present && fabric_api_module(&id) {
                        continue;
                    }
                    let n = DepNeed {
                        id: group,
                        name: group_name,
                        need: (!any).then(|| range_text.clone()),
                        min: if any { None } else { w.any_of.first().and_then(|r| minimum(r, w.flavor == Flavor::Maven)) },
                        have: None,
                        have_file: None,
                        by: vec![by.clone()],
                        by_files: vec![j.file.clone()],
                        ranges: if any { Vec::new() } else { vec![(range_text, w.flavor == Flavor::Maven)] },
                    };
                    add_need(&mut out, n);
                }
            }
        }
    }
    out
}

pub(crate) fn merge(into: &mut Vec<DepNeed>, more: Vec<DepNeed>) {
    for n in more {
        add_need(into, n);
    }
}

pub(crate) fn from_log(dep_id: &str, dep_name: Option<String>, need: Option<String>, have: Option<String>, by: Option<String>, quilt: bool) -> DepNeed {
    let (group, group_name) = group_of(dep_id, quilt);
    let range = need.as_deref().map(log_range).filter(|r| !r.is_empty() && r != "*");
    let maven = range.as_deref().is_some_and(|r| r.starts_with(['[', '(']));
    DepNeed {
        id: group,
        name: group_name.or(dep_name),
        min: range.as_deref().and_then(|r| minimum(r, maven)),
        need: range.clone(),
        have,
        have_file: None,
        by: by.into_iter().collect(),
        by_files: Vec::new(),
        ranges: range.into_iter().map(|r| (r, maven)).collect(),
    }
}

fn log_range(need: &str) -> String {
    let n = need.trim().trim_start_matches("version").trim();
    if let Some(v) = n.strip_suffix("or later") {
        return format!(">={}", v.trim());
    }
    if let Some(v) = n.strip_suffix("or earlier") {
        return format!("<={}", v.trim());
    }
    if let Some(v) = n.strip_suffix("or newer") {
        return format!(">={}", v.trim());
    }
    n.to_string()
}
