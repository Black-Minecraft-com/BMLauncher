use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use serde::{Deserialize, Serialize};

use crate::launcher::launcher_log;
use crate::launcher::paths;

pub const BAD_ARGS_MARK: &str = "BM_BAD_LAUNCH_ARGS:";

static SKIP_ONCE: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct LaunchTweaks {
    pub gc: String,
    pub prealloc: bool,
    pub utf8: bool,
    pub fullscreen: bool,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub custom_enabled: bool,
    pub jvm_args: String,
    pub game_args: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rejected {
    pub arg: String,
    pub reason: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArgsCheck {
    pub jvm: Vec<String>,
    pub game: Vec<String>,
    pub rejected: Vec<Rejected>,
    pub warnings: Vec<Rejected>,
}

fn file() -> Result<PathBuf, String> {
    Ok(paths::launcher_settings_dir()?.join("launch-tweaks.json"))
}

pub fn load() -> LaunchTweaks {
    file()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|raw| serde_json::from_str(&raw).ok())
        .unwrap_or_default()
}

fn save(t: &LaunchTweaks) -> Result<(), String> {
    let p = file()?;
    if let Some(dir) = p.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("tmp.json");
    let body = serde_json::to_vec_pretty(t).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, body).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
}

pub fn tokenize(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    let mut has = false;
    for c in s.chars() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => cur.push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                has = true;
            }
            None if c.is_whitespace() => {
                if has || !cur.is_empty() {
                    out.push(std::mem::take(&mut cur));
                    has = false;
                }
            }
            None => cur.push(c),
        }
    }
    if has || !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn takes_value(tokens: &[String], i: usize) -> bool {
    tokens.get(i + 1).is_some_and(|n| !n.starts_with('-'))
}

fn filter_jvm(tokens: &[String], rejected: &mut Vec<Rejected>) -> Vec<String> {
    let mut kept = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let a = &tokens[i];
        let lower = a.to_ascii_lowercase();
        let reason = if lower.starts_with("-xx:onerror")
            || lower.starts_with("-xx:onoutofmemoryerror")
            || lower.starts_with("-xx:+usebase64intrinsics")
        {
            Some("danger")
        } else if matches!(lower.as_str(), "-cp" | "-classpath" | "--class-path" | "-jar") {
            Some("classpath")
        } else if lower.starts_with("-djava.library.path") {
            Some("natives")
        } else if lower.starts_with("-xmx") || lower.starts_with("-xms") {
            Some("memory")
        } else if lower.starts_with("-dminecraft.api") {
            Some("auth")
        } else if matches!(lower.as_str(), "-version" | "--version" | "-help" | "--help" | "-h" | "-?" | "-showversion") {
            Some("breaks")
        } else if !a.starts_with('-') {
            Some("notOption")
        } else {
            None
        };
        match reason {
            Some(r) => {
                let mut arg = a.clone();
                if r == "classpath" && takes_value(tokens, i) {
                    i += 1;
                    arg = format!("{arg} {}", tokens[i]);
                }
                rejected.push(Rejected { arg, reason: r });
            }
            None => kept.push(a.clone()),
        }
        i += 1;
    }
    kept
}

const GAME_AUTH: &[&str] = &["--username", "--uuid", "--accesstoken", "--usertype", "--clientid", "--xuid", "--userproperties", "--session"];
const GAME_PATHS: &[&str] = &["--version", "--gamedir", "--assetsdir", "--assetindex", "--versiontype"];

fn filter_game(tokens: &[String], rejected: &mut Vec<Rejected>) -> Vec<String> {
    let mut kept = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let a = &tokens[i];
        let lower = a.to_ascii_lowercase();
        let reason = if GAME_AUTH.contains(&lower.as_str()) {
            Some("auth")
        } else if GAME_PATHS.contains(&lower.as_str()) {
            Some("paths")
        } else if lower == "--demo" {
            Some("breaks")
        } else if !a.starts_with("--") {
            Some("notOption")
        } else {
            None
        };
        let with_value = a.starts_with("--") && takes_value(tokens, i);
        match reason {
            Some(r) => {
                let mut arg = a.clone();
                if with_value {
                    i += 1;
                    arg = format!("{arg} {}", tokens[i]);
                }
                rejected.push(Rejected { arg, reason: r });
            }
            None => {
                kept.push(a.clone());
                if with_value {
                    i += 1;
                    kept.push(tokens[i].clone());
                }
            }
        }
        i += 1;
    }
    kept
}

