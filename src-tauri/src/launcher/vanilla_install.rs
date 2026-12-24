use serde_json::Value;
use std::future::Future;
use std::pin::Pin;
use tauri::AppHandle;

use crate::launcher::haul;
use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::home::HomePersist;
use crate::launcher::install_control;
use crate::launcher::java_runtime;
use crate::launcher::jobs;
use crate::launcher::loader_catalog;
use crate::launcher::fabric_meta;
use crate::launcher::forge_bm_catalog;
use crate::launcher::forge_client_jar;
use crate::launcher::forge_maven;
use crate::launcher::forge_meta;
use crate::launcher::forge_prism;
use crate::launcher::forge_signals;
use crate::launcher::neoforge_maven;
use crate::launcher::neoforge_meta;
use crate::launcher::official_vanilla;
use crate::launcher::paths;
use crate::launcher::paths::MinecraftPaths;
use crate::launcher::quilt_meta;
use crate::launcher::vanilla_prepare;
use crate::launcher::version_merge;
use crate::launcher::whole_file;

async fn finish_install_with_prepare(
    app: &AppHandle,
    home: &HomePersist,
    version_id: &str,
    json_path: &std::path::Path,
) -> Result<(), String> {
    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }
    let raw = tokio::fs::read_to_string(json_path)
        .await
        .map_err(|e| format!("version.json: {}", e))?;
    let ver_disk: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let mc = paths::MinecraftPaths::resolve(home.minecraft_directory.as_deref())?;
    let ver = version_merge::resolve_inheritance(&mc, &ver_disk)?;
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;
    java_runtime::ensure_java_for_version_manifest(app, &client, home, version_id, &ver, "install")
        .await?;
    vanilla_prepare::ensure_vanilla_assets_and_libs(app, &client, home, version_id, &ver).await?;
    console_bus::push(
        app,
        format!("Установка версии {} выполнена успешно", version_id),
    );
    Ok(())
}

pub async fn ensure_vanilla_client(
    app: &AppHandle,
    version_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    if version_id.is_empty() {
        return Err("Не выбрана версия".into());
    }
    let _version = jobs::hold(jobs::version_key(version_id)).await?;
    console_bus::emit_progress_with_variant(
        app,
        "install",
        0,
        1,
        console_bus::tr("progress.init", serde_json::json!({})),
        ProgressVariant::Indeterminate,
    );
    let res = ensure_vanilla_client_inner(app, version_id, home).await;
    if res.is_ok() {
        crate::launcher::cosmetics_mod::stock(version_id).await;
        console_bus::emit_progress_with_variant(
            app,
            "install",
            1,
            1,
            console_bus::tr("progress.installDone", serde_json::json!({ "version": version_id })),
            ProgressVariant::Success,
        );
    }
    res
}

async fn ensure_vanilla_client_inner(
    app: &AppHandle,
    version_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    if let Some(base_id) = version_id.strip_suffix("-neoforge") {
        return ensure_neoforge_client_inner(app, version_id, base_id, home).await;
    }
    if let Some(base_id) = version_id.strip_suffix("-forge") {
        return ensure_forge_client_inner(app, version_id, base_id, home).await;
    }
    if let Some(base_id) = version_id.strip_suffix("-fabric") {
        return ensure_fabric_client_inner(app, version_id, base_id, home).await;
    }
    if let Some(base_id) = version_id.strip_suffix("-quilt") {
        return ensure_quilt_client_inner(app, version_id, base_id, home).await;
    }
    ensure_plain_vanilla_client_inner(app, version_id, home).await
}

