use std::path::{Path, PathBuf};
use std::process::Stdio;

use serde_json::{json, Value};
use tauri::AppHandle;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;

use crate::launcher::haul;
use crate::launcher::console_bus;
use crate::launcher::forge_client_jar;
use crate::launcher::install_control;
use crate::launcher::jobs;
use crate::launcher::paths::{self, MinecraftPaths};
use crate::launcher::whole_file;

const FORGE_MAVEN: &str = "https://maven.minecraftforge.net/";
const FORGE_BOOTSTRAP: &str = "net.minecraftforge.bootstrap.ForgeBootstrap";

pub fn installer_cache_path(mc: &MinecraftPaths, full_forge_id: &str) -> PathBuf {
    mc.forge_installer_cache_dir()
        .join(format!("forge-{full_forge_id}-installer.jar"))
}

pub fn installer_jar_under_libraries_root(libraries_root: &Path, full_forge_id: &str) -> PathBuf {
    libraries_root
        .join("net/minecraftforge/forge")
        .join(full_forge_id)
        .join(format!("forge-{full_forge_id}-installer.jar"))
}

pub fn full_forge_id_from_version_json(ver: &Value) -> Option<String> {
    let libs = ver.get("libraries")?.as_array()?;
    for lib in libs {
        let name = lib.get("name").and_then(|n| n.as_str())?;
        let parts: Vec<&str> = name.split(':').collect();
        if parts.len() >= 3 && parts[0] == "net.minecraftforge" && parts[1] == "forge" {
            return Some(parts[2].to_string());
        }
    }
    None
}

pub async fn ensure_installer_shim_under_libraries(
    app: &AppHandle,
    client: &reqwest::Client,
    mc: &MinecraftPaths,
    libraries_root: &Path,
    full_forge_id: &str,
) -> Result<PathBuf, String> {
    let cache = ensure_installer_jar(app, client, mc, full_forge_id).await?;
    let dest = installer_jar_under_libraries_root(libraries_root, full_forge_id);
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }
    let need_copy = match tokio::fs::metadata(&dest).await {
        Ok(dm) => {
            let cm = tokio::fs::metadata(&cache)
                .await
                .map_err(|e| e.to_string())?;
            dm.len() != cm.len() || dm.len() == 0
        }
        Err(_) => true,
    };
    if need_copy {
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent)
                .await
                .map_err(|e| e.to_string())?;
        }
        tokio::fs::copy(&cache, &dest)
            .await
            .map_err(|e| format!("Forge installer shim: {}", e))?;
        console_bus::push(
            app,
            format!(
                "Forge installer (для ForgeWrapper): {}",
                paths::path_for_display(dest.as_path())
            ),
        );
    }
    Ok(dest)
}

pub async fn ensure_installer_jar(
    app: &AppHandle,
    client: &reqwest::Client,
    mc: &MinecraftPaths,
    full_forge_id: &str,
) -> Result<PathBuf, String> {
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }
    let p = installer_cache_path(mc, full_forge_id);
    let _installer = jobs::hold(format!("installer:{full_forge_id}")).await?;
    if tokio::fs::metadata(&p).await.is_ok() {
        return Ok(p);
    }
    if let Some(parent) = p.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| e.to_string())?;
    }
    let url = format!(
        "{FORGE_MAVEN}net/minecraftforge/forge/{full_forge_id}/forge-{full_forge_id}-installer.jar"
    );
    console_bus::push(app, "Скачиваем Forge installer…");
    console_bus::emit_progress_with_variant(
        app,
        "install",
        0,
        1,
        console_bus::tr("progress.forgeInstaller", serde_json::json!({})),
        console_bus::ProgressVariant::Indeterminate,
    );
    let bytes = haul::plain(client, &url).await.map_err(|e| jobs::unless_cancelled(e, "Forge installer"))?;
    whole_file::save(&p, &bytes).await?;
    console_bus::push(
        app,
        format!(
            "Forge installer записан: {} ({} байт)",
            paths::path_for_display(p.as_path()),
            bytes.len()
        ),
    );
    Ok(p)
}

pub fn read_version_json_from_installer_zip(installer_path: &Path) -> Result<Value, String> {
    let f = std::fs::File::open(installer_path).map_err(|e| e.to_string())?;
    let mut archive =
        zip::ZipArchive::new(std::io::BufReader::new(f)).map_err(|e| e.to_string())?;
    let mut entry = archive
        .by_name("version.json")
        .map_err(|_| "В Forge installer нет version.json".to_string())?;
    let mut s = String::new();
    std::io::Read::read_to_string(&mut entry, &mut s).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| e.to_string())
}

