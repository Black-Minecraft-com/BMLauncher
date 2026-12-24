
use std::cmp::Ordering;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use reqwest::Client;
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::console_bus;
use crate::launcher::forge_client_jar;
use crate::launcher::forge_maven;

fn path_unix_lower(p: &Path) -> String {
    p.display().to_string().replace('\\', "/").to_lowercase()
}

fn path_unix(p: &Path) -> String {
    p.display().to_string().replace('\\', "/")
}

fn parse_digit_chunk(s: &str) -> i32 {
    let digits: String = s.chars().filter(|c| c.is_ascii_digit()).collect();
    digits.parse().unwrap_or(0)
}

fn mc_compare(a: &str, b: &str) -> Ordering {
    let pa: Vec<&str> = a.split('.').collect();
    let pb: Vec<&str> = b.split('.').collect();
    let n = pa.len().max(pb.len());
    for i in 0..n {
        let ai = pa.get(i).map(|s| parse_digit_chunk(s)).unwrap_or(0);
        let bi = pb.get(i).map(|s| parse_digit_chunk(s)).unwrap_or(0);
        match ai.cmp(&bi) {
            Ordering::Equal => {}
            o => return o,
        }
    }
    Ordering::Equal
}

fn mc_compare_path_token(a: &str, b: &str) -> Ordering {
    mc_compare(a, b)
}

pub fn dedup_gson(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    const GSON_MARKER: &str = "/com/google/code/gson/gson/";
    let mut best: Option<(String, PathBuf)> = None;
    for p in &jars {
        let sl = path_unix_lower(p);
        let Some(i) = sl.find(GSON_MARKER) else {
            continue;
        };
        let tail = &sl[i + GSON_MARKER.len()..];
        let parts: Vec<&str> = tail.split('/').collect();
        if parts.is_empty() {
            continue;
        }
        let ver = parts[0].to_string();
        if best.as_ref().map_or(true, |(bv, _)| mc_compare_path_token(&ver, bv) == Ordering::Greater)
        {
            best = Some((ver, p.clone()));
        }
    }
    let Some((_, best_p)) = best else {
        return jars;
    };
    let mut out = Vec::new();
    for p in jars {
        if !path_unix_lower(&p).contains(GSON_MARKER) {
            out.push(p);
        }
    }
    out.push(best_p);
    out
}

pub fn dedup_asm(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    const ASM_MARKER: &str = "/org/ow2/asm/";
    let mut best: HashMap<String, (String, PathBuf)> = HashMap::new();
    for p in &jars {
        let sl = path_unix_lower(p);
        let Some(i) = sl.find(ASM_MARKER) else {
            continue;
        };
        let tail = &sl[i + ASM_MARKER.len()..];
        let parts: Vec<&str> = tail.split('/').collect();
        if parts.len() < 3 {
            continue;
        }
        let artifact = parts[0].to_string();
        let ver = parts[1].to_string();
        let replace = match best.get(&artifact) {
            None => true,
            Some((cur_ver, _)) => mc_compare_path_token(&ver, cur_ver) == Ordering::Greater,
        };
        if replace {
            best.insert(artifact, (ver, p.clone()));
        }
    }
    let mut out = Vec::new();
    for p in jars {
        if !path_unix_lower(&p).contains(ASM_MARKER) {
            out.push(p);
        }
    }
    for (_, (_, bp)) in best {
        out.push(bp);
    }
    out
}

pub fn dedup_asm_gson_classpath(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    dedup_asm(dedup_gson(jars))
}

pub fn dedup_net_fabric_sponge_mixin(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    const MARKER: &str = "/net/fabricmc/sponge-mixin/";
    let mut best: Option<(String, PathBuf)> = None;
    for p in &jars {
        let sl = path_unix_lower(p);
        let Some(i) = sl.find(MARKER) else {
            continue;
        };
        let tail = &sl[i + MARKER.len()..];
        let parts: Vec<&str> = tail.split('/').collect();
        if parts.is_empty() {
            continue;
        }
        let ver = parts[0].to_string();
        if best.as_ref().map_or(true, |(bv, _)| mc_compare_path_token(&ver, bv) == Ordering::Greater)
        {
            best = Some((ver, p.clone()));
        }
    }
    let Some((_, best_p)) = best else {
        return jars;
    };
    let mut out = Vec::new();
    for p in jars {
        if !path_unix_lower(&p).contains(MARKER) {
            out.push(p);
        }
    }
    out.push(best_p);
    out
}