async fn ensure_forge_client_inner(
    app: &AppHandle,
    forge_id: &str,
    base_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    ensure_plain_vanilla_artifacts_only_for_loader_base(app, home, base_id).await?;

    let mc_ov = home.minecraft_directory.as_deref();
    let mc = paths::MinecraftPaths::resolve(mc_ov)?;
    let forge_json = paths::version_json_path(forge_id, mc_ov)?;
    let forge_jar = paths::version_jar_path(forge_id, mc_ov)?;
    let base_jar = paths::version_jar_path(base_id, mc_ov)?;
    let game_dir = mc.version_home_path(forge_id);

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    console_bus::push(app, format!("Forge: promotions для {}", base_id));
    let promos = forge_meta::fetch_forge_promotions(&client).await?;
    let pinned_forge = loader_catalog::LoaderPin::get(forge_id).map(|v| format!("{base_id}-{v}"));
    let full_forge = pinned_forge.or_else(|| forge_meta::resolve_full_forge_id(&promos, base_id)).ok_or_else(|| {
        format!(
            "Для Minecraft {} нет Forge в promotions_slim (нет recommended/latest)",
            base_id
        )
    })?;
    console_bus::push(app, format!("Forge: полный id {}", full_forge));

    if forge_json.exists() && forge_jar.exists() {
        let raw_cache = tokio::fs::read_to_string(&forge_json)
            .await
            .map_err(|e| e.to_string())?;
        let cached: Value = serde_json::from_str(&raw_cache).map_err(|e| e.to_string())?;
        let universal = forge_maven::merged_uses_forge_universal(&cached);
        let patched_client = forge_maven::forge_patched_client_jar_path(&game_dir, &full_forge);
        let prism_ok = forge_signals::json_uses_forge_wrapper(&cached);
        let deps_incomplete = forge_signals::prism_forge_json_missing_installer_tool_deps(&cached);
        let libs_ready = if forge_maven::starts_by_bootstrap(&cached) {
            !forge_maven::bootstrap_client_missing(&cached, &game_dir)
        } else {
            universal
                || patched_client.exists()
                || forge_client_jar::has_ready_forge_client_jar(&game_dir)
        };
        if libs_ready {
            forge_client_jar::patch_json_with_forge_client_if_missing_logged(
                app,
                forge_json.as_path(),
                &full_forge,
            );
            if !(prism_ok && deps_incomplete) {
                let libs = mc.libraries_dir(forge_id);
                forge_maven::ensure_installer_shim_under_libraries(
                    app,
                    &client,
                    &mc,
                    libs.as_path(),
                    full_forge.as_str(),
                )
                .await?;
                console_bus::push(
                    app,
                    format!("Установка Forge {} (ассеты и библиотеки)", forge_id),
                );
                return finish_install_with_prepare(app, home, forge_id, &forge_json).await;
            }
            console_bus::push(
                app,
                "Forge: профиль устарел (Prism/зависимости), переустановка…".to_string(),
            );
        }
    }

    let vanilla_raw = tokio::fs::read_to_string(mc.version_json_path(base_id))
        .await
        .map_err(|e| e.to_string())?;
    let vanilla: Value = serde_json::from_str(&vanilla_raw).map_err(|e| e.to_string())?;

    let forge_short = forge_client_jar::forge_short_version(&full_forge, base_id);
    let prism_patch =
        forge_bm_catalog::try_load_profile_patch(app, &client, &forge_short, base_id).await;

    let merged_from_prism: Option<Value> = if let Some(ref patch) = prism_patch {
        if forge_prism::prism_requires_minecraft(patch, base_id) {
            console_bus::push(
                app,
                format!("Forge {} (профиль launcher meta)", forge_short),
            );
            Some(forge_prism::merge_vanilla_with_prism(&vanilla, patch)?)
        } else {
            None
        }
    } else {
        None
    };

    let mut merged = if let Some(m) = merged_from_prism {
        m
    } else {
        console_bus::push(app, format!("Скачиваем профиль Forge {}", full_forge));
        let installer = forge_maven::ensure_installer_jar(app, &client, &mc, &full_forge).await?;
        let forge_child = forge_maven::load_forge_version_json(
            app,
            &client,
            &full_forge,
            installer.as_path(),
        )
        .await?;
        version_merge::resolve_inheritance(&mc, &forge_child)?
    };

    if let Value::Object(ref mut m) = merged {
        m.insert("id".to_string(), Value::String(forge_id.to_string()));
    }
    forge_maven::reconcile_forge_client_library(&mut merged, &full_forge);

    let parent = forge_json
        .parent()
        .ok_or_else(|| "Некорректный путь к Forge version.json".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json_pretty = serde_json::to_string_pretty(&merged).map_err(|e| e.to_string())?;
    std::fs::write(&forge_json, json_pretty).map_err(|e| e.to_string())?;

    whole_file::copy(&base_jar, &forge_jar).map_err(|e| {
        format!(
            "Не удалось скопировать client.jar {} → Forge {}: {}",
            base_id, forge_id, e
        )
    })?;

    let raw_disk = tokio::fs::read_to_string(&forge_json)
        .await
        .map_err(|e| e.to_string())?;
    let ver_disk: Value = serde_json::from_str(&raw_disk).map_err(|e| e.to_string())?;
    let ver = version_merge::resolve_inheritance(&mc, &ver_disk)?;
    let (java_bin, _) =
        java_runtime::ensure_java_for_version_manifest(app, &client, home, forge_id, &ver, "install")
            .await?;

    if forge_maven::installer_builds_client(&ver) {
        let client_jar_abs = forge_maven::forge_patched_client_jar_path(&game_dir, &full_forge);
        if !client_jar_abs.exists() || forge_maven::bootstrap_client_missing(&ver, &game_dir) {
            let installer = forge_maven::ensure_installer_jar(app, &client, &mc, &full_forge).await?;
            neoforge_maven::stage_vanilla_for_installer(&mc, base_id, &game_dir)?;
            forge_maven::run_forge_install_client(app, java_bin.as_path(), &installer, &game_dir)
                .await?;
        }
    }

    let libs = mc.libraries_dir(forge_id);
    forge_maven::ensure_installer_shim_under_libraries(
        app,
        &client,
        &mc,
        libs.as_path(),
        full_forge.as_str(),
    )
    .await?;

    finish_install_with_prepare(app, home, forge_id, &forge_json).await
}

async fn ensure_neoforge_client_inner(
    app: &AppHandle,
    neo_id: &str,
    base_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    ensure_plain_vanilla_artifacts_only_for_loader_base(app, home, base_id).await?;

    let mc_ov = home.minecraft_directory.as_deref();
    let mc = paths::MinecraftPaths::resolve(mc_ov)?;
    let neo_json = paths::version_json_path(neo_id, mc_ov)?;
    let neo_jar = paths::version_jar_path(neo_id, mc_ov)?;
    let base_jar = paths::version_jar_path(base_id, mc_ov)?;
    let game_dir = mc.version_home_path(neo_id);
    let libs = mc.libraries_dir(neo_id);

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    let installed_neo = if neo_json.is_file() && neo_jar.is_file() {
        tokio::fs::read_to_string(&neo_json)
            .await
            .ok()
            .and_then(|raw| serde_json::from_str::<Value>(&raw).ok())
            .and_then(|v| neoforge_maven::neoforge_version_from_profile(&v))
    } else {
        None
    };

    console_bus::push(app, format!("NeoForge: ищем сборку для Minecraft {}", base_id));
    let pinned_neo = loader_catalog::LoaderPin::get(neo_id);
    let wanted = match neoforge_meta::fetch_neoforge_versions(&client).await {
        Ok(all) => pinned_neo
            .or_else(|| neoforge_meta::pick_neoforge_version(&all, base_id))
            .ok_or_else(|| format!("Для Minecraft {} нет NeoForge", base_id))?,
        Err(e) => match installed_neo.clone() {
            Some(v) => {
                console_bus::push(
                    app,
                    format!("NeoForge: список версий недоступен ({}), берём установленную {}", e, v),
                );
                v
            }
            None => return Err(format!("NeoForge: не удалось получить список версий: {}", e)),
        },
    };
    console_bus::push(app, format!("NeoForge: версия {}", wanted));

    if installed_neo.as_deref() == Some(wanted.as_str())
        && neoforge_maven::patched_client_probably_ready(&libs, &wanted)
    {
        console_bus::push(
            app,
            format!("Установка NeoForge {} (ассеты и библиотеки)", neo_id),
        );
        return finish_install_with_prepare(app, home, neo_id, &neo_json).await;
    }

    let installer = neoforge_maven::ensure_installer_jar(app, &client, &mc, &wanted).await?;
    let mut profile = neoforge_maven::read_installer_profile(&installer)?;
    if let Value::Object(ref mut m) = profile {
        m.insert("id".to_string(), Value::String(neo_id.to_string()));
        m.insert("inheritsFrom".to_string(), Value::String(base_id.to_string()));
    }

    let parent = neo_json
        .parent()
        .ok_or_else(|| "Некорректный путь к NeoForge version.json".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json_pretty = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    std::fs::write(&neo_json, json_pretty).map_err(|e| e.to_string())?;

    whole_file::copy(&base_jar, &neo_jar).map_err(|e| {
        format!(
            "Не удалось скопировать client.jar {} → NeoForge {}: {}",
            base_id, neo_id, e
        )
    })?;

    let ver = version_merge::resolve_inheritance(&mc, &profile)?;
    let (java_bin, _) =
        java_runtime::ensure_java_for_version_manifest(app, &client, home, neo_id, &ver, "install")
            .await?;

    let patched = neoforge_maven::patched_client_path(&installer, &libs)?;
    if !patched.is_file() {
        neoforge_maven::stage_vanilla_for_installer(&mc, base_id, &game_dir)?;
        forge_maven::run_installer_install_client(
            app,
            java_bin.as_path(),
            &installer,
            &game_dir,
            "NeoForge",
        )
        .await?;
        if !patched.is_file() {
            return Err(format!(
                "NeoForge: установщик не создал {}",
                paths::path_for_display(patched.as_path())
            ));
        }
    }

    finish_install_with_prepare(app, home, neo_id, &neo_json).await
}

fn ensure_inherits_from_chain_written<'a>(
    app: &'a AppHandle,
    client: &'a reqwest::Client,
    manifest: &'a Value,
    ver_json: &'a Value,
    mc_ov: Option<&'a str>,
) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send + 'a>> {
    Box::pin(async move {
        let Some(parent_id) = ver_json
            .get("inheritsFrom")
            .and_then(|x| x.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(());
        };
        let parent_path = paths::version_json_path(parent_id, mc_ov)?;
        if parent_path.is_file() {
            let raw = tokio::fs::read_to_string(&parent_path)
                .await
                .map_err(|e| e.to_string())?;
            let parent_val: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
            return ensure_inherits_from_chain_written(app, client, manifest, &parent_val, mc_ov).await;
        }
        let Some((url, listing_sha)) =
            official_vanilla::find_manifest_version_url_and_sha(manifest, parent_id)
        else {
            return Err(format!(
                "inheritsFrom «{}»: нет в манифесте Mojang (нужен родительский профиль)",
                parent_id
            ));
        };
        if install_control::cancel_requested() {
            return Err("Отменено".into());
        }
        console_bus::push(app, format!("GET {}", url));
        let got = haul::bytes(client, std::slice::from_ref(&url), &haul::Sum::sha1(&listing_sha))
            .await
            .map_err(|e| jobs::unless_cancelled(e, &format!("version.json {parent_id}")))?;
        if official_vanilla::sha1_hex(&got) != listing_sha.to_lowercase() {
            return Err(format!(
                "SHA1 профиля {} не совпадает с манифестом Mojang",
                parent_id
            ));
        }
        let parent_val: Value = serde_json::from_slice(&got).map_err(|e| e.to_string())?;
        ensure_inherits_from_chain_written(app, client, manifest, &parent_val, mc_ov).await?;
        let parent_json_path = paths::version_json_path(parent_id, mc_ov)?;
        let parent_dir = parent_json_path
            .parent()
            .ok_or_else(|| "Некорректный путь к version.json родителя".to_string())?;
        tokio::fs::create_dir_all(parent_dir)
            .await
            .map_err(|e| e.to_string())?;
        let pretty = serde_json::to_string_pretty(&parent_val).map_err(|e| e.to_string())?;
        tokio::fs::write(&parent_json_path, pretty.as_bytes())
            .await
            .map_err(|e| e.to_string())?;
        official_vanilla::write_launcher_package_sidecar(parent_id, &got, listing_sha.as_str())
            .await?;
        console_bus::push(
            app,
            format!("Записан родительский профиль {} (inheritsFrom)", parent_id),
        );
        Ok(())
    })
}

