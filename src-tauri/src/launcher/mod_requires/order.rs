use super::jar::ModJar;
use super::model::{BUILT_IN, JarInfo, Provided, Want};
use super::needs::fabric_api_module;
use super::ranges::{is_any, want_ok};

pub(crate) struct Clash {
    pub(crate) id: String,
    pub(crate) file: String,
    pub(crate) with: String,
}

pub(crate) struct Misfit {
    pub(crate) id: String,
    pub(crate) file: String,
    pub(crate) need: String,
}

fn active<'a>(list: &'a [Want], info: &JarInfo, loader: Option<&str>) -> impl Iterator<Item = &'a Want> + use<'a> {
    let source = info.read_by(loader);
    list.iter().filter(move |w| Some(w.source) == source)
}

fn gives(jar: &ModJar, id: &str) -> bool {
    jar.info.own.iter().chain(&jar.info.nested).any(|p| p.id.eq_ignore_ascii_case(id))
}

pub(crate) fn clashes(jars: &[ModJar], loader: Option<&str>) -> Vec<Clash> {
    let mut out = Vec::new();
    for j in jars {
        let Some(me) = j.info.own.first() else { continue };
        for w in active(&j.info.breaks, &j.info, loader) {
            let hit = |p: &Provided| p.id.eq_ignore_ascii_case(&w.id) && p.version.as_deref().map_or(is_any(w), |v| want_ok(w, v));
            let unwanted = jars.iter().filter(|o| o.file != j.file && o.info.own.iter().any(hit));
            out.extend(unwanted.map(|o| Clash { id: w.id.clone(), file: o.file.clone(), with: me.id.clone() }));
        }
    }
    out
}

pub(crate) fn misfits(jars: &[ModJar], loader: Option<&str>, game: &str) -> Vec<Misfit> {
    if game.is_empty() || !game.chars().all(|c| c.is_ascii_digit() || c == '.') {
        return Vec::new();
    }
    let mut out = Vec::new();
    for j in jars {
        let Some(me) = j.info.own.first() else { continue };
        if let Some(w) = active(&j.info.wants, &j.info, loader).find(|w| w.id == "minecraft" && !want_ok(w, game)) {
            out.push(Misfit { id: me.id.clone(), file: j.file.clone(), need: w.any_of.join(" || ") });
        }
    }
    out
}

fn wanted_ids<'a>(jar: &'a ModJar, loader: Option<&str>) -> impl Iterator<Item = &'a str> + use<'a> {
    active(&jar.info.wants, &jar.info, loader).map(|w| w.id.as_str()).filter(|id| !BUILT_IN.contains(id))
}

pub(crate) fn needed_files(jars: &[ModJar], loader: Option<&str>) -> Vec<String> {
    let wanted: Vec<&str> = jars.iter().flat_map(|j| wanted_ids(j, loader)).collect();
    let needed = |j: &&ModJar| j.info.own.iter().any(|p| wanted.iter().any(|w| w.eq_ignore_ascii_case(&p.id)));
    jars.iter().filter(needed).map(|j| j.file.clone()).collect()
}

pub(crate) fn dependents(jars: &[ModJar], loader: Option<&str>, file: &str) -> Vec<String> {
    let mut off: Vec<&str> = vec![file];
    loop {
        let stays = |id: &str| jars.iter().any(|j| !off.contains(&j.file.as_str()) && gives(j, id));
        let goes = |id: &str| jars.iter().any(|j| off.contains(&j.file.as_str()) && gives(j, id));
        let next = jars.iter().find(|j| !off.contains(&j.file.as_str()) && wanted_ids(j, loader).any(|id| goes(id) && !stays(id)));
        let Some(next) = next else { break };
        off.push(&next.file);
    }
    off.into_iter().skip(1).map(str::to_string).collect()
}

pub(crate) fn name_in(jars: &[ModJar], file: &str) -> Option<String> {
    let me = jars.iter().find(|j| j.file == file)?.info.own.first()?;
    Some(me.name.clone().unwrap_or_else(|| me.id.clone()))
}

pub(crate) fn is_fabric_api(jars: &[ModJar], file: &str) -> bool {
    jars.iter().filter(|j| j.file == file).filter_map(|j| j.info.own.first()).any(|p| fabric_api_module(&p.id))
}