pub fn check(t: &LaunchTweaks) -> ArgsCheck {
    let mut rejected = Vec::new();
    let jvm = filter_jvm(&tokenize(&t.jvm_args), &mut rejected);
    let game = filter_game(&tokenize(&t.game_args), &mut rejected);
    let warnings = jvm
        .iter()
        .filter(|a| {
            let l = a.to_ascii_lowercase();
            l.starts_with("-javaagent")
                || l.starts_with("-agentpath")
                || l.starts_with("-agentlib")
                || l.starts_with("-xbootclasspath")
                || l.starts_with("-djava.system.class.loader")
        })
        .map(|a| Rejected { arg: a.clone(), reason: "agent" })
        .collect();
    ArgsCheck { jvm, game, rejected, warnings }
}

pub struct Applied {
    pub jvm: Vec<String>,
    pub game: Vec<String>,
    pub tweaked: bool,
}

pub fn take_skip_once() -> bool {
    SKIP_ONCE.swap(false, Ordering::SeqCst)
}

fn sets_gc(args: &[String]) -> bool {
    args.iter().any(|a| {
        let l = a.to_ascii_lowercase();
        l.starts_with("-xx:+use") && l.ends_with("gc")
    })
}

pub fn slim_objects(java_major: Option<u32>, skip: bool) -> Option<String> {
    (!skip && java_major.is_some_and(|m| m >= 25)).then(|| "-XX:+UseCompactObjectHeaders".to_string())
}

pub fn build(t: &LaunchTweaks, java_major: Option<u32>, memory_mb: Option<u32>, skip: bool) -> Applied {
    if skip {
        launcher_log::append_line("Параметры запуска: игрок попросил запустить без них — в этот раз ничего не добавляю");
        return Applied { jvm: Vec::new(), game: Vec::new(), tweaked: false };
    }
    let checked = check(t);
    let custom_jvm = if t.custom_enabled { checked.jvm.clone() } else { Vec::new() };
    let custom_game = if t.custom_enabled { checked.game.clone() } else { Vec::new() };
    if t.custom_enabled {
        for r in &checked.rejected {
            launcher_log::append_line(&format!("Параметры запуска: «{}» пропускаю ({})", r.arg, r.reason));
        }
        for w in &checked.warnings {
            launcher_log::append_line(&format!("Параметры запуска: «{}» запускает стороннюю программу вместе с игрой — добавил его сам игрок", w.arg));
        }
    }

    let mut jvm: Vec<String> = Vec::new();
    let major = java_major.unwrap_or(8);
    match t.gc.as_str() {
        _ if sets_gc(&custom_jvm) => {
            if !t.gc.is_empty() && t.gc != "auto" {
                launcher_log::append_line("Параметры запуска: сборщик мусора задан в своих параметрах — готовый пресет не добавляю");
            }
        }
        "g1" => jvm.extend(
            [
                "-XX:+UnlockExperimentalVMOptions",
                "-XX:+UseG1GC",
                "-XX:G1NewSizePercent=20",
                "-XX:G1ReservePercent=20",
                "-XX:MaxGCPauseMillis=50",
                "-XX:G1HeapRegionSize=32M",
            ]
            .map(String::from),
        ),
        "zgc" if major >= 17 => {
            jvm.push("-XX:+UseZGC".into());
            if (21..23).contains(&major) {
                jvm.push("-XX:+ZGenerational".into());
            }
        }
        "zgc" => launcher_log::append_line(&format!(
            "Параметры запуска: ZGC нужна Java 17+, а тут Java {major} — оставляю обычный сборщик"
        )),
        _ => {}
    }
    if t.prealloc {
        match memory_mb.filter(|m| *m >= 512) {
            Some(mb) => jvm.push(format!("-Xms{mb}M")),
            None => launcher_log::append_line(
                "Параметры запуска: «сразу выделять память» работает, только если память задана вручную — пропускаю",
            ),
        }
    }
    if t.utf8 {
        jvm.extend(
            [
                "-Dfile.encoding=UTF-8",
                "-Dsun.stdout.encoding=UTF-8",
                "-Dsun.stderr.encoding=UTF-8",
                "-Dstdout.encoding=UTF-8",
                "-Dstderr.encoding=UTF-8",
            ]
            .map(String::from),
        );
    }
    jvm.extend(custom_jvm.iter().cloned());

    let mut game: Vec<String> = Vec::new();
    let user_window = custom_game.iter().any(|a| {
        let l = a.to_ascii_lowercase();
        l == "--width" || l == "--height" || l == "--fullscreen"
    });
    if !user_window {
        if t.fullscreen {
            game.push("--fullscreen".into());
        } else if let (Some(w), Some(h)) = (t.width, t.height) {
            game.extend(["--width".into(), w.to_string(), "--height".into(), h.to_string()]);
        }
    }
    game.extend(custom_game.iter().cloned());

    let tweaked = !jvm.is_empty() || !custom_game.is_empty();
    if !jvm.is_empty() || !game.is_empty() {
        launcher_log::append_line(&format!(
            "Параметры запуска: Java — {}; Minecraft — {}",
            if jvm.is_empty() { "без добавок".into() } else { jvm.join(" ") },
            if game.is_empty() { "без добавок".into() } else { game.join(" ") }
        ));
    }
    Applied { jvm, game, tweaked }
}

