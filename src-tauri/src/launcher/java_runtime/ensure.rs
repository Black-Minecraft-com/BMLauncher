use std::path::PathBuf;

use serde_json::Value;
use tauri::{AppHandle, Emitter};

use crate::launcher::console_bus;
use crate::launcher::home::HomePersist;
use crate::launcher::install_control;
use crate::launcher::instance_prefs::{InstancePrefs, InstancePrefsStore};
use crate::launcher::java_cmd_builder;
use crate::launcher::java_resolve::{self, JavaMajorRequirement, JavaSource};

use super::install::install_vendor_runtime_with;
use super::rosetta::{ensure_rosetta, intel_java_possible, needs_intel_java};
use super::vendors::{pick_vendor_major, vendor_name};

pub async fn ensure_java_floor_installed(
    app: &AppHandle,
    home: &HomePersist,
    floor: u32,
    intel: bool,
    progress_phase: &str,
) -> Result<(), String> {
    console_bus::emit_progress_with_variant(
        app,
        progress_phase,
        0,
        1,
        console_bus::tr("progress.installingJava", serde_json::json!({})),
        console_bus::ProgressVariant::Indeterminate,
    );

    let (mut vendor, major) = pick_vendor_major(home, floor);
    if vendor == "temurin" && major < 11 && intel_java_possible() && !intel {
        vendor = "zulu";
    }
    if let Some(wanted) = home.java_vendor.as_deref() {
        if wanted != vendor {
            console_bus::push(
                app,
                format!("У {} нет Java ≥ {floor}, беру {}", vendor_name(wanted), vendor_name(vendor)),
            );
        }
    }
    console_bus::push(
        app,
        format!(
            "Нужна Java ≥ {floor}; скачиваю {} {major}{}…",
            vendor_name(vendor),
            if intel { " для Intel (старой версии на чипе M нужен Rosetta)" } else { "" }
        ),
    );
    install_vendor_runtime_with(app, vendor.into(), major, intel, Some(progress_phase), true).await
}

pub async fn ensure_java_for_version_manifest(
    app: &AppHandle,
    _client: &reqwest::Client,
    home: &HomePersist,
    version_id: &str,
    ver: &Value,
    progress_phase: &str,
) -> Result<(PathBuf, JavaMajorRequirement), String> {
    console_bus::emit_progress_with_variant(
        app,
        progress_phase,
        0,
        1,
        console_bus::tr("progress.checkingJava", serde_json::json!({})),
        console_bus::ProgressVariant::Indeterminate,
    );

    let main_preview = java_cmd_builder::resolve_main_class(ver);
    let req_java =
        java_resolve::java_major_requirement_from_manifest(ver, version_id, &main_preview);
    crate::launcher::launcher_log::append_line(&format!(
        "Java: версии {version_id} нужна {}",
        java_resolve::requirement_summary(&req_java)
    ));
    let intel = needs_intel_java(ver);
    if intel {
        crate::launcher::launcher_log::append_line(&format!(
            "Java: у {version_id} графика только для Intel — на этом Mac возьму Java для Intel через Rosetta"
        ));
        ensure_rosetta(app).await?;
    }
    let p = resolve_or_install(app, home, &req_java, &main_preview, intel, progress_phase).await?;
    Ok((p, req_java))
}

#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct JavaSwap {
    row_id: String,
    reason: &'static str,
    found: Option<u32>,
    used: Option<u32>,
}

struct JavaChoice {
    exe: PathBuf,
    scope: &'static str,
}

impl JavaChoice {
    fn for_launch(home: &HomePersist, prefs: &InstancePrefs, want: Option<u32>, intel: bool) -> Option<Self> {
        if let Some(path) = prefs.java_path.as_deref().map(str::trim).filter(|p| !p.is_empty()) {
            return Some(Self { exe: path.into(), scope: "для сборки" });
        }
        if prefs.java_auto || intel {
            return None;
        }
        if let Some(exe) = want.and_then(|want| Self::for_major(home, want)) {
            return Some(Self { exe, scope: "для этой версии" });
        }
        if !home.use_custom_java {
            return None;
        }
        let exe = PathBuf::from(home.custom_java_executable.as_deref()?.trim());
        java_resolve::is_java_executable(&exe).then_some(Self { exe, scope: "по умолчанию" })
    }

    fn for_major(home: &HomePersist, want: u32) -> Option<PathBuf> {
        let last = pick_vendor_major(home, want).1.max(want);
        home.java_by_major
            .range(want..=last)
            .map(|(_, path)| PathBuf::from(path.trim()))
            .find(|exe| java_resolve::is_java_executable(exe))
    }
}