pub fn dedup_org_spongepowered_mixin_coordinator(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    const MARKER: &str = "/org/spongepowered/mixin/mixin/";
    let mut best: Option<(String, PathBuf)> = None;
    for p in &jars {
        let sl = path_unix_lower(p);
        let Some(i) = sl.find(MARKER) else {
            continue;
        };
        let tail = &sl[i + MARKER.len()..];
        let parts: Vec<&str> = tail.split('/').collect();
        if parts.is_empty() {
            continue;
        }
        let ver = parts[0].to_string();
        if best.as_ref().map_or(true, |(bv, _)| mc_compare_path_token(&ver, bv) == Ordering::Greater)
        {
            best = Some((ver, p.clone()));
        }
    }
    let Some((_, best_p)) = best else {
        return jars;
    };
    let mut out = Vec::new();
    for p in jars {
        if !path_unix_lower(&p).contains(MARKER) {
            out.push(p);
        }
    }
    out.push(best_p);
    out
}

fn classpath_has_net_fabric_sponge_mixin(jars: &[PathBuf]) -> bool {
    jars
        .iter()
        .any(|p| path_unix_lower(p).contains("/net/fabricmc/sponge-mixin/"))
}

fn strip_org_spongepowered_mixin_if_fabric_sponge_present(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    const ORG_MIXIN: &str = "/org/spongepowered/mixin/mixin/";
    if !classpath_has_net_fabric_sponge_mixin(&jars) {
        return jars;
    }
    jars.into_iter()
        .filter(|p| !path_unix_lower(p).contains(ORG_MIXIN))
        .collect()
}

pub fn dedup_fabric_quilt_classpath(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    let jars = dedup_net_fabric_sponge_mixin(jars);
    let jars = strip_org_spongepowered_mixin_if_fabric_sponge_present(jars);
    let jars = dedup_org_spongepowered_mixin_coordinator(jars);
    dedup_asm(dedup_gson(jars))
}

fn is_forge_wrapper_jar_path(p: &Path) -> bool {
    let s = path_unix_lower(p);
    s.contains("/io/github/zekerzhayard/") || s.contains("forgewrapper")
}

fn classpath_has_forge_client_jar(jars: &[PathBuf]) -> bool {
    jars.iter().any(|p| {
        let s = path_unix(p);
        s.contains("/net/minecraftforge/forge/") && s.ends_with("-client.jar")
    })
}

fn classpath_has_forge_universal_jar(jars: &[PathBuf]) -> bool {
    jars.iter().any(|p| {
        let s = path_unix(p);
        s.contains("/net/minecraftforge/forge/") && s.ends_with("-universal.jar")
    })
}

fn client_jar_carries_jopt(jars: &[PathBuf]) -> bool {
    jars.iter().filter(|p| path_unix(p).contains("/net/minecraftforge/forge/")).any(|p| {
        std::fs::File::open(p)
            .ok()
            .and_then(|file| zip::ZipArchive::new(file).ok())
            .is_some_and(|jar| jar.file_names().flatten().any(|name| name.starts_with("joptsimple/")))
    })
}

fn is_jopt_simple_path(p: &Path) -> bool {
    path_unix(p).contains("/net/sf/jopt-simple/jopt-simple/")
}

fn is_jopt_504_path(p: &Path) -> bool {
    path_unix(p).contains("/net/sf/jopt-simple/jopt-simple/5.0.4/")
}

fn is_jopt_603_path(p: &Path) -> bool {
    path_unix(p).contains("/net/sf/jopt-simple/jopt-simple/6.0-alpha-3/")
}

fn classpath_has_jopt_504(jars: &[PathBuf]) -> bool {
    jars.iter().any(|p| is_jopt_504_path(p.as_path()))
}

const JOPT_SIMPLE_REL: &str = "net/sf/jopt-simple/jopt-simple/5.0.4/jopt-simple-5.0.4.jar";
const MAVEN_CENTRAL: &str = "https://repo1.maven.org/maven2/";

async fn ensure_maven_jar(client: &Client, rel_from_maven_root: &str, dest: &Path) -> Result<(), String> {
    if dest.is_file() {
        return Ok(());
    }
    let url = format!("{}{}", MAVEN_CENTRAL, rel_from_maven_root.replace('\\', "/"));
    let bytes = crate::launcher::haul::plain(client, &url).await?;
    crate::launcher::whole_file::save(dest, &bytes).await
}