pub fn drop_duplicate_game_args(argv: &[String], extra: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < extra.len() {
        let a = &extra[i];
        let has_value = a.starts_with("--") && extra.get(i + 1).is_some_and(|n| !n.starts_with("--"));
        let dup = a.starts_with("--") && argv.iter().any(|x| x.eq_ignore_ascii_case(a));
        if dup {
            launcher_log::append_line(&format!("Параметры запуска: {a} уже задан лаунчером — свой пропускаю"));
        } else {
            out.push(a.clone());
            if has_value {
                out.push(extra[i + 1].clone());
            }
        }
        i += if has_value { 2 } else { 1 };
    }
    out
}

pub fn test_jvm(java: &Path, jvm: &[String], memory_mb: Option<u32>) -> Result<(), String> {
    if jvm.is_empty() {
        return Ok(());
    }
    let mut cmd = Command::new(java);
    if cfg!(target_arch = "x86_64") {
        cmd.arg("-XX:+IgnoreUnrecognizedVMOptions");
    }
    if let Some(mb) = memory_mb.filter(|m| *m >= 512) {
        cmd.arg(format!("-Xmx{mb}M"));
    }
    cmd.args(jvm).arg("-version");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        launcher_log::append_line("Параметры запуска: Java их приняла, проверка пройдена");
        return Ok(());
    }
    let text = String::from_utf8_lossy(&out.stderr);
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with("OpenJDK") && !l.contains("warning"))
        .unwrap_or("Java не запустилась с этими параметрами")
        .to_string();
    launcher_log::append_line(&format!("Параметры запуска: Java их не приняла — {line}"));
    Err(line)
}

#[tauri::command]
pub fn launch_tweaks_get() -> LaunchTweaks {
    load()
}

#[tauri::command]
pub fn launch_tweaks_set(tweaks: LaunchTweaks) -> Result<ArgsCheck, String> {
    let before = load();
    if before != tweaks {
        save(&tweaks)?;
        launcher_log::append_line(&format!(
            "Параметры запуска изменены: сборщик «{}», сразу выделять память {}, UTF-8 {}, весь экран {}, окно {}, свои параметры {} (Java: «{}», Minecraft: «{}»)",
            if tweaks.gc.is_empty() { "auto" } else { tweaks.gc.as_str() },
            tweaks.prealloc,
            tweaks.utf8,
            tweaks.fullscreen,
            match (tweaks.width, tweaks.height) {
                (Some(w), Some(h)) => format!("{w}×{h}"),
                _ => "как в игре".into(),
            },
            tweaks.custom_enabled,
            tweaks.jvm_args.trim(),
            tweaks.game_args.trim()
        ));
    }
    Ok(check(&tweaks))
}

#[tauri::command]
pub fn launch_tweaks_check(tweaks: LaunchTweaks) -> ArgsCheck {
    check(&tweaks)
}