pub async fn ensure_java_for_launch(
    app: &AppHandle,
    home: &HomePersist,
    version_id: &str,
    ver: &Value,
    row_id: &str,
) -> Result<(PathBuf, JavaMajorRequirement, JavaSource), String> {
    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr("progress.checkingJava", serde_json::json!({})),
        console_bus::ProgressVariant::Indeterminate,
    );
    let prefs = InstancePrefsStore::get(row_id);
    let main_preview = java_cmd_builder::resolve_main_class(ver);
    let base = java_resolve::java_major_requirement_from_manifest(ver, version_id, &main_preview);
    let req_java = java_resolve::requirement_with_min(base, prefs.java_min);
    crate::launcher::launcher_log::append_line(&format!(
        "Java: версии {version_id} («{row_id}») нужна {}{}",
        java_resolve::requirement_summary(&req_java),
        prefs
            .java_min
            .map(|m| format!(" — для этой сборки Пиксель запомнил: не ниже Java {m}"))
            .unwrap_or_default()
    ));

    let intel = needs_intel_java(ver);
    let want = java_resolve::native_major(&req_java, &main_preview).or_else(|| java_resolve::requirement_floor(&req_java));
    let mut swap: Option<(&'static str, Option<u32>)> = None;
    if let Some(JavaChoice { exe, scope }) = JavaChoice::for_launch(home, &prefs, want, intel) {
        let checked = java_resolve::check_java(&exe);
        let misfit = checked.ok().and_then(|m| java_resolve::misfit(m, &req_java, &main_preview));
        match checked {
            Ok(m) if misfit.is_none() => {
                crate::launcher::launcher_log::append_line(&format!(
                    "Java: {scope} выбрана Java {m} ({}), запускаю на ней",
                    exe.display()
                ));
                return Ok((exe, req_java, JavaSource::Chosen));
            }
            Ok(m) => {
                swap = misfit.map(|reason| (reason, Some(m)));
                console_bus::push(
                    app,
                    format!(
                        "Выбранная {scope} Java {m} не подходит (нужна {}), беру Java лаунчера",
                        java_resolve::requirement_summary(&req_java)
                    ),
                );
            }
            Err(problem) => {
                swap = Some((problem.code(), None));
                console_bus::push(
                    app,
                    format!("Выбранная {scope} Java ({}) не годится: {}, беру Java лаунчера", exe.display(), problem.code()),
                );
            }
        }
    }

    if intel {
        crate::launcher::launcher_log::append_line(&format!(
            "Java: у {version_id} графика только для Intel — на этом Mac возьму Java для Intel через Rosetta"
        ));
        ensure_rosetta(app).await?;
    }
    let p = resolve_or_install(app, home, &req_java, &main_preview, intel, "launch").await?;
    if let Some((reason, found)) = swap {
        let used = java_resolve::check_java(&p).ok();
        let _ = app.emit("java-swapped", JavaSwap { row_id: row_id.to_string(), reason, found, used });
    }
    let source = java_resolve::source_of(&p);
    Ok((p, req_java, source))
}

#[cfg(test)]
mod choice_tests {
    use super::*;

    #[test]
    fn individual_choice_and_automatic_repair_override_default() {
        let global = if cfg!(windows) { "C:/jdk/bin/java.exe" } else { "/opt/jdk/bin/java" };
        let mut home = HomePersist { custom_java_executable: Some(global.into()), ..Default::default() };
        let mut prefs = InstancePrefs::default();
        assert!(JavaChoice::for_launch(&home, &prefs, Some(21), false).is_none());
        home.use_custom_java = true;
        assert_eq!(JavaChoice::for_launch(&home, &prefs, Some(21), false).unwrap().exe, PathBuf::from(global));
        assert!(JavaChoice::for_launch(&home, &prefs, Some(21), true).is_none());
        prefs.java_path = Some("own-java".into());
        assert_eq!(JavaChoice::for_launch(&home, &prefs, Some(21), false).unwrap().exe, PathBuf::from("own-java"));
        prefs.java_path = None;
        prefs.java_auto = true;
        assert!(JavaChoice::for_launch(&home, &prefs, Some(21), false).is_none());
        let json = serde_json::to_value(&prefs).unwrap();
        assert_eq!(json["javaAuto"], true);
    }