pub async fn load_forge_version_json(
    app: &AppHandle,
    client: &reqwest::Client,
    full_forge_id: &str,
    installer_path: &Path,
) -> Result<Value, String> {
    let url = format!(
        "{FORGE_MAVEN}net/minecraftforge/forge/{full_forge_id}/forge-{full_forge_id}.json"
    );
    let resp = haul::send(client.get(&url)).await?;
    match resp {
        Ok(r) if r.status().is_success() => {
            let v: Value = r.json().await.map_err(|e| e.to_string())?;
            console_bus::push(app, format!("Forge version.json с Maven: {}", url));
            return Ok(v);
        }
        Ok(r) => {
            console_bus::push(
                app,
                format!(
                    "Forge JSON на Maven недоступен ({}), читаем version.json из installer",
                    r.status()
                ),
            );
        }
        Err(e) => {
            console_bus::push(
                app,
                format!(
                    "Forge JSON на Maven: запрос не удался ({}), читаем из installer",
                    e
                ),
            );
        }
    }
    read_version_json_from_installer_zip(installer_path)
}

pub fn merged_uses_forge_universal(merged: &Value) -> bool {
    let Some(libs) = merged.get("libraries").and_then(|l| l.as_array()) else {
        return false;
    };
    for lib in libs {
        let Some(name) = lib.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        if name.starts_with("net.minecraftforge:forge:") && name.ends_with(":universal") {
            return true;
        }
    }
    false
}

pub fn starts_by_bootstrap(profile: &Value) -> bool {
    profile.get("mainClass").and_then(|m| m.as_str()) == Some(FORGE_BOOTSTRAP)
}

pub fn installer_builds_client(profile: &Value) -> bool {
    starts_by_bootstrap(profile) || !merged_uses_forge_universal(profile)
}

pub fn bootstrap_client_missing(profile: &Value, game_dir: &Path) -> bool {
    starts_by_bootstrap(profile)
        && full_forge_id_from_version_json(profile).is_some_and(|id| {
            !forge_client_jar::patched_forge_client_jar_usable(&forge_patched_client_jar_path(game_dir, &id))
        })
}

pub fn forge_patched_client_jar_path(game_dir: &Path, full_forge_id: &str) -> PathBuf {
    game_dir
        .join("libraries")
        .join("net")
        .join("minecraftforge")
        .join("forge")
        .join(full_forge_id)
        .join(format!("forge-{full_forge_id}-client.jar"))
}

pub fn reconcile_forge_client_library(merged: &mut Value, full_forge_id: &str) {
    let universal = merged_uses_forge_universal(merged);
    let Some(obj) = merged.as_object_mut() else {
        return;
    };
    let Some(Value::Array(libs)) = obj.get_mut("libraries") else {
        return;
    };
    let filtered: Vec<Value> = libs
        .iter()
        .filter(|el| {
            if let Some(name) = el.get("name").and_then(|n| n.as_str()) {
                !(name.starts_with("net.minecraftforge:forge:") && name.ends_with(":client"))
            } else {
                true
            }
        })
        .cloned()
        .collect();
    *libs = filtered;

    if universal {
        return;
    }

    let client_name = format!("net.minecraftforge:forge:{full_forge_id}:client");
    let Some(Value::Array(libs)) = obj.get_mut("libraries") else {
        return;
    };
    for el in libs.iter() {
        if let Some(name) = el.get("name").and_then(|n| n.as_str()) {
            if name == client_name.as_str() {
                return;
            }
        }
    }
    let client_path = format!(
        "net/minecraftforge/forge/{full_forge_id}/forge-{full_forge_id}-client.jar"
    );
    let entry = json!({
        "name": client_name,
        "downloads": {
            "artifact": {
                "path": client_path,
                "url": "",
                "sha1": "",
                "size": 0
            }
        }
    });
    libs.push(entry);
}

pub async fn run_forge_install_client(
    app: &AppHandle,
    java_bin: &Path,
    installer_jar: &Path,
    game_dir: &Path,
) -> Result<(), String> {
    run_installer_install_client(app, java_bin, installer_jar, game_dir, "Forge").await
}

#[derive(Default)]
struct InstallerSteps {
    libraries: u32,
    patched: u32,
}

impl InstallerSteps {
    const PATCHES_PER_UPDATE: u32 = 25;

    fn feed(&mut self, line: &str) -> Option<(&'static str, u32)> {
        let line = line.trim_start();
        if line.starts_with("Considering library ") {
            self.libraries += 1;
            return Some(("progress.installerLibraries", self.libraries));
        }
        if line.starts_with("Patching ") {
            self.patched += 1;
            return (self.patched % Self::PATCHES_PER_UPDATE == 1).then_some(("progress.installerPatches", self.patched));
        }
        None
    }
}

