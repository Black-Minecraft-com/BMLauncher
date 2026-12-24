use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::console_bus;

pub const INTEL_SUFFIX: &str = "-x64";

pub fn is_intel_key(name: &str) -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64")) && name.ends_with(INTEL_SUFFIX)
}

pub fn intel_java_possible() -> bool {
    cfg!(all(target_os = "macos", target_arch = "aarch64"))
}

pub fn needs_intel_java(ver: &Value) -> bool {
    intel_java_possible() && lacks_arm_natives(&crate::launcher::mac_arm_lwjgl::for_this_mac(ver.clone()))
}

pub(super) fn lacks_arm_natives(ver: &Value) -> bool {
    let libs = ver.get("libraries").and_then(|l| l.as_array());
    let arm_natives = libs.is_some_and(|libs| {
        libs.iter().any(|lib| {
            let name = lib.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let classified = lib
                .get("downloads")
                .and_then(|d| d.get("classifiers"))
                .and_then(|c| c.as_object())
                .is_some_and(|c| c.keys().any(|k| k.contains("macos-arm64")));
            name.contains("natives-macos-arm64") || classified
        })
    });
    let uses_lwjgl = libs.is_some_and(|libs| {
        libs.iter()
            .any(|lib| lib.get("name").and_then(|n| n.as_str()).is_some_and(|n| n.starts_with("org.lwjgl")))
    });
    uses_lwjgl && !arm_natives
}

pub fn rosetta_ready() -> bool {
    if !intel_java_possible() {
        return true;
    }
    std::process::Command::new("/usr/bin/arch")
        .args(["-x86_64", "/usr/bin/true"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub async fn ensure_rosetta(app: &AppHandle) -> Result<(), String> {
    if rosetta_ready() {
        return Ok(());
    }
    crate::launcher::launcher_log::append_line("Rosetta: нет на этом Mac — прошу macOS установить");
    console_bus::push(app, "Этой версии Minecraft нужен Rosetta 2 — macOS спросит пароль, чтобы его поставить".to_string());
    let asked = tokio::task::spawn_blocking(|| {
        std::process::Command::new("/usr/bin/osascript")
            .args([
                "-e",
                r#"do shell script "/usr/sbin/softwareupdate --install-rosetta --agree-to-license" with administrator privileges"#,
            ])
            .output()
    })
    .await
    .map_err(|e| e.to_string())?;
    if let Ok(out) = &asked {
        if !out.status.success() {
            crate::launcher::launcher_log::append_line(&format!(
                "Rosetta: установка не прошла — {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
    }
    if rosetta_ready() {
        crate::launcher::launcher_log::append_line("Rosetta: установлен");
        return Ok(());
    }
    Err("Старым версиям Minecraft (до 1.19) на Mac с чипом M нужен Rosetta 2, а он не установился. Открой Терминал и выполни: softwareupdate --install-rosetta --agree-to-license — потом запусти игру ещё раз.".into())
}