    #[test]
    fn each_version_gets_its_own_file() {
        let file = |name: &str| if cfg!(windows) { format!("C:/{name}/bin/java.exe") } else { format!("/opt/{name}/bin/java") };
        let mut home = HomePersist { use_custom_java: true, custom_java_executable: Some(file("any")), ..Default::default() };
        home.java_by_major.insert(17, file("seventeen"));
        home.java_by_major.insert(25, file("twentyfive"));
        let mut prefs = InstancePrefs::default();
        let pick = |home: &HomePersist, prefs: &InstancePrefs, want| JavaChoice::for_launch(home, prefs, Some(want), false).map(|c| c.exe);
        assert_eq!(pick(&home, &prefs, 17), Some(file("seventeen").into()));
        assert_eq!(pick(&home, &prefs, 16), Some(file("seventeen").into()));
        assert_eq!(pick(&home, &prefs, 25), Some(file("twentyfive").into()));
        assert_eq!(pick(&home, &prefs, 21), Some(file("any").into()));
        assert_eq!(pick(&home, &prefs, 8), Some(file("any").into()));
        home.use_custom_java = false;
        assert_eq!(pick(&home, &prefs, 17), Some(file("seventeen").into()));
        assert_eq!(pick(&home, &prefs, 21), None);
        assert!(JavaChoice::for_launch(&home, &prefs, Some(17), true).is_none());
        prefs.java_auto = true;
        assert_eq!(pick(&home, &prefs, 17), None);
        prefs.java_path = Some("own-java".into());
        assert_eq!(pick(&home, &prefs, 17), Some("own-java".into()));
    }

    #[test]
    fn invalid_default_is_ignored_and_legacy_rules_still_apply() {
        let home = HomePersist { use_custom_java: true, custom_java_executable: Some("other".into()), ..Default::default() };
        assert!(JavaChoice::for_launch(&home, &InstancePrefs::default(), Some(21), false).is_none());
        assert!(!java_resolve::fits(25, &JavaMajorRequirement::ExactMajor(8)));
        assert!(java_resolve::fits(25, &JavaMajorRequirement::Minimum(21)));
        assert!(!java_resolve::fits(17, &JavaMajorRequirement::Minimum(21)));
    }
}

async fn native_java(app: &AppHandle, home: &HomePersist, want: u32, intel: bool, progress_phase: &str) -> Result<Option<PathBuf>, String> {
    let exact = JavaMajorRequirement::ExactMajor(want);
    if let Ok(p) = java_resolve::resolve_launcher_java(&exact, intel) {
        return Ok(Some(p));
    }
    if pick_vendor_major(home, want).1 != want {
        return Ok(None);
    }
    let installed = ensure_java_floor_installed(app, home, want, intel, progress_phase).await;
    if let Err(e) = installed {
        if install_control::cancel_requested() {
            return Err(e);
        }
        console_bus::push(app, format!("Java {want} для Forge не скачалась: {e}. Беру другую подходящую…"));
    }
    Ok(java_resolve::resolve_launcher_java(&exact, intel).ok())
}

async fn resolve_or_install(
    app: &AppHandle,
    home: &HomePersist,
    req_java: &JavaMajorRequirement,
    main_class: &str,
    intel: bool,
    progress_phase: &str,
) -> Result<PathBuf, String> {
    let req_java = req_java.clone();
    if let Some(want) = java_resolve::native_major(&req_java, main_class) {
        if let Some(p) = native_java(app, home, want, intel, progress_phase).await? {
            return Ok(p);
        }
    }
    if let Ok(p) = java_resolve::resolve_launcher_java(&req_java, intel) {
        return Ok(p);
    }
    let Some(floor) = java_resolve::requirement_floor(&req_java) else {
        return Err("Не понял, какая Java нужна этой версии".into());
    };
    let installed = ensure_java_floor_installed(app, home, floor, intel, progress_phase).await;
    if let Ok(p) = java_resolve::resolve_launcher_java(&req_java, intel) {
        return Ok(p);
    }
    let err = match installed {
        Err(e) => e,
        Ok(()) => "скачанная Java не подошла".into(),
    };
    if intel {
        return Err(format!(
            "Не получилось скачать Java для Intel (нужна {}): {err}",
            java_resolve::requirement_summary(&req_java)
        ));
    }
    console_bus::push(app, format!("Java не скачалась: {err}. Ищу подходящую на компьютере…"));
    match java_resolve::resolve_system_java(&req_java) {
        Some(p) => Ok(p),
        None => Err(format!(
            "Нет подходящей Java (нужна {}) и скачать не вышло: {err}",
            java_resolve::requirement_summary(&req_java)
        )),
    }
}
