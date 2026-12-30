use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::AppHandle;
use tokio::sync::Semaphore;
use tokio::task::JoinSet;
use zip::ZipArchive;

use crate::launcher::console_bus;
use crate::launcher::forge_client_jar;
use crate::launcher::forge_signals;
use crate::launcher::haul;
use crate::launcher::install_control;
use crate::launcher::jobs;
use crate::launcher::launcher_log;
use crate::launcher::mc_rules;
use crate::launcher::whole_file;

const LIB_FETCH_CONCURRENCY: usize = crate::launcher::haul::gate::DOWNLOADS_MOST as usize;
const LIB_EMIT_EVERY: Duration = Duration::from_millis(100);

struct LibJob {
    rel: String,
    urls: Vec<String>,
    sha1: Option<String>,
    dst: PathBuf,
    size: u64,
}

fn artifact_sources(art: &serde_json::Map<String, Value>, primary: &str) -> (Vec<String>, Option<String>) {
    let mut urls = vec![primary.to_string()];
    let mirrors = art.get("mirrors").and_then(|m| m.as_array());
    for u in mirrors.into_iter().flatten().filter_map(|u| u.as_str()).map(str::trim) {
        if u.starts_with("https://") && !urls.iter().any(|x| x == u) {
            urls.push(u.to_string());
        }
    }
    (urls, listed_sha1(art))
}

fn listed_sha1(entry: &serde_json::Map<String, Value>) -> Option<String> {
    entry
        .get("sha1")
        .and_then(|s| s.as_str())
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| s.len() == 40)
}

async fn download_checked(client: &reqwest::Client, urls: &[String], sha1: Option<&str>) -> Result<Vec<u8>, String> {
    haul::bytes(client, urls, &haul::Sum::sha1(sha1.unwrap_or_default())).await
}

fn plan_prefetch(libs: &[Value], libs_root: &Path) -> Vec<LibJob> {
    let mut seen = HashSet::new();
    libs.iter()
        .filter_map(|el| {
            let lib = el.as_object()?;
            if !mc_rules::library_allowed(lib) {
                return None;
            }
            let art = lib.get("downloads")?.get("artifact")?.as_object()?;
            let rel = art.get("path")?.as_str()?.to_string();
            let url = art.get("url")?.as_str()?.trim().to_string();
            if !url.starts_with("https://") || !seen.insert(rel.clone()) {
                return None;
            }
            let dst = libs_root.join(&rel);
            if dst.metadata().map(|m| m.len() > 0).unwrap_or(false) {
                return None;
            }
            let size = art.get("size").and_then(|s| s.as_u64()).unwrap_or(0);
            let (urls, sha1) = artifact_sources(art, &url);
            Some(LibJob { rel, urls, sha1, dst, size })
        })
        .collect()
}

fn emit_libraries_bytes(app: &AppHandle, files: u32, files_total: u32, bytes: u64, bytes_total: u64) {
    let kb = |b: u64| (b / 1024).min(u32::MAX as u64) as u32;
    let mb = |b: u64| format!("{:.1}", b as f64 / 1_048_576.0);
    let (done, total) = if bytes_total > 0 { (kb(bytes), kb(bytes_total)) } else { (files, files_total) };
    console_bus::emit_progress(
        app,
        "libraries",
        done,
        total.max(1),
        console_bus::tr(
            "progress.librariesBytes",
            serde_json::json!({ "done": files, "total": files_total, "got": mb(bytes), "all": mb(bytes_total) }),
        ),
    );
}

