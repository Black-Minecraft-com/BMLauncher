use std::io::{Read, Seek};

use serde_json::Value;

use super::model::{Flavor, JarInfo, Provided, Source, Want};

pub(super) const JAR_VERSION: &str = "${file.jarVersion}";

pub(super) fn read_text<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<String> {
    let mut e = zip.by_name(name).ok()?;
    let mut s = String::new();
    e.read_to_string(&mut s).ok()?;
    Some(s)
}

pub(super) fn read_bytes<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Option<Vec<u8>> {
    let mut e = zip.by_name(name).ok()?;
    let mut b = Vec::new();
    e.read_to_end(&mut b).ok()?;
    Some(b)
}

fn real_version(v: Option<&str>) -> Option<String> {
    v.map(str::trim).filter(|v| !v.is_empty() && !v.contains("${")).map(str::to_string)
}

fn string_list(v: &Value) -> Vec<String> {
    match v {
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect(),
        _ => Vec::new(),
    }
}

fn fabric_wants(list: &Value) -> Vec<Want> {
    let one = |(dep, range): (&String, &Value)| {
        let mut any_of = string_list(range);
        if any_of.is_empty() {
            any_of.push("*".into());
        }
        Want { id: dep.clone(), any_of, flavor: Flavor::Semver, source: Source::Fabric }
    };
    list.as_object().into_iter().flatten().map(one).collect()
}

fn quilt_wants(list: &Value) -> Vec<Want> {
    let one = |d: &Value| match d {
        Value::String(s) => Some(Want { id: s.clone(), any_of: vec!["*".into()], flavor: Flavor::Semver, source: Source::Quilt }),
        Value::Object(_) if d["optional"].as_bool() != Some(true) => {
            let id = d["id"].as_str()?;
            let id = id.rsplit(':').next().unwrap_or(id).to_string();
            Some(Want { id, any_of: quilt_versions(&d["versions"]), flavor: Flavor::Semver, source: Source::Quilt })
        }
        _ => None,
    };
    list.as_array().into_iter().flatten().filter_map(one).collect()
}

pub(super) fn fabric_json(v: &Value, info: &mut JarInfo, top: bool) -> Vec<String> {
    let Some(id) = v["id"].as_str() else {
        return Vec::new();
    };
    if top {
        info.sources.push(Source::Fabric);
    }
    let version = real_version(v["version"].as_str());
    let name = v["name"].as_str().map(str::to_string);
    let list = if top { &mut info.own } else { &mut info.nested };
    list.push(Provided { id: id.to_string(), name, version: version.clone() });
    for p in string_list(&v["provides"]) {
        list.push(Provided { id: p, name: None, version: version.clone() });
    }
    if top {
        info.wants.extend(fabric_wants(&v["depends"]));
        info.breaks.extend(fabric_wants(&v["breaks"]));
    }
    v["jars"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|j| j["file"].as_str().map(str::to_string))
        .collect()
}

fn quilt_versions(v: &Value) -> Vec<String> {
    match v {
        Value::Null => vec!["*".into()],
        Value::String(s) => vec![s.clone()],
        Value::Array(a) => vec![a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join(" ")],
        Value::Object(o) => {
            if let Some(any) = o.get("any") {
                string_list(any)
            } else if let Some(all) = o.get("all") {
                vec![string_list(all).join(" ")]
            } else {
                vec!["*".into()]
            }
        }
        _ => vec!["*".into()],
    }
}

pub(super) fn quilt_json(v: &Value, info: &mut JarInfo, top: bool) -> Vec<String> {
    let ql = &v["quilt_loader"];
    let Some(id) = ql["id"].as_str() else {
        return Vec::new();
    };
    if top {
        info.sources.push(Source::Quilt);
    }
    let version = real_version(ql["version"].as_str());
    let name = ql["metadata"]["name"].as_str().map(str::to_string);
    let list = if top { &mut info.own } else { &mut info.nested };
    list.push(Provided { id: id.to_string(), name, version: version.clone() });
    for p in ql["provides"].as_array().into_iter().flatten() {
        let (pid, pv) = match p {
            Value::String(s) => (Some(s.clone()), version.clone()),
            Value::Object(_) => (p["id"].as_str().map(str::to_string), real_version(p["version"].as_str()).or_else(|| version.clone())),
            _ => (None, None),
        };
        if let Some(pid) = pid {
            list.push(Provided { id: pid, name: None, version: pv });
        }
    }
    if top {
        info.wants.extend(quilt_wants(&ql["depends"]));
        info.breaks.extend(quilt_wants(&ql["breaks"]));
    }
    ql["jars"].as_array().into_iter().flatten().filter_map(|j| j.as_str().map(str::to_string)).collect()
}