fn libraries_subpath(libs: &Path, rel_unix: &str) -> PathBuf {
    rel_unix
        .split('/')
        .fold(libs.to_path_buf(), |acc, seg| acc.join(seg))
}

async fn ensure_jopt_simple_504_on_classpath(
    app: &AppHandle,
    client: &Client,
    game_dir: &Path,
    cp: &mut Vec<PathBuf>,
) -> Result<(), String> {
    let jar = libraries_subpath(&game_dir.join("libraries"), JOPT_SIMPLE_REL);
    ensure_maven_jar(client, JOPT_SIMPLE_REL, &jar).await?;
    console_bus::push(
        app,
        format!("Forge CP: jopt-simple-5.0.4 → {}", jar.display()),
    );
    cp.push(jar);
    Ok(())
}

fn forge_mc_modlauncher_era_for_pinned_log4j(mc_base_id: &str) -> bool {
    mc_compare(mc_base_id, "1.13") != Ordering::Less && mc_compare(mc_base_id, "1.17") == Ordering::Less
}

fn log4j_maven_jar_path(p: &Path) -> bool {
    path_unix(p).contains("/org/apache/logging/log4j/")
}

fn log4j_maven_sort_key(p: &Path) -> i32 {
    let n = p.file_name().and_then(|x| x.to_str()).unwrap_or("").to_lowercase();
    if n.contains("log4j-api") {
        0
    } else if n.contains("log4j-core") {
        1
    } else {
        2
    }
}

const LOG4J_API_REL: &str = "org/apache/logging/log4j/log4j-api/2.11.2/log4j-api-2.11.2.jar";
const LOG4J_CORE_REL: &str = "org/apache/logging/log4j/log4j-core/2.11.2/log4j-core-2.11.2.jar";

async fn pinned_log4j_2112_for_legacy_forge(
    client: &Client,
    jars: Vec<PathBuf>,
    game_dir: &Path,
    mc_base_id: &str,
) -> Result<Vec<PathBuf>, String> {
    if !forge_mc_modlauncher_era_for_pinned_log4j(mc_base_id) {
        return Ok(jars);
    }
    let libs = game_dir.join("libraries");
    let mut out: Vec<PathBuf> = jars
        .into_iter()
        .filter(|p| !log4j_maven_jar_path(p))
        .collect();
    let api = libraries_subpath(&libs, LOG4J_API_REL);
    let core = libraries_subpath(&libs, LOG4J_CORE_REL);
    ensure_maven_jar(client, LOG4J_API_REL, &api).await?;
    ensure_maven_jar(client, LOG4J_CORE_REL, &core).await?;
    out.push(api);
    out.push(core);
    Ok(out)
}

fn prune_forge_classpath_runtime(jars: Vec<PathBuf>) -> Vec<PathBuf> {
    jars.into_iter()
        .filter(|p| !is_gradle_install_classpath_noise(p))
        .collect()
}

fn is_gradle_install_classpath_noise(p: &Path) -> bool {
    let s = path_unix_lower(p);
    if s.ends_with("-installer.jar") && s.contains("/net/minecraftforge/forge/") {
        return true;
    }
    if s.contains("/net/minecraftforge/forgedownload/")
        || s.contains("/net/minecraftforge/forgedaemon/")
    {
        return true;
    }
    if s.contains("/net/minecraftforge/forgeautorenamingtool/") {
        return true;
    }
    if s.contains("/net/minecraftforge/binarypatcher/")
        || s.contains("/net/minecraftforge/installertools/")
    {
        return true;
    }
    s.contains("/com/nothome/javaxdelta/")
        || s.contains("/com/github/jponge/lzma-java/")
        || s.contains("/de/siegmar/fastcsv/")
}