async fn prefetch_libraries(app: &AppHandle, client: &reqwest::Client, jobs: Vec<LibJob>) -> Result<(), String> {
    if jobs.is_empty() {
        return Ok(());
    }
    let files_total = jobs.len() as u32;
    let bytes_total: u64 = jobs.iter().map(|j| j.size).sum();
    console_bus::push(
        app,
        format!(
            "Библиотеки: качаю {files_total} файлов ({:.1} МБ) в {LIB_FETCH_CONCURRENCY} потоков",
            bytes_total as f64 / 1_048_576.0
        ),
    );
    emit_libraries_bytes(app, 0, files_total, 0, bytes_total);
    let sem = Arc::new(Semaphore::new(LIB_FETCH_CONCURRENCY));
    let mut set = JoinSet::new();
    for j in jobs {
        let sem = Arc::clone(&sem);
        let cli = client.clone();
        let app_t = app.clone();
        set.spawn(jobs::carry(async move {
            let _permit = sem.acquire().await.map_err(|_| "семафор закрыт".to_string())?;
            if install_control::cancel_requested() {
                return Err("Отменено".to_string());
            }
            console_bus::push(&app_t, format!("Библиотека: загрузка {}", j.rel));
            match download_checked(&cli, &j.urls, j.sha1.as_deref()).await {
                Ok(bytes) => {
                    whole_file::save(&j.dst, &bytes).await?;
                    console_bus::push(&app_t, format!("Библиотека: записана {} ({} байт)", j.rel, bytes.len()));
                }
                Err(e) => console_bus::push(
                    &app_t,
                    format!("Библиотека {}: не скачалась сразу ({e}), попробую ещё раз по очереди", j.rel),
                ),
            }
            Ok(j.size)
        }));
    }
    let (mut files, mut bytes) = (0u32, 0u64);
    let mut last = Instant::now();
    while let Some(joined) = set.join_next().await {
        if install_control::cancel_requested() {
            set.abort_all();
            return Err("Отменено".into());
        }
        match joined {
            Ok(Ok(size)) => {
                files += 1;
                bytes += size;
                if last.elapsed() >= LIB_EMIT_EVERY {
                    last = Instant::now();
                    emit_libraries_bytes(app, files, files_total, bytes, bytes_total);
                }
            }
            Ok(Err(e)) => {
                set.abort_all();
                return Err(e);
            }
            Err(e) => {
                set.abort_all();
                return Err(format!("задача библиотеки: {e}"));
            }
        }
    }
    emit_libraries_bytes(app, files_total, files_total, bytes_total, bytes_total);
    Ok(())
}

fn maven_rel_from_name(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let group_path = parts[0].replace('.', "/");
    let artifact = parts[1];
    let ver = parts[2];
    let mut fname = format!("{}-{}.jar", artifact, ver);
    if parts.len() >= 4 && !parts[3].is_empty() {
        let ext = parts.get(4).copied().unwrap_or("jar");
        fname = format!("{}-{}-{}.{}", artifact, ver, parts[3], ext);
    }
    Some(format!("{}/{}/{}/{}", group_path, artifact, ver, fname))
}

fn maven_default_url(rel_path: &str) -> String {
    format!(
        "https://libraries.minecraft.net/{}",
        rel_path.replace('\\', "/")
    )
}

fn maven_artifact_url_with_repo_base(repo_base: &str, rel_path: &str) -> String {
    let b = repo_base.trim_end_matches('/');
    format!("{}/{}", b, rel_path.replace('\\', "/"))
}

fn unzip_natives(bytes: &[u8], natives_dir: &Path) -> Result<(), String> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor).map_err(|e| e.to_string())?;
    for i in 0..archive.len() {
        let mut file = archive.by_index(i).map_err(|e| e.to_string())?;
        let name = match file.enclosed_name() {
            Some(n) => n.to_owned(),
            None => continue,
        };
        let out = natives_dir.join(&name);
        if file.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).map_err(|e| e.to_string())?;
        if std::fs::read(&out).is_ok_and(|have| have == buf) {
            continue;
        }
        if let Err(e) = std::fs::write(&out, &buf) {
            if !out.is_file() {
                return Err(format!("{}: {}", out.display(), e));
            }
            launcher_log::append_line(&format!(
                "{} занят другой запущенной игрой ({e}) — оставляю как есть",
                out.display()
            ));
        }
    }
    Ok(())
}