async fn install_plain_vanilla_package_from_network(
    app: &AppHandle,
    client: &reqwest::Client,
    home: &HomePersist,
    version_id: &str,
    run_libraries_prepare: bool,
) -> Result<(), String> {
    let mc_ov = home.minecraft_directory.as_deref();
    let jar = paths::version_jar_path(version_id, mc_ov)?;
    let json_path = paths::version_json_path(version_id, mc_ov)?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    let manifest = official_vanilla::load_or_fetch_manifest_v2(client).await?;
    console_bus::push(
        app,
        format!(
            "Манифест: {} (версий в списке ~{})",
            official_vanilla::VERSION_MANIFEST_V2_URL,
            manifest
                .get("versions")
                .and_then(|v| v.as_array())
                .map(|a| a.len())
                .unwrap_or(0)
        ),
    );

    let (detail_url, listing_sha) =
        official_vanilla::find_manifest_version_url_and_sha(&manifest, version_id).ok_or_else(
            || {
                format!(
                    "Версии {} нет в официальном манифесте (только чистая ваниль из списка)",
                    version_id
                )
            },
        )?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    console_bus::push(app, format!("GET {}", detail_url));
    let bytes = haul::bytes(client, std::slice::from_ref(&detail_url), &haul::Sum::sha1(&listing_sha))
        .await
        .map_err(|e| jobs::unless_cancelled(e, "version.json"))?;
    if official_vanilla::sha1_hex(&bytes) != listing_sha.to_lowercase() {
        return Err(format!(
            "SHA1 version.json для {} не совпадает с манифестом Mojang",
            version_id
        ));
    }
    let ver_json: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;

    ensure_inherits_from_chain_written(app, client, &manifest, &ver_json, mc_ov).await?;

    let parent = json_path
        .parent()
        .ok_or_else(|| "Некорректный путь к version.json".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json_pretty = serde_json::to_string_pretty(&ver_json).map_err(|e| e.to_string())?;
    whole_file::write(&json_path, json_pretty.as_bytes())?;
    official_vanilla::write_launcher_package_sidecar(version_id, &bytes, listing_sha.as_str())
        .await?;

    let mc = MinecraftPaths::resolve(mc_ov)?;
    let raw_disk = tokio::fs::read_to_string(&json_path)
        .await
        .map_err(|e| e.to_string())?;
    let ver_disk: Value = serde_json::from_str(&raw_disk).map_err(|e| e.to_string())?;
    let merged = version_merge::resolve_inheritance(&mc, &ver_disk)?;

    let jar_url = merged
        .get("downloads")
        .and_then(|d| d.get("client"))
        .and_then(|c| c.get("url"))
        .and_then(|u| u.as_str())
        .ok_or_else(|| {
            "В profile версии нет downloads.client (слишком старая или не ваниль)".to_string()
        })?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    console_bus::push(app, format!("GET {}", jar_url));
    let jar_sha = merged["downloads"]["client"]["sha1"].as_str().unwrap_or_default();
    let jar_bytes = haul::bytes(client, &[jar_url.to_string()], &haul::Sum::sha1(jar_sha))
        .await
        .map_err(|e| jobs::unless_cancelled(e, "client.jar"))?;
    let n = jar_bytes.len();
    console_bus::push(app, format!("client.jar: получено {} байт, запись на диск…", n));

    whole_file::write(&jar, &jar_bytes)?;
    console_bus::push(
        app,
        format!("client.jar записан: {}", paths::path_for_display(&jar)),
    );

    if run_libraries_prepare {
        finish_install_with_prepare(app, home, version_id, &json_path).await?;
    }
    Ok(())
}

async fn ensure_plain_vanilla_artifacts_only_for_loader_base(
    app: &AppHandle,
    home: &HomePersist,
    base_id: &str,
) -> Result<(), String> {
    let mc_ov = home.minecraft_directory.as_deref();
    let jar = paths::version_jar_path(base_id, mc_ov)?;
    let json_path = paths::version_json_path(base_id, mc_ov)?;
    let ready = || jar.exists() && json_path.exists();
    if ready() {
        return Ok(());
    }
    let _base = jobs::hold(jobs::version_key(base_id)).await?;
    if ready() {
        return Ok(());
    }
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    install_plain_vanilla_package_from_network(app, &client, home, base_id, false).await
}

pub async fn redownload_plain_vanilla_from_mojang(
    app: &AppHandle,
    home: &HomePersist,
    base_version_id: &str,
) -> Result<(), String> {
    let _version = jobs::hold(jobs::version_key(base_version_id)).await?;
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;
    install_plain_vanilla_package_from_network(app, &client, home, base_version_id, true).await
}

async fn ensure_plain_vanilla_client_inner(
    app: &AppHandle,
    version_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    let mc_ov = home.minecraft_directory.as_deref();
    let jar = paths::version_jar_path(version_id, mc_ov)?;
    let json_path = paths::version_json_path(version_id, mc_ov)?;
    if jar.exists() && json_path.exists() {
        console_bus::push(
            app,
            format!("Установка версии {} (ассеты и библиотеки)", version_id),
        );
        return finish_install_with_prepare(app, home, version_id, &json_path).await;
    }

    console_bus::push(app, format!("Установка версии {}", version_id));

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    install_plain_vanilla_package_from_network(app, &client, home, version_id, true).await
}

async fn ensure_fabric_client_inner(
    app: &AppHandle,
    fabric_id: &str,
    base_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    ensure_plain_vanilla_artifacts_only_for_loader_base(app, home, base_id).await?;

    let mc_ov = home.minecraft_directory.as_deref();
    let fabric_json = paths::version_json_path(fabric_id, mc_ov)?;
    let fabric_jar = paths::version_jar_path(fabric_id, mc_ov)?;
    let base_jar = paths::version_jar_path(base_id, mc_ov)?;

    if fabric_json.exists() && fabric_jar.exists() {
        console_bus::push(
            app,
            format!(
                "Установка Fabric {} (ассеты и библиотеки)",
                fabric_id
            ),
        );
        return finish_install_with_prepare(app, home, fabric_id, &fabric_json).await;
    }

    console_bus::push(app, format!("Fabric: профиль для {}", base_id));
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    let profile = fabric_meta::fetch_fabric_profile_json(&client, base_id, loader_catalog::LoaderPin::get(fabric_id).as_deref()).await?;

    let parent = fabric_json
        .parent()
        .ok_or_else(|| "Некорректный путь к Fabric version.json".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json_pretty = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    std::fs::write(&fabric_json, json_pretty).map_err(|e| e.to_string())?;

    whole_file::copy(&base_jar, &fabric_jar).map_err(|e| {
        format!(
            "Не удалось скопировать client.jar {} → Fabric {}: {}",
            base_id, fabric_id, e
        )
    })?;

    finish_install_with_prepare(app, home, fabric_id, &fabric_json).await
}

async fn ensure_quilt_client_inner(
    app: &AppHandle,
    quilt_id: &str,
    base_id: &str,
    home: &HomePersist,
) -> Result<(), String> {
    ensure_plain_vanilla_artifacts_only_for_loader_base(app, home, base_id).await?;

    let mc_ov = home.minecraft_directory.as_deref();
    let quilt_json = paths::version_json_path(quilt_id, mc_ov)?;
    let quilt_jar = paths::version_jar_path(quilt_id, mc_ov)?;
    let base_jar = paths::version_jar_path(base_id, mc_ov)?;

    if quilt_json.exists() && quilt_jar.exists() {
        console_bus::push(
            app,
            format!("Установка Quilt {} (ассеты и библиотеки)", quilt_id),
        );
        return finish_install_with_prepare(app, home, quilt_id, &quilt_json).await;
    }

    console_bus::push(app, format!("Quilt: профиль для {}", base_id));
    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(180))
        .build()
        .map_err(|e| e.to_string())?;

    let supported = quilt_meta::fetch_quilt_game_version_ids(&client).await?;
    if !supported.contains(base_id) {
        return Err(format!("Quilt не поддерживает версию: {}", base_id));
    }

    let profile = quilt_meta::fetch_quilt_profile_json(&client, base_id, loader_catalog::LoaderPin::get(quilt_id).as_deref()).await?;

    let parent = quilt_json
        .parent()
        .ok_or_else(|| "Некорректный путь к Quilt version.json".to_string())?;
    std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    let json_pretty = serde_json::to_string_pretty(&profile).map_err(|e| e.to_string())?;
    std::fs::write(&quilt_json, json_pretty).map_err(|e| e.to_string())?;

    whole_file::copy(&base_jar, &quilt_jar).map_err(|e| {
        format!(
            "Не удалось скопировать client.jar {} → Quilt {}: {}",
            base_id, quilt_id, e
        )
    })?;

    finish_install_with_prepare(app, home, quilt_id, &quilt_json).await
}
