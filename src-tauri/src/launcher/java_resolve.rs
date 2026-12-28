use std::path::PathBuf;
use std::process::Command;

use serde::Serialize;
use serde_json::Value;

use crate::launcher::paths;

#[derive(Debug, Clone)]
pub enum JavaMajorRequirement {
    Minimum(u32),
    ExactMajor(u32),
    CompatibleOneOf(Vec<u32>),
}

pub fn requirement_summary(req: &JavaMajorRequirement) -> String {
    match req {
        JavaMajorRequirement::Minimum(m) => format!("≥{}", m),
        JavaMajorRequirement::ExactMajor(m) => format!("={} (legacy)", m),
        JavaMajorRequirement::CompatibleOneOf(list) => {
            let floor = list.iter().copied().min().unwrap_or(17);
            let mut xs: Vec<u32> = list.clone();
            xs.sort_unstable();
            xs.dedup();
            let joined = xs
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join(", ");
            format!("≥{floor} ({joined})")
        }
    }
}

fn compatible_java_floor(list: &[u32]) -> Option<u32> {
    list.iter().copied().min()
}

pub(crate) fn bundled_java_exact_major(want: u32, intel: bool) -> Option<PathBuf> {
    let root = paths::launcher_java_vers_root().ok()?;
    let preferred = root
        .join(format!("java{want}"))
        .join("bin")
        .join(paths::java_bin_filename());
    if !intel && preferred.is_file() {
        if probe_java_major(&preferred) == Some(want) {
            return Some(preferred);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    let rd = std::fs::read_dir(&root).ok()?;
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if crate::launcher::java_runtime::parse_runtime_key(&name).is_none() {
            continue;
        }
        if crate::launcher::java_runtime::is_intel_key(&name) != intel {
            continue;
        }
        let exe = e.path().join("bin").join(paths::java_bin_filename());
        if !exe.is_file() {
            continue;
        }
        if probe_java_major(&exe) == Some(want) {
            candidates.push(exe);
        }
    }
    candidates.sort();
    candidates.into_iter().next()
}

pub(crate) fn bundled_java_meeting_floor(floor: u32, intel: bool) -> Option<PathBuf> {
    let root = paths::launcher_java_vers_root().ok()?;
    let preferred = root
        .join(format!("java{floor}"))
        .join("bin")
        .join(paths::java_bin_filename());
    if !intel && preferred.is_file() {
        if let Some(m) = probe_java_major(&preferred) {
            if m >= floor {
                return Some(preferred);
            }
        }
    }

    let mut candidates: Vec<(u32, PathBuf)> = Vec::new();
    let rd = std::fs::read_dir(&root).ok()?;
    for e in rd.flatten() {
        let Ok(ft) = e.file_type() else {
            continue;
        };
        if !ft.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if crate::launcher::java_runtime::parse_runtime_key(&name).is_none() {
            continue;
        }
        if crate::launcher::java_runtime::is_intel_key(&name) != intel {
            continue;
        }
        let exe = e.path().join("bin").join(paths::java_bin_filename());
        if !exe.is_file() {
            continue;
        }
        if let Some(m) = probe_java_major(&exe) {
            if m >= floor {
                candidates.push((m, exe));
            }
        }
    }
    candidates.sort_by_key(|(m, _)| *m);
    candidates.first().map(|(_, p)| p.clone())
}

fn compatible_java_majors_from_manifest(ver: &Value) -> Option<Vec<u32>> {
    let arr = ver.get("compatibleJavaMajors")?.as_array()?;
    let mut out: Vec<u32> = arr
        .iter()
        .filter_map(|x| x.as_u64().map(|u| u as u32))
        .collect();
    if out.is_empty() {
        return None;
    }
    out.sort_unstable();
    out.dedup();
    out.sort_by(|a, b| b.cmp(a));
    Some(out)
}

fn minimum_from_java_version_block(ver: &Value, version_id: &str) -> u32 {
    ver.get("javaVersion")
        .and_then(|j| j.get("majorVersion"))
        .and_then(|v| v.as_u64())
        .map(|v| v as u32)
        .unwrap_or_else(|| fallback_java_from_version_id(version_id))
}

pub fn java_major_requirement_from_manifest(
    ver: &Value,
    version_id: &str,
    main_class: &str,
) -> JavaMajorRequirement {
    if main_class == "net.minecraft.launchwrapper.Launch" {
        return JavaMajorRequirement::ExactMajor(8);
    }
    if let Some(majors) = compatible_java_majors_from_manifest(ver) {
        return JavaMajorRequirement::CompatibleOneOf(majors);
    }
    JavaMajorRequirement::Minimum(minimum_from_java_version_block(ver, version_id))
}

pub fn requirement_floor(req: &JavaMajorRequirement) -> Option<u32> {
    match req {
        JavaMajorRequirement::Minimum(m) => Some(*m),
        JavaMajorRequirement::ExactMajor(m) => Some(*m),
        JavaMajorRequirement::CompatibleOneOf(list) => compatible_java_floor(list),
    }
}

fn fallback_java_from_version_id(version_id: &str) -> u32 {
    let parts: Vec<&str> = version_id.split('.').collect();
    let Ok(major) = parts.first().copied().unwrap_or("1").parse::<u32>() else {
        return 17;
    };
    let minor = parts
        .get(1)
        .and_then(|s| s.parse::<u32>().ok())
        .unwrap_or(0);
    if major > 1 || minor >= 18 {
        17
    } else {
        8
    }
}

fn parse_java_major(text: &str) -> Option<u32> {
    for line in text.lines() {
        let lower = line.to_lowercase();
        let Some(idx) = lower.find("version \"") else { continue };
        let rest = &line[idx + "version \"".len()..];
        let token = rest
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_matches('"');
        if token.starts_with("1.") {
            let rest2 = token.strip_prefix("1.")?;
            let minor: u32 = rest2.split('.').next()?.parse().ok()?;
            return Some(if minor <= 8 { 8 } else { minor });
        }
        let major: u32 = token.split('.').next()?.parse().ok()?;
        return Some(major);
    }
    None
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum JavaSource {
    Launcher,
    Computer,
    Chosen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JavaProblem {
    Missing,
    Broken,
    Bits32,
}

impl JavaProblem {
    pub fn code(self) -> &'static str {
        match self {
            JavaProblem::Missing => "missing",
            JavaProblem::Broken => "broken",
            JavaProblem::Bits32 => "bits32",
        }
    }
}

fn java_version_text(exe: &PathBuf) -> Option<String> {
    let mut cmd = Command::new(exe);
    cmd.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let mut text = String::from_utf8_lossy(&out.stderr).into_owned();
    text.push('\n');
    text.push_str(&String::from_utf8_lossy(&out.stdout));
    Some(text)
}

pub fn is_java_executable(exe: &std::path::Path) -> bool {
    let Some(name) = exe.file_name().and_then(|s| s.to_str()) else { return false };
    exe.is_absolute() && if cfg!(windows) {
        name.eq_ignore_ascii_case("java.exe") || name.eq_ignore_ascii_case("javaw.exe")
    } else {
        name == "java"
    }
}

pub fn check_java(exe: &PathBuf) -> Result<u32, JavaProblem> {
    if !exe.is_file() {
        return Err(JavaProblem::Missing);
    }
    let console = exe.with_file_name("java.exe");
    let probe = if cfg!(windows) && exe.file_name().and_then(|s| s.to_str()).is_some_and(|s| s.eq_ignore_ascii_case("javaw.exe")) && console.is_file() {
        &console
    } else { exe };
    let text = java_version_text(probe).ok_or(JavaProblem::Broken)?;
    let major = parse_java_major(&text).ok_or(JavaProblem::Broken)?;
    if !text.contains("64-Bit") {
        return Err(JavaProblem::Bits32);
    }
    Ok(major)
}

pub fn source_of(exe: &PathBuf) -> JavaSource {
    match paths::launcher_java_vers_root() {
        Ok(root) if exe.starts_with(&root) => JavaSource::Launcher,
        _ => JavaSource::Computer,
    }
}

pub fn launcher_runtime_key(exe: &PathBuf) -> Option<String> {
    let root = paths::launcher_java_vers_root().ok()?;
    let rest = exe.strip_prefix(&root).ok()?;
    let first = rest.components().next()?;
    Some(first.as_os_str().to_string_lossy().into_owned())
}

pub fn requirement_with_min(req: JavaMajorRequirement, min: Option<u32>) -> JavaMajorRequirement {
    let Some(min) = min else {
        return req;
    };
    match req {
        JavaMajorRequirement::ExactMajor(m) => JavaMajorRequirement::ExactMajor(m),
        other => match requirement_floor(&other) {
            Some(f) if f >= min => other,
            _ => JavaMajorRequirement::Minimum(min),
        },
    }
}

const FORGE_MAINS: [&str; 4] = [
    "cpw.mods.modlauncher.Launcher",
    "cpw.mods.bootstraplauncher.BootstrapLauncher",
    "net.minecraftforge.bootstrap.ForgeBootstrap",
    "io.github.zekerzhayard.forgewrapper.installer.Main",
];

pub fn native_major(req: &JavaMajorRequirement, main_class: &str) -> Option<u32> {
    if !FORGE_MAINS.contains(&main_class) {
        return None;
    }
    match requirement_floor(req)? {
        8 => Some(8),
        16 | 17 => Some(17),
        21 => Some(21),
        _ => None,
    }
}

pub fn misfit(major: u32, req: &JavaMajorRequirement, main_class: &str) -> Option<&'static str> {
    let floor = requirement_floor(req)?;
    if major < floor {
        return Some("old");
    }
    let newest = match floor {
        8 => 14,
        16 => 17,
        17 => 21,
        _ => u32::MAX,
    };
    let too_new = FORGE_MAINS.contains(&main_class) && major > newest;
    (too_new || !fits(major, req)).then_some("new")
}

pub fn fits(major: u32, req: &JavaMajorRequirement) -> bool {
    matches_requirement(major, req)
}

pub(crate) fn probe_java_major(exe: &PathBuf) -> Option<u32> {
    let mut cmd = Command::new(exe);
    cmd.arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    parse_java_major(&stderr).or_else(|| parse_java_major(&stdout))
}

fn matches_requirement(probed: u32, req: &JavaMajorRequirement) -> bool {
    match req {
        JavaMajorRequirement::Minimum(need) => probed >= *need,
        JavaMajorRequirement::ExactMajor(need) => probed == *need,
        JavaMajorRequirement::CompatibleOneOf(list) => {
            let Some(floor) = compatible_java_floor(list) else {
                return false;
            };
            probed >= floor
        }
    }
}

fn try_bundled_java(req: &JavaMajorRequirement, intel: bool) -> Option<PathBuf> {
    match req {
        JavaMajorRequirement::ExactMajor(want) => bundled_java_exact_major(*want, intel),
        JavaMajorRequirement::Minimum(m) => bundled_java_meeting_floor(*m, intel),
        JavaMajorRequirement::CompatibleOneOf(list) => {
            let floor = compatible_java_floor(list)?;
            bundled_java_meeting_floor(floor, intel)
        }
    }
}

fn last_missing_message(req: &JavaMajorRequirement, probed: u32) -> String {
    match req {
        JavaMajorRequirement::Minimum(need) => {
            format!("Найдена Java {probed}, нужна ≥ {need}")
        }
        JavaMajorRequirement::ExactMajor(need) => {
            format!(
                "Найдена Java {probed}, для Launchwrapper нужна именно Java {need}"
            )
        }
        JavaMajorRequirement::CompatibleOneOf(list) => {
            let floor = compatible_java_floor(list).unwrap_or(0);
            format!("Найдена Java {probed}, нужна ≥ {floor}")
        }
    }
}

fn resolve_java_standard_paths(req: &JavaMajorRequirement, intel: bool) -> Result<PathBuf, String> {
    match try_bundled_java(req, intel) {
        Some(p) => {
            crate::launcher::launcher_log::append_line(&format!(
                "Java: беру скачанную лаунчером ({})",
                p.display()
            ));
            Ok(p)
        }
        None => Err(format!(
            "Подходящей Java лаунчера ещё нет (нужна {})",
            requirement_summary(req)
        )),
    }
}

pub fn resolve_system_java(req: &JavaMajorRequirement) -> Option<PathBuf> {
    let mut tries: Vec<PathBuf> = Vec::new();
    if let Ok(jh) = std::env::var("JAVA_HOME") {
        let mut p = PathBuf::from(jh.trim());
        p.push("bin");
        p.push(paths::java_bin_filename());
        tries.push(p);
    }
    let mut found: Vec<(u32, PathBuf)> =
        crate::launcher::java_locator::find_all_java_installations_cached(false)
            .installations
            .into_iter()
            .filter(|j| matches_requirement(j.major, req))
            .map(|j| (j.major, PathBuf::from(j.path)))
            .collect();
    found.sort_by_key(|(m, _)| *m);
    tries.extend(found.into_iter().map(|(_, p)| p));
    tries.push(PathBuf::from(paths::java_bin_filename()));

    for exe in tries {
        if let Err(JavaProblem::Bits32) = check_java(&exe) {
            crate::launcher::launcher_log::append_line(&format!(
                "Java: {} — 32-битная, Minecraft на ней задыхается, пропускаю",
                exe.display()
            ));
            continue;
        }
        match probe_java_major(&exe) {
            Some(m) if matches_requirement(m, req) => {
                crate::launcher::launcher_log::append_line(&format!(
                    "Java: скачать не вышло, запасной вариант — Java {} с компьютера ({})",
                    m,
                    exe.display()
                ));
                return Some(exe);
            }
            Some(m) => {
                crate::launcher::launcher_log::append_line(&format!(
                    "Java: {} не подходит — {}",
                    exe.display(),
                    last_missing_message(req, m)
                ));
            }
            None => {}
        }
    }
    None
}

pub fn resolve_launcher_java(req: &JavaMajorRequirement, intel: bool) -> Result<PathBuf, String> {
    resolve_java_standard_paths(req, intel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn major(main: &str, java: u32, min: Option<u32>) -> Option<u32> {
        let ver = json!({ "javaVersion": { "majorVersion": java } });
        native_major(&requirement_with_min(java_major_requirement_from_manifest(&ver, "x", main), min), main)
    }

    #[test]
    fn forge_gets_the_java_it_was_made_for() {
        assert_eq!(major("cpw.mods.bootstraplauncher.BootstrapLauncher", 17, None), Some(17));
        assert_eq!(major("cpw.mods.bootstraplauncher.BootstrapLauncher", 16, None), Some(17));
        assert_eq!(major("cpw.mods.bootstraplauncher.BootstrapLauncher", 21, None), Some(21));
        assert_eq!(major("cpw.mods.modlauncher.Launcher", 8, None), Some(8));
        let pack = JavaMajorRequirement::CompatibleOneOf(vec![21, 17]);
        assert_eq!(native_major(&pack, "io.github.zekerzhayard.forgewrapper.installer.Main"), Some(17));
    }

    #[test]
    fn chosen_java_must_suit_old_forge() {
        let forge = "cpw.mods.modlauncher.Launcher";
        let game = "net.minecraft.client.main.Main";
        let from = |m| JavaMajorRequirement::Minimum(m);
        assert_eq!(misfit(8, &from(21), game), Some("old"));
        assert_eq!(misfit(8, &from(25), forge), Some("old"));
        assert_eq!(misfit(25, &from(8), forge), Some("new"));
        assert_eq!(misfit(17, &from(8), forge), Some("new"));
        assert_eq!(misfit(11, &from(8), forge), None);
        assert_eq!(misfit(21, &from(16), forge), Some("new"));
        assert_eq!(misfit(21, &from(17), forge), None);
        assert_eq!(misfit(25, &from(17), forge), Some("new"));
        assert_eq!(misfit(25, &from(21), forge), None);
        assert_eq!(misfit(25, &from(17), game), None);
        assert_eq!(misfit(17, &JavaMajorRequirement::ExactMajor(8), game), Some("new"));
    }

    #[test]
    fn remembered_minimum_and_other_games_keep_the_old_rule() {
        assert_eq!(major("cpw.mods.bootstraplauncher.BootstrapLauncher", 17, Some(21)), Some(21));
        assert_eq!(major("cpw.mods.bootstraplauncher.BootstrapLauncher", 17, Some(22)), None);
        assert_eq!(major("net.minecraft.client.main.Main", 17, None), None);
        assert_eq!(major("net.fabricmc.loader.impl.launch.knot.KnotClient", 17, None), None);
    }
}