fn native_classifier_keys() -> &'static [&'static str] {
    if cfg!(target_os = "windows") {
        &["natives-windows"]
    } else if cfg!(target_os = "macos") {
        &["natives-osx", "natives-macos"]
    } else {
        &["natives-linux"]
    }
}

async fn fetch_native_classifier(
    app: &AppHandle,
    client: &reqwest::Client,
    downloads: &serde_json::Map<String, Value>,
    classifier_key: &str,
    libs_root: &Path,
    natives_dir: &Path,
) -> Result<(), String> {
    let classifiers = match downloads.get("classifiers").and_then(|c| c.as_object()) {
        Some(c) => c,
        None => return Ok(()),
    };
    let nat = match classifiers.get(classifier_key).and_then(|x| x.as_object()) {
        Some(n) => n,
        None => return Ok(()),
    };
    let url = nat
        .get("url")
        .and_then(|u| u.as_str())
        .ok_or_else(|| "native: нет url".to_string())?;
    let path = nat
        .get("path")
        .and_then(|p| p.as_str())
        .ok_or_else(|| "native: нет path".to_string())?;
    let dst_meta = libs_root.join(path);
    let bytes = if dst_meta.exists() {
        console_bus::push(
            app,
            format!(
                "native {} уже есть: {}",
                classifier_key,
                dst_meta.display()
            ),
        );
        tokio::fs::read(&dst_meta)
            .await
            .map_err(|e| e.to_string())?
    } else {
        console_bus::push(app, format!("GET {}", url));
        console_bus::push(
            app,
            format!("native {}: загрузка {}", classifier_key, path),
        );
        let (urls, sha1) = artifact_sources(nat, url);
        let b = download_checked(client, &urls, sha1.as_deref()).await?;
        whole_file::save(&dst_meta, &b).await?;
        b
    };
    unzip_natives(&bytes, natives_dir)?;
    Ok(())
}

fn is_forge_client_rel_path(rel: &str) -> bool {
    let u = rel.replace('\\', "/");
    u.contains("/net/minecraftforge/forge/") && u.ends_with("-client.jar")
}

fn lib_is_forge_client_cp_strip(el: &Value) -> bool {
    let Some(o) = el.as_object() else {
        return false;
    };
    if let Some(rel) = o
        .get("downloads")
        .and_then(|d| d.as_object())
        .and_then(|dl| dl.get("artifact"))
        .and_then(|a| a.as_object())
        .and_then(|art| art.get("path"))
        .and_then(|p| p.as_str())
    {
        if is_forge_client_rel_path(rel) {
            return true;
        }
    }
    if let Some(name) = o.get("name").and_then(|n| n.as_str()) {
        if name.starts_with("net.minecraftforge:forge:") && name.ends_with(":client") {
            return true;
        }
    }
    false
}

fn strip_forge_client_libraries(ver: &Value) -> Value {
    let mut out = ver.clone();
    if let Value::Object(map) = &mut out {
        if let Some(Value::Array(libs)) = map.get("libraries").cloned() {
            let filtered: Vec<Value> = libs
                .into_iter()
                .filter(|el| !lib_is_forge_client_cp_strip(el))
                .collect();
            map.insert("libraries".into(), Value::Array(filtered));
        }
    }
    out
}

fn version_json_for_library_install(
    app: &AppHandle,
    ver: &Value,
    version_id: &str,
    game_dir: &Path,
) -> Value {
    if !forge_signals::json_uses_forge_wrapper(ver) {
        return ver.clone();
    }
    if !ver.get("libraries").and_then(|l| l.as_array()).is_some() {
        return ver.clone();
    }
    let native_forge_bootstrap_cp = forge_signals::is_forge_version_id(version_id)
        && forge_client_jar::patched_forge_client_ready_for_native_launch(game_dir);
    if native_forge_bootstrap_cp {
        console_bus::push(
            app,
            "Forge: forge-client остаётся в classpath (ForgeBootstrap, локальный client.jar)",
        );
        return ver.clone();
    }
    console_bus::push(
        app,
        "ForgeWrapper: убираем forge-client из списка libraries до готового installClient (как Prism/BM)",
    );
    strip_forge_client_libraries(ver)
}