fn dedup_jopt_simple(jars: Vec<PathBuf>, forge_universal_or_client: bool) -> Vec<PathBuf> {
    const MARKER: &str = "/net/sf/jopt-simple/jopt-simple/";
    const JOPT_OK: &str = "5.0.4";
    if forge_universal_or_client {
        let best504 = jars.iter().find(|p| is_jopt_504_path(p)).cloned();
        if let Some(j) = best504 {
            let mut out: Vec<PathBuf> = jars
                .into_iter()
                .filter(|p| !is_jopt_simple_path(p))
                .collect();
            out.push(j);
            return out;
        }
        return jars
            .into_iter()
            .filter(|p| !is_jopt_simple_path(p))
            .collect();
    }
    let mut best_504: Option<PathBuf> = None;
    let mut best_non_broken: Option<(String, PathBuf)> = None;
    let mut fallback: Option<PathBuf> = None;
    for p in &jars {
        let sl = path_unix_lower(p);
        let Some(i) = sl.find(MARKER) else {
            continue;
        };
        let tail = &sl[i + MARKER.len()..];
        let parts: Vec<&str> = tail.split('/').collect();
        if parts.is_empty() {
            continue;
        }
        let ver = parts[0].to_string();
        fallback = Some(p.clone());
        if ver == JOPT_OK {
            best_504 = Some(p.clone());
            break;
        }
        let replace = best_non_broken
            .as_ref()
            .map_or(true, |(bv, _)| mc_compare_path_token(&ver, bv) == Ordering::Greater);
        if replace {
            best_non_broken = Some((ver, p.clone()));
        }
    }
    let best = best_504
        .or_else(|| best_non_broken.map(|(_, p)| p))
        .or(fallback);
    let Some(best) = best else {
        return jars
            .into_iter()
            .filter(|p| !path_unix_lower(&p).contains(MARKER))
            .collect();
    };
    let mut out: Vec<PathBuf> = Vec::new();
    for p in jars {
        if !path_unix_lower(&p).contains(MARKER) {
            out.push(p);
        }
    }
    out.push(best);
    out
}

fn forge_classpath_with_jopt_first(
    cp: Vec<PathBuf>,
    game_dir: &Path,
    forge_universal_or_client: bool,
    mc_base_id: &str,
) -> Vec<PathBuf> {
    let mut jopt: Option<PathBuf> = cp.iter().find(|p| is_jopt_504_path(p)).cloned();
    if jopt.is_none() && !forge_universal_or_client {
        jopt = cp.iter().find(|p| is_jopt_simple_path(p)).cloned();
    }
    if jopt.is_none() {
        let canonical = libraries_subpath(&game_dir.join("libraries"), JOPT_SIMPLE_REL);
        if canonical.is_file() {
            jopt = Some(canonical);
        }
    }
    let Some(jopt) = jopt else {
        return cp;
    };
    let log4j_head = forge_mc_modlauncher_era_for_pinned_log4j(mc_base_id);
    let mut log_jars: Vec<PathBuf> = Vec::new();
    let mut out: Vec<PathBuf> = Vec::new();
    out.push(jopt.clone());
    for p in cp {
        if paths_equalish(&p, &jopt) {
            continue;
        }
        if log4j_head && log4j_maven_jar_path(&p) {
            log_jars.push(p);
            continue;
        }
        out.push(p);
    }
    if !log_jars.is_empty() {
        log_jars.sort_by_key(|p| log4j_maven_sort_key(p));
        let mut merged = Vec::with_capacity(out.len() + log_jars.len());
        merged.push(out[0].clone());
        merged.extend(log_jars);
        merged.extend(out.into_iter().skip(1));
        out = merged;
    }
    out
}

fn paths_equalish(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => a == b,
    }
}

pub fn forge_bootstrap_artifacts_present(game_dir: &Path) -> bool {
    let dir = game_dir
        .join("libraries")
        .join("net")
        .join("minecraftforge")
        .join("bootstrap");
    if !dir.is_dir() {
        return false;
    }
    let mut stack = vec![(dir, 0usize)];
    while let Some((p, depth)) = stack.pop() {
        if depth > 6 {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&p) else {
            continue;
        };
        for ent in rd.flatten() {
            let path = ent.path();
            if path.is_dir() {
                stack.push((path, depth + 1));
            } else if is_forge_bootstrap_module_jar(&path) {
                return true;
            }
        }
    }
    false
}

fn is_forge_bootstrap_module_jar(p: &Path) -> bool {
    let Some(name) = p.file_name().and_then(|x| x.to_str()) else {
        return false;
    };
    let n = name.to_lowercase();
    n.ends_with(".jar") && n.starts_with("bootstrap")
}