fn toml_value(line: &str) -> Option<String> {
    let rest = line[line.find('=')? + 1..].trim();
    if let Some(body) = rest.strip_prefix('"').or_else(|| rest.strip_prefix('\'')) {
        let q = rest.chars().next()?;
        return Some(body[..body.find(q)?].to_string());
    }
    Some(rest.split('#').next().unwrap_or("").trim().to_string())
}

fn toml_key(line: &str) -> &str {
    line.split('=').next().unwrap_or("").trim()
}

#[derive(Default)]
struct TomlDep {
    id: Option<String>,
    range: Option<String>,
    required: Option<bool>,
    forbidden: bool,
    client: bool,
}

pub(super) fn implementation_version(manifest: &str) -> Option<String> {
    let joined = manifest.replace("\r\n", "\n").replace("\n ", "");
    let found = joined.lines().find_map(|l| l.strip_prefix("Implementation-Version:"))?;
    real_version(Some(found))
}

pub(super) fn forge_toml(text: &str, info: &mut JarInfo, top: bool, source: Source, jar_version: Option<&str>) {
    if top {
        info.sources.push(source);
    }
    let mut section = "";
    let mut current: Option<usize> = None;
    let mut deps: Vec<TomlDep> = Vec::new();
    for raw in text.lines() {
        let t = raw.trim();
        if t.starts_with("[[") {
            current = None;
            section = if t.starts_with("[[mods]]") {
                "mods"
            } else if t.starts_with("[[dependencies") {
                deps.push(TomlDep { client: true, ..Default::default() });
                "deps"
            } else {
                ""
            };
            continue;
        }
        if t.starts_with('[') {
            section = "";
            continue;
        }
        let key = toml_key(t);
        match section {
            "mods" => {
                let list = if top { &mut info.own } else { &mut info.nested };
                if key == "modId" {
                    if let Some(id) = toml_value(t) {
                        list.push(Provided { id, name: None, version: None });
                        current = Some(list.len() - 1);
                    }
                } else if let Some(i) = current {
                    if key == "displayName" {
                        list[i].name = toml_value(t);
                    } else if key == "version" {
                        let value = toml_value(t);
                        list[i].version = if value.as_deref().map(str::trim) == Some(JAR_VERSION) {
                            jar_version.map(str::to_string)
                        } else {
                            real_version(value.as_deref())
                        };
                    }
                }
            }
            "deps" => {
                let Some(d) = deps.last_mut() else { continue };
                match key {
                    "modId" => d.id = toml_value(t),
                    "versionRange" => d.range = toml_value(t),
                    "mandatory" => d.required = toml_value(t).map(|v| v == "true"),
                    "type" => {
                        let value = toml_value(t).unwrap_or_default();
                        d.required = Some(value.eq_ignore_ascii_case("required"));
                        d.forbidden = value.eq_ignore_ascii_case("incompatible");
                    }
                    "side" => d.client = !toml_value(t).is_some_and(|v| v.eq_ignore_ascii_case("server")),
                    _ => {}
                }
            }
            _ => {}
        }
    }
    if top {
        for d in deps {
            if !(d.required == Some(true) || d.forbidden) || !d.client {
                continue;
            }
            let Some(id) = d.id else { continue };
            let range = d.range.filter(|r| !r.trim().is_empty()).unwrap_or_else(|| "*".into());
            let list = if d.forbidden { &mut info.breaks } else { &mut info.wants };
            list.push(Want { id, any_of: vec![range], flavor: Flavor::Maven, source });
        }
    }
}