pub async fn ensure_libraries(
    app: &AppHandle,
    client: &reqwest::Client,
    libs_root: &Path,
    natives_dir: &Path,
    ver: &Value,
    version_id: &str,
    game_dir: &Path,
) -> Result<Vec<PathBuf>, String> {
    let ver_install = crate::launcher::mac_arm_lwjgl::for_this_mac(version_json_for_library_install(app, ver, version_id, game_dir));
    let libraries: Vec<Value> = ver_install
        .get("libraries")
        .and_then(|l| l.as_array())
        .cloned()
        .ok_or_else(|| "version.json: нет libraries".to_string())?;
    let maven_files: Vec<Value> = ver_install
        .get("mavenFiles")
        .and_then(|x| x.as_array())
        .cloned()
        .unwrap_or_default();

    let arr = libraries.as_slice();
    let maven_slice = maven_files.as_slice();

    let classifier_keys = native_classifier_keys();
    let total_libs = arr.len() as u32;

    for el in arr.iter().chain(maven_slice.iter()) {
        if install_control::cancel_requested() {
            return Err("Отменено".into());
        }
        let lib = match el.as_object() {
            Some(o) => o,
            None => continue,
        };
        if !mc_rules::library_allowed(lib) {
            continue;
        }
        if let Some(dl) = lib.get("downloads").and_then(|d| d.as_object()) {
            for ck in classifier_keys {
                fetch_native_classifier(app, client, dl, ck, libs_root, natives_dir).await?;
            }
        }
    }

    prefetch_libraries(app, client, plan_prefetch(arr, libs_root)).await?;

    let mut classpath: Vec<PathBuf> = Vec::new();

    for (idx, el) in arr.iter().enumerate() {
        if install_control::cancel_requested() {
            return Err("Отменено".into());
        }
        console_bus::emit_progress(
            app,
            "libraries",
            idx as u32 + 1,
            total_libs.max(1),
            console_bus::tr("progress.libraries", serde_json::json!({ "done": idx + 1, "total": arr.len() })),
        );
        let lib = match el.as_object() {
            Some(o) => o,
            None => continue,
        };
        if !mc_rules::library_allowed(lib) {
            continue;
        }

        let downloads = lib.get("downloads").and_then(|d| d.as_object());

        if let Some(dl) = downloads {
            if let Some(art) = dl.get("artifact").and_then(|a| a.as_object()) {
                let rel_path = art
                    .get("path")
                    .and_then(|p| p.as_str())
                    .map(|s| s.to_string())
                    .or_else(|| {
                        lib.get("name")
                            .and_then(|n| n.as_str())
                            .and_then(maven_rel_from_name)
                    })
                    .ok_or_else(|| format!("Библиотека {}: нет path/name", idx))?;

                let mut url_str = art
                    .get("url")
                    .and_then(|u| u.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if url_str.is_empty() {
                    url_str = lib
                        .get("url")
                        .and_then(|x| x.as_str())
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(|base| maven_artifact_url_with_repo_base(base, &rel_path))
                        .unwrap_or_else(|| maven_default_url(&rel_path));
                }

                let dst = libs_root.join(&rel_path);
                let optional = lib
                    .get("optional")
                    .and_then(|o| o.as_bool())
                    .unwrap_or(false)
                    || rel_path.contains("tv/twitch/")
                    || rel_path.contains("lwjgl-platform")
                    || rel_path.contains("jinput-platform");

                if dst.exists() && dst.metadata().map(|m| m.len() > 0).unwrap_or(false) {
                    console_bus::push(
                        app,
                        format!("Библиотека уже есть: {}", rel_path),
                    );
                    classpath.push(dst);
                    continue;
                }

                console_bus::push(app, format!("GET {}", url_str));
                console_bus::push(
                    app,
                    format!("Библиотека: загрузка {}", rel_path),
                );

                let (urls, sha1) = artifact_sources(art, &url_str);
                match download_checked(client, &urls, sha1.as_deref()).await {
                    Ok(bytes) => {
                        whole_file::save(&dst, &bytes).await?;
                        classpath.push(dst);
                        console_bus::push(
                            app,
                            format!(
                                "Библиотека: записана {} ({} байт)",
                                rel_path,
                                bytes.len()
                            ),
                        );
                    }
                    Err(e) => {
                        if optional {
                            console_bus::push(
                                app,
                                format!("Пропуск опциональной lib: {}", rel_path),
                            );
                            continue;
                        }
                        return Err(e);
                    }
                }
            }
        } else if let Some(name) = lib.get("name").and_then(|n| n.as_str()) {
            let rel_path =
                maven_rel_from_name(name).ok_or_else(|| format!("Координата lib: {}", name))?;
            let url_str = lib
                .get("url")
                .and_then(|x| x.as_str())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(|base| maven_artifact_url_with_repo_base(base, &rel_path))
                .unwrap_or_else(|| maven_default_url(&rel_path));
            let dst = libs_root.join(&rel_path);
            if dst.exists() {
                console_bus::push(app, format!("Библиотека уже есть (legacy): {}", rel_path));
                classpath.push(dst);
                continue;
            }
            console_bus::push(app, format!("GET {}", url_str));
            console_bus::push(
                app,
                format!("Библиотека (legacy): загрузка {}", rel_path),
            );
            let bytes = download_checked(client, &[url_str], listed_sha1(lib).as_deref()).await?;
            whole_file::save(&dst, &bytes).await?;
            classpath.push(dst);
            console_bus::push(
                app,
                format!(
                    "Библиотека (legacy): записана {} ({} байт)",
                    rel_path,
                    bytes.len()
                ),
            );
        }
    }

    if !maven_slice.is_empty() {
        for (mi, el) in maven_slice.iter().enumerate() {
            if install_control::cancel_requested() {
                return Err("Отменено".into());
            }
            console_bus::emit_progress(
                app,
                "libraries",
                (arr.len() + mi) as u32 + 1,
                (arr.len() + maven_slice.len()).max(1) as u32,
                console_bus::tr("progress.libraries", serde_json::json!({ "done": arr.len() + mi + 1, "total": arr.len() + maven_slice.len() })),
            );
            let lib = match el.as_object() {
                Some(o) => o,
                None => continue,
            };
            if !mc_rules::library_allowed(lib) {
                continue;
            }

            let downloads = lib.get("downloads").and_then(|d| d.as_object());

            if let Some(dl) = downloads {
                if let Some(art) = dl.get("artifact").and_then(|a| a.as_object()) {
                    let rel_path = art
                        .get("path")
                        .and_then(|p| p.as_str())
                        .map(|s| s.to_string())
                        .or_else(|| {
                            lib.get("name")
                                .and_then(|n| n.as_str())
                                .and_then(maven_rel_from_name)
                        })
                        .ok_or_else(|| format!("mavenFile {}: нет path/name", mi))?;

                    let mut url_str = art
                        .get("url")
                        .and_then(|u| u.as_str())
                        .unwrap_or("")
                        .trim()
                        .to_string();
                    if url_str.is_empty() {
                        url_str = lib
                            .get("url")
                            .and_then(|x| x.as_str())
                            .map(str::trim)
                            .filter(|s| !s.is_empty())
                            .map(|base| maven_artifact_url_with_repo_base(base, &rel_path))
                            .unwrap_or_else(|| maven_default_url(&rel_path));
                    }

                    let dst = libs_root.join(&rel_path);
                    let optional = lib
                        .get("optional")
                        .and_then(|o| o.as_bool())
                        .unwrap_or(false)
                        || rel_path.contains("tv/twitch/")
                        || rel_path.contains("lwjgl-platform")
                        || rel_path.contains("jinput-platform");

                    if dst.exists() && dst.metadata().map(|m| m.len() > 0).unwrap_or(false) {
                        console_bus::push(
                            app,
                            format!("mavenFile уже есть: {}", rel_path),
                        );
                        continue;
                    }

                    console_bus::push(app, format!("GET mavenFile {}", url_str));
                    let (urls, sha1) = artifact_sources(art, &url_str);
                    match download_checked(client, &urls, sha1.as_deref()).await {
                        Ok(bytes) => {
                            whole_file::save(&dst, &bytes).await?;
                            console_bus::push(
                                app,
                                format!(
                                    "mavenFile: записан {} ({} байт)",
                                    rel_path,
                                    bytes.len()
                                ),
                            );
                        }
                        Err(e) => {
                            if optional {
                                console_bus::push(
                                    app,
                                    format!("Пропуск опционального mavenFile: {}", rel_path),
                                );
                                continue;
                            }
                            return Err(e);
                        }
                    }
                }
            } else if let Some(name) = lib.get("name").and_then(|n| n.as_str()) {
                let rel_path = maven_rel_from_name(name)
                    .ok_or_else(|| format!("mavenFile координата: {}", name))?;
                let url_str = lib
                    .get("url")
                    .and_then(|x| x.as_str())
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|base| maven_artifact_url_with_repo_base(base, &rel_path))
                    .unwrap_or_else(|| maven_default_url(&rel_path));
                let dst = libs_root.join(&rel_path);
                if dst.exists() {
                    console_bus::push(
                        app,
                        format!("mavenFile уже есть (legacy): {}", rel_path),
                    );
                    continue;
                }
                console_bus::push(app, format!("GET mavenFile {}", url_str));
                let bytes = download_checked(client, &[url_str], listed_sha1(lib).as_deref()).await?;
                whole_file::save(&dst, &bytes).await?;
                console_bus::push(
                    app,
                    format!(
                        "mavenFile (legacy): записан {} ({} байт)",
                        rel_path,
                        bytes.len()
                    ),
                );
            }
        }
    }

    let mut seen = HashMap::<PathBuf, ()>::new();
    let mut deduped: Vec<PathBuf> = Vec::new();
    for p in classpath {
        let key = std::fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
        if seen.insert(key, ()).is_none() {
            deduped.push(p);
        }
    }

    Ok(deduped)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const SUM: &str = "71d793d0a5a42e3dfe78eb882abc2523a2c6b496";
    const URL: &str = "https://libraries.minecraft.net/a/b/1/b-1.jar";

    fn sources(art: Value) -> (Vec<String>, Option<String>) {
        artifact_sources(art.as_object().unwrap(), URL)
    }

    #[test]
    fn mojang_artifact_without_mirrors_keeps_its_sha1() {
        let (urls, sha1) = sources(json!({ "path": "a/b/1/b-1.jar", "url": URL, "sha1": SUM.to_uppercase(), "size": 3 }));
        assert_eq!(urls, [URL]);
        assert_eq!(sha1.as_deref(), Some(SUM));
    }

    #[test]
    fn mirrors_only_add_links() {
        let (urls, sha1) = sources(json!({ "sha1": SUM, "mirrors": ["https://b0b0b0.dev/b.jar", URL, "http://plain.example/b.jar"] }));
        assert_eq!(urls, [URL, "https://b0b0b0.dev/b.jar"]);
        assert_eq!(sha1.as_deref(), Some(SUM));
    }

    #[test]
    fn missing_or_broken_sha1_is_not_invented() {
        assert_eq!(sources(json!({})).1, None);
        assert_eq!(sources(json!({ "sha1": "" })).1, None);
    }

    #[test]
    fn prefetch_carries_the_sha1() {
        let libs = [json!({ "name": "a:b:1", "downloads": { "artifact": { "path": "a/b/1/b-1.jar", "url": URL, "sha1": SUM } } })];
        let plan = plan_prefetch(&libs, Path::new("no-such-libraries-folder"));
        assert_eq!(plan[0].sha1.as_deref(), Some(SUM));
    }
}