#[tauri::command]
pub fn launch_tweaks_skip_once() {
    SKIP_ONCE.store(true, Ordering::SeqCst);
    launcher_log::append_line("Параметры запуска: игрок выбрал «Запустить без моих параметров» (один раз)");
}

#[tauri::command]
pub fn launch_tweaks_disable(row_id: Option<String>) -> Result<(), String> {
    if let Some(rid) = row_id.as_deref().map(str::trim).filter(|r| !r.is_empty()) {
        crate::launcher::instance_prefs::InstancePrefsStore::update(rid, |p| {
            if let Some(j) = p.overrides.java.as_mut() {
                j.gc = String::new();
                j.prealloc = false;
            }
            if let Some(a) = p.overrides.args.as_mut() {
                a.custom_enabled = false;
            }
        })?;
    }
    let mut t = load();
    t.custom_enabled = false;
    t.gc = String::new();
    t.prealloc = false;
    save(&t)?;
    launcher_log::append_line("Параметры запуска: Пиксель-доктор выключил свои параметры, сборщик и выделение памяти (текст параметров сохранён)");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokenizes_quotes() {
        assert_eq!(tokenize(r#"-Da="b c" '-Dx=1'  --x"#), vec!["-Da=b c", "-Dx=1", "--x"]);
    }

    #[test]
    fn jvm_filter() {
        let t = LaunchTweaks { jvm_args: "-Xmx8G -cp foo.jar -XX:+UseZGC net.Main -Djava.library.path=x".into(), ..Default::default() };
        let c = check(&t);
        assert_eq!(c.jvm, vec!["-XX:+UseZGC"]);
        assert_eq!(c.rejected.len(), 4);
    }

    #[test]
    fn blocks_shell_hooks() {
        let t = LaunchTweaks { jvm_args: r#"-XX:OnError="cmd /c del C:\*" -XX:OnOutOfMemoryError="rm -rf /" -javaagent:x.jar"#.into(), ..Default::default() };
        let c = check(&t);
        assert_eq!(c.jvm, vec!["-javaagent:x.jar"]);
        assert!(c.rejected.iter().all(|r| r.reason == "danger"));
        let t = LaunchTweaks { jvm_args: "-XX:+UseBASE64Intrinsics".into(), ..Default::default() };
        assert!(check(&t).jvm.is_empty());
        assert_eq!(c.warnings.len(), 1);
    }

    #[test]
    fn game_filter_keeps_values() {
        let t = LaunchTweaks { game_args: "--username Bob --width 800 --quickPlaySingleplayer \"My World\"".into(), ..Default::default() };
        let c = check(&t);
        assert_eq!(c.game, vec!["--width", "800", "--quickPlaySingleplayer", "My World"]);
        assert_eq!(c.rejected[0].arg, "--username Bob");
    }

    #[test]
    fn user_gc_beats_preset() {
        let t = LaunchTweaks { gc: "g1".into(), custom_enabled: true, jvm_args: "-XX:+UseZGC".into(), ..Default::default() };
        let a = build(&t, Some(21), None, false);
        assert_eq!(a.jvm, vec!["-XX:+UseZGC"]);
    }

    #[test]
    fn zgc_needs_new_java() {
        let t = LaunchTweaks { gc: "zgc".into(), ..Default::default() };
        assert!(build(&t, Some(8), None, false).jvm.is_empty());
        assert_eq!(build(&t, Some(21), None, false).jvm, vec!["-XX:+UseZGC", "-XX:+ZGenerational"]);
    }

    #[test]
    fn duplicate_game_args_dropped() {
        let argv = vec!["--server".to_string(), "a".to_string()];
        let out = drop_duplicate_game_args(&argv, vec!["--server".into(), "b".into(), "--width".into(), "800".into()]);
        assert_eq!(out, vec!["--width", "800"]);
    }

    #[test]
    fn slim_objects_only_where_java_knows_them() {
        for old in [None, Some(8), Some(17), Some(21), Some(24)] {
            assert_eq!(slim_objects(old, false), None);
        }
        assert_eq!(slim_objects(Some(25), false).as_deref(), Some("-XX:+UseCompactObjectHeaders"));
        assert_eq!(slim_objects(Some(25), true), None);
    }
}