pub async fn resolve_forge_runtime(
    app: &AppHandle,
    client: &Client,
    game_dir: &Path,
    minecraft_base_version: &str,
    merged_downloaded: Vec<PathBuf>,
    prism_forge_wrapper_launch: bool,
) -> Result<Vec<PathBuf>, String> {
    let mut cp: Vec<PathBuf> = merged_downloaded;
    if !prism_forge_wrapper_launch {
        cp.retain(|p| !is_forge_wrapper_jar_path(p));
    }
    let forge_has_client = classpath_has_forge_client_jar(&cp);
    let forge_universal = classpath_has_forge_universal_jar(&cp);
    let forge_universal_or_client = forge_universal || forge_has_client;

    console_bus::push(
        app,
        format!(
            "[FORGE-CP] forgeHasClientJar={} forgeUniversalOrClient={}",
            forge_has_client, forge_universal_or_client
        ),
    );

    let jopt_inside = !prism_forge_wrapper_launch && client_jar_carries_jopt(&cp);
    if jopt_inside {
        cp.retain(|p| !is_jopt_simple_path(p));
    } else {
        cp.retain(|p| !is_jopt_603_path(p));
        cp.retain(|p| !is_jopt_simple_path(p) || is_jopt_504_path(p));
        if !classpath_has_jopt_504(&cp) {
            ensure_jopt_simple_504_on_classpath(app, client, game_dir, &mut cp).await?;
        }
    }

    let mut after = dedup_asm(dedup_gson(cp));
    after = pinned_log4j_2112_for_legacy_forge(client, after, game_dir, minecraft_base_version).await?;
    after = prune_forge_classpath_runtime(after);
    after = dedup_jopt_simple(after, forge_universal_or_client);

    let mut cp_ordered = after;
    if !jopt_inside {
        cp_ordered = forge_classpath_with_jopt_first(
            cp_ordered,
            game_dir,
            forge_universal_or_client,
            minecraft_base_version,
        );
        if !classpath_has_jopt_504(&cp_ordered) {
            let mut fix = cp_ordered;
            ensure_jopt_simple_504_on_classpath(app, client, game_dir, &mut fix).await?;
            cp_ordered = forge_classpath_with_jopt_first(
                fix,
                game_dir,
                forge_universal_or_client,
                minecraft_base_version,
            );
        }
    }

    for p in &cp_ordered {
        let s = path_unix_lower(p);
        if s.contains("/jopt-simple/")
            || (s.contains("/net/minecraftforge/forge/") && s.ends_with("-client.jar"))
        {
            console_bus::push(app, format!("[FORGE-CP]   entry: {}", p.display()));
        }
    }
    console_bus::push(app, "[FORGE-CP] FINAL classpath jopt entries:");
    for p in &cp_ordered {
        if path_unix_lower(p).contains("/jopt-simple/") {
            console_bus::push(app, format!("[FORGE-CP]   FINAL: {}", p.display()));
        }
    }

    let mut abs: Vec<PathBuf> = Vec::with_capacity(cp_ordered.len());
    for p in cp_ordered {
        abs.push(p.canonicalize().unwrap_or(p));
    }
    Ok(abs)
}

pub fn inject_forge_patched_client_if_absent(
    app: &AppHandle,
    game_dir: &Path,
    ver: &Value,
    cp: &mut Vec<PathBuf>,
) {
    if classpath_has_forge_client_jar(cp) {
        return;
    }
    let fid = forge_maven::full_forge_id_from_version_json(ver).or_else(|| {
        forge_client_jar::discover_forge_full_id_with_usable_client(game_dir)
    });
    let Some(fid) = fid else {
        return;
    };
    let p = forge_maven::forge_patched_client_jar_path(game_dir, &fid);
    if !forge_client_jar::patched_forge_client_jar_usable(&p) {
        return;
    }
    if cp.iter().any(|x| paths_equalish(x, &p)) {
        return;
    }
    console_bus::push(
        app,
        format!("Forge CP: добавлен forge-client ({})", p.display()),
    );
    cp.push(p.canonicalize().unwrap_or(p));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn client(name: &str, class: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bm-forge-cp-{}-{name}", std::process::id())).join("net/minecraftforge/forge/1.20.1-47.4.29");
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("forge-1.20.1-47.4.29-client.jar");
        let mut jar = zip::ZipWriter::new(std::fs::File::create(&file).unwrap());
        jar.start_file(class, zip::write::SimpleFileOptions::default()).unwrap();
        jar.write_all(b"x").unwrap();
        jar.finish().unwrap();
        file
    }

    #[test]
    fn jopt_is_dropped_only_when_the_client_already_has_it() {
        let plain = client("plain", "net/minecraft/client/Minecraft.class");
        let fat = client("fat", "joptsimple/OptionParser.class");
        assert!(!client_jar_carries_jopt(&[plain]));
        assert!(client_jar_carries_jopt(&[fat]));
        assert!(!client_jar_carries_jopt(&[PathBuf::from("/net/minecraftforge/forge/missing-client.jar")]));
    }
}