pub async fn run_installer_install_client(
    app: &AppHandle,
    java_bin: &Path,
    installer_jar: &Path,
    game_dir: &Path,
    label: &str,
) -> Result<(), String> {
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }
    tokio::fs::create_dir_all(game_dir)
        .await
        .map_err(|e| e.to_string())?;
    let profiles = game_dir.join("launcher_profiles.json");
    if !profiles.exists() {
        tokio::fs::write(&profiles, "{\"profiles\":{}}")
            .await
            .map_err(|e| e.to_string())?;
    }

    console_bus::push(
        app,
        format!("{label}: патч клиента (installer --installClient)…"),
    );
    console_bus::emit_progress_with_variant(
        app,
        "install",
        0,
        1,
        console_bus::tr("progress.patchingClient", serde_json::json!({ "loader": label })),
        console_bus::ProgressVariant::Indeterminate,
    );

    let java_s = java_bin.to_str().ok_or_else(|| "Java: путь не UTF-8".to_string())?;
    let jar_s = installer_jar
        .to_str()
        .ok_or_else(|| format!("{label} installer: путь не UTF-8"))?;
    let game_s = game_dir
        .to_str()
        .ok_or_else(|| "gameDir: путь не UTF-8".to_string())?;

    let mut cmd = Command::new(java_s);
    cmd.arg("-jar")
        .arg(jar_s)
        .arg("--installClient")
        .arg(game_s)
        .current_dir(game_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| format!("{label} installer: не удалось запустить: {}", e))?;

    let pid = child.id().unwrap_or(0);
    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let tag = label.to_lowercase();
    let app_o = app.clone();
    let tag_o = tag.clone();
    let label_o = label.to_string();
    let log_out = tokio::spawn(jobs::carry(async move {
        if let Some(out) = stdout {
            let mut r = BufReader::new(out).lines();
            let mut steps = InstallerSteps::default();
            while let Ok(Some(line)) = r.next_line().await {
                if let Some((key, done)) = steps.feed(&line) {
                    console_bus::emit_progress_with_variant(
                        &app_o,
                        "install",
                        0,
                        1,
                        console_bus::tr(key, json!({ "loader": label_o, "done": done })),
                        console_bus::ProgressVariant::Indeterminate,
                    );
                }
                console_bus::push(&app_o, format!("[{tag_o}-install {pid}] {line}"));
            }
        }
    }));
    let app_e = app.clone();
    let tag_e = tag;
    let log_err = tokio::spawn(async move {
        if let Some(err) = stderr {
            let mut r = BufReader::new(err).lines();
            while let Ok(Some(line)) = r.next_line().await {
                console_bus::push(&app_e, format!("[{tag_e}-install {pid}] {line}"));
            }
        }
    });

    let status = child
        .wait()
        .await
        .map_err(|e| format!("{label} installer: ожидание: {}", e))?;
    let _ = log_out.await;
    let _ = log_err.await;

    if !status.success() {
        return Err(format!(
            "{label} installer --installClient завершился с кодом {:?}",
            status.code()
        ));
    }
    console_bus::push(app, format!("{label} installer: installClient завершён"));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    const ID: &str = "26.4-67.0.4";

    fn profile(main: &str, part: &str) -> Value {
        json!({ "mainClass": main, "libraries": [{ "name": format!("net.minecraftforge:forge:{ID}{part}") }] })
    }

    #[test]
    fn installer_output_turns_into_live_steps() {
        let mut steps = InstallerSteps::default();
        assert_eq!(steps.feed("Extracting json"), None);
        assert_eq!(steps.feed("Considering library trove:trove:1.0.2"), Some(("progress.installerLibraries", 1)));
        assert_eq!(steps.feed("Considering library com.google.code.gson:gson:2.10.1"), Some(("progress.installerLibraries", 2)));
        let shown: Vec<u32> = (0..60)
            .filter_map(|_| steps.feed("  Patching net/minecraft/resources/ResourceKey 1/1"))
            .map(|(_, done)| done)
            .collect();
        assert_eq!(shown, [1, 26, 51]);
    }

    #[test]
    fn new_forge_needs_the_installer_even_with_a_universal_jar() {
        assert!(installer_builds_client(&profile(FORGE_BOOTSTRAP, ":universal")));
        assert!(installer_builds_client(&profile("cpw.mods.bootstraplauncher.BootstrapLauncher", ":client")));
        assert!(!installer_builds_client(&profile("net.minecraft.launchwrapper.Launch", ":universal")));
    }

    #[test]
    fn a_missing_patched_client_is_noticed_only_for_new_forge() {
        let home = std::env::temp_dir().join(format!("bm-forge-client-{}", std::process::id()));
        let new = profile(FORGE_BOOTSTRAP, ":universal");
        assert!(bootstrap_client_missing(&new, &home));
        assert!(!bootstrap_client_missing(&profile("net.minecraft.launchwrapper.Launch", ":universal"), &home));

        let jar = forge_patched_client_jar_path(&home, ID);
        std::fs::create_dir_all(jar.parent().unwrap()).unwrap();
        let mut zip = zip::ZipWriter::new(std::fs::File::create(&jar).unwrap());
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        zip.start_file("net/minecraft/client/Minecraft.class", stored).unwrap();
        zip.write_all(&vec![7u8; 80 * 1024]).unwrap();
        for n in 0..8 {
            zip.start_file(format!("{n}.class"), stored).unwrap();
        }
        zip.finish().unwrap();
        let missing = bootstrap_client_missing(&new, &home);
        std::fs::remove_dir_all(&home).unwrap();
        assert!(!missing);
    }
}
