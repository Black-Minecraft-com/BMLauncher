#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod launcher;

use tauri::Manager;

use launcher::{
    accounts_msa_client_id, accounts_msa_client_id_set, curseforge_key_state, curseforge_key_set, discord_presence_sync, discord_presence_texts, home_load, home_save, streamer_mode_set, instances_category_add_row, instances_category_create, instances_category_update, instances_category_icon_set,
    instances_category_delete, instances_category_remove_row, instances_browse_list,
    instances_browse_reveal, instances_browse_upload, instances_browse_upload_abort, instances_browse_open,
    servers_search, servers_details, instance_screenshots, instance_screenshot_delete, instance_worlds, instance_world_copies, instance_world_restore, parent_gate_get, parent_gate_set, kid_reveal_if_idle, instance_mods, instance_pack_load, instance_mod_set_enabled, instance_mod_links, instance_mods_remove, content_groups_load, content_groups_save, instance_mod_duplicates, instance_mod_duplicate_remove, instance_pack_list, instance_pack_set_enabled, instance_pack_remove, instance_watch, instances_create_copy, instances_delete,
    instances_favorite_add, instances_favorite_remove, instances_launch_row, instances_list,
    instances_rename,
    java_install_runtime, java_install_vendor, java_list_bundled_runtimes,
    java_list_vendors,
    java_list_system_installations, java_open_bundled_runtime_folder, java_remove_bundled_runtime, launcher_wipe_all, launcher_wipe_preview,
    launcher_installed_version_ids, launcher_log_info, launcher_log_path, launcher_log_ui, launcher_java_reset, launcher_memory_confirm, launcher_open_data_folder,
    launcher_open_log_folder, launcher_open_minecraft_game_folder, launcher_open_version_folder,
    launcher_version_installed, minecraft_apply_official_version_update,
    minecraft_decline_official_version_update, minecraft_fetch_versions, minecraft_install_vanilla,
    minecraft_launch_vanilla, system_gpus, system_memory,
    jobs_cancel, jobs_clear, jobs_list, jobs_pause, jobs_restore, jobs_resume, jobs_retry, launcher_leave, launcher_stay,
    accounts_list, accounts_login, accounts_login_cancel, accounts_remove, accounts_ely_login,
    content_install, gone_answer, content_enable_resource_pack, games_running_now, games_close_all, content_installed, content_installed_details, content_remove, content_search, content_target,
    modpack_install, modpack_install_file, modpack_versions, datapack_plan, datapack_install, content_categories,
    content_game_versions, content_project, content_project_versions, content_version_changelogs, content_download_file, open_link,
    instances_backfill_icons,
    content_freeze_set, content_update_changelog, content_update_requirement, content_updates_apply, content_version_list, content_version_switch, content_updates_check, instance_loader_upgrade, instance_loader_pin, loader_builds_list,
    whats_new_dismiss, whats_new_pending,
    java_updates_check_now,
    launcher_update_check, launcher_update_download, launcher_update_install, launcher_update_set_auto, launcher_update_set_watch, launcher_update_state, instance_recent_servers, controls_apply, controls_forget, controls_plan, controls_remember, controls_state,
    launch_tweaks_check, launch_tweaks_disable, launch_tweaks_get, launch_tweaks_set, launch_tweaks_skip_once,
    shader_help, doctor_checkup, doctor_history, doctor_take_step, doctor_troubles,
    cosmetics_first_version, cosmetics_loaders, cosmetics_save, cosmetics_state, pseudo_skin_clear, pseudo_skin_forget, pseudo_skin_greet, pseudo_skin_library, pseudo_skin_set, pseudo_skin_share, pseudo_skin_state, pseudo_skin_variant, costume_answer, kid_mod_installed,
    skins_add, skins_apply, skins_open_folder, skins_profile, skins_remove, skins_reset, skins_select_local, skins_state,
    skins_update, skins_ely, skins_face,
    tray_sync, instance_prefs_get, instance_prefs_set_discord, instance_prefs_set_update_channel, instances_duplicate, instance_lock_set, instance_prefs_set_overrides, instance_prefs_set_java,
    instance_icon_set, instance_pick_file, instances_track_set, instances_track_apply,
    instances_track_decline, instances_create_tracking,
    storage_info, storage_plan_move, storage_move, storage_move_cancel, storage_pick_folder,
    pack_export_cancel, pack_export_overview, pack_export_reveal, pack_export_run,
    game_log_clear, game_log_files, game_log_poll, game_log_read, launcher_log_read, log_upload,
    log_editor_choose, log_editor_open, log_editor_pick, log_editor_state,
    instance_backup_cancel, instance_backup_choose_dir, instance_backup_create, instance_backup_delete, instance_backup_dir, instance_backup_restore,
    instance_backup_reveal, instance_backups,
    import_cancel, import_offer, import_offer_dismiss, import_run, import_scan, import_scan_folder, transfer_cancel,
    transfer_prefs, transfer_preview, transfer_run, transfer_set_copy_controls, transfer_set_new_look,
    shortcut_create, shortcut_pick_folder, shortcut_take_launch, deep_link_take, proxy_test, user_agent_test, log_window_open, window_snap_layouts,
};

fn main() {
    launcher::remember_shortcut_launch();
    let mut context = tauri::generate_context!();
    launcher::set_window_icon(&mut context);
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .register_uri_scheme_protocol("blau-img", |_ctx, request| {
            match launcher::serve_instance_image(request.uri().path()) {
                Some((body, mime)) => tauri::http::Response::builder()
                    .header("Content-Type", mime)
                    .header("Cache-Control", "max-age=60")
                    .body(body)
                    .unwrap_or_default(),
                None => tauri::http::Response::builder().status(404).body(Vec::new()).unwrap_or_default(),
            }
        })
        .invoke_handler(tauri::generate_handler![
            discord_presence_sync,
            discord_presence_texts,
            accounts_msa_client_id,
            accounts_msa_client_id_set,
            curseforge_key_state,
            curseforge_key_set,
            home_load,
            home_save,
            streamer_mode_set,
            minecraft_apply_official_version_update,
            minecraft_decline_official_version_update,
            minecraft_fetch_versions,
            minecraft_install_vanilla,
            minecraft_launch_vanilla,
            jobs_cancel,
            jobs_clear,
            jobs_list,
            jobs_pause,
            jobs_restore,
            jobs_resume,
            jobs_retry,
            launcher_leave,
            launcher_stay,
            java_install_runtime,
            java_install_vendor,
            java_list_vendors,
            java_list_bundled_runtimes,
            java_list_system_installations,
            java_open_bundled_runtime_folder,
            java_remove_bundled_runtime,
            launcher_wipe_all,
            launcher_wipe_preview,
            launcher_open_data_folder,
            launcher_open_log_folder,
            launcher_log_path,
            launcher_log_ui,
            launcher_memory_confirm,
            launcher_log_info,
            launcher_open_minecraft_game_folder,
            launcher_open_version_folder,
            launcher_version_installed,
            launcher_installed_version_ids,
            instances_list,
            instances_category_create,
            instances_category_update,
            instances_category_icon_set,
            instances_category_delete,
            instances_category_add_row,
            instances_category_remove_row,
            instances_browse_list,
            instances_browse_reveal,
            instances_browse_upload,
            instances_browse_upload_abort,
            instances_browse_open,
            servers_search,
            servers_details,
            instance_screenshots,
            instance_screenshot_delete,
            instance_worlds,
            instance_world_copies,
            instance_world_restore,
            parent_gate_get,
            parent_gate_set,
            kid_reveal_if_idle,
            instance_mods,
            instance_pack_load,
            instance_mod_set_enabled,
            instance_mod_links,
            instance_mods_remove,
            instance_mod_duplicates,
            content_groups_load,
            content_groups_save,
            instance_mod_duplicate_remove,
            instance_pack_list,
            instance_pack_set_enabled,
            instance_pack_remove,
            instance_watch,
            instances_create_copy,
            instances_delete,
            instances_favorite_add,
            instances_favorite_remove,
            instances_rename,
            instances_launch_row,
            instance_recent_servers,
            controls_state,
            controls_remember,
            controls_forget,
            controls_plan,
            controls_apply,
            system_memory,
            system_gpus,
            accounts_list,
            accounts_login,
            accounts_login_cancel,
            accounts_remove,
            accounts_ely_login,
            content_search,
            content_install,
            gone_answer,
            content_enable_resource_pack,
            games_running_now,
            games_close_all,
            content_installed,
            content_installed_details,
            content_remove,
            content_target,
            modpack_install,
            modpack_install_file,
            modpack_versions,
            pack_export_overview,
            game_log_poll,
            game_log_clear,
            game_log_files,
            game_log_read,
            launcher_log_read,
            log_upload,
            log_editor_choose,
            log_editor_open,
            log_editor_pick,
            log_editor_state,
            pack_export_run,
            pack_export_cancel,
            pack_export_reveal,
            instance_backups,
            instance_backup_create,
            instance_backup_restore,
            instance_backup_cancel,
            instance_backup_delete,
            instance_backup_reveal,
            instance_backup_choose_dir,
            instance_backup_dir,
            datapack_plan,
            datapack_install,
            content_categories,
            content_game_versions,
            content_project,
            content_project_versions,
            content_version_changelogs,
            content_download_file,
            open_link,
            instances_backfill_icons,
            doctor_troubles,
            content_updates_check,
            content_update_changelog,
            content_update_requirement,
            content_updates_apply,
            content_version_list,
            content_version_switch,
            content_freeze_set,
            instance_loader_upgrade,
            instance_loader_pin,
            loader_builds_list,
            whats_new_pending,
            whats_new_dismiss,
            doctor_checkup,
            doctor_history,
            doctor_take_step,
            java_updates_check_now,
            launcher::pulse::pulse_enabled,
            launcher::pulse::pulse_set_enabled,
            launcher_update_check,
            launcher_update_download,
            launcher_update_install,
            launcher_update_set_auto,
            launcher_update_set_watch,
            launcher_update_state,
            launch_tweaks_check,
            launch_tweaks_disable,
            launch_tweaks_get,
            launch_tweaks_set,
            launch_tweaks_skip_once,
            launcher_java_reset,
            shader_help,
            cosmetics_state,
            cosmetics_save,
            cosmetics_first_version,
            cosmetics_loaders,
            pseudo_skin_greet,
            pseudo_skin_state,
            pseudo_skin_set,
            pseudo_skin_variant,
            pseudo_skin_share,
            pseudo_skin_clear,
            pseudo_skin_library,
            pseudo_skin_forget,
            kid_mod_installed,
            costume_answer,
            skins_state,
            skins_add,
            skins_update,
            skins_remove,
            skins_select_local,
            skins_profile,
            skins_apply,
            skins_reset,
            skins_open_folder,
            skins_ely,
            skins_face,
            tray_sync,
            instance_prefs_get,
            instance_prefs_set_discord,
            instance_prefs_set_update_channel,
            instances_duplicate,
            instance_lock_set,
            instance_prefs_set_overrides,
            instance_prefs_set_java,
            instance_icon_set,
            instance_pick_file,
            instances_track_set,
            instances_track_apply,
            instances_track_decline,
            instances_create_tracking,
            storage_info,
            storage_plan_move,
            storage_move,
            storage_move_cancel,
            storage_pick_folder,
            import_scan,
            import_scan_folder,
            import_run,
            import_cancel,
            import_offer,
            import_offer_dismiss,
            transfer_prefs,
            transfer_set_copy_controls,
            transfer_set_new_look,
            transfer_preview,
            transfer_run,
            transfer_cancel,
            shortcut_create,
            shortcut_pick_folder,
            shortcut_take_launch,
            proxy_test,
            user_agent_test,
            log_window_open,
            window_snap_layouts,
            deep_link_take,
            launcher::world_cloud::world_cloud_overview,
            launcher::world_cloud::world_cloud_rules_save,
            launcher::world_cloud::world_storage_save,
            launcher::world_cloud::world_storage_connect,
            launcher::world_cloud::world_storage_connect_code,
            launcher::world_cloud::world_storage_connect_cancel,
            launcher::world_cloud::world_storage_check,
            launcher::world_cloud::world_storage_update,
            launcher::world_cloud::world_storage_remove,
            launcher::world_cloud::world_cloud_pick_folder,
            launcher::world_cloud::world_cloud_row,
            launcher::world_cloud::world_cloud_row_save,
            launcher::world_cloud::world_cloud_run,
            launcher::world_cloud::world_cloud_cancel,
            launcher::world_cloud::world_cloud_copies,
            launcher::world_cloud::world_cloud_restore,
            launcher::world_cloud::world_cloud_copy_delete,
        ])
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                launcher::WindowKeeper::on_close_requested(window, api);
            }
        })
        .setup(|app| {
            launcher::pulse::start();
            launcher::sweep_stale_uploads();
            launcher::log_launcher_started(&app.package_info().version.to_string());
            launcher::ely::rename_old_helper();
            launcher::java_updates::start(app.handle().clone());
            launcher::self_update::start(app.handle().clone());
            launcher::world_cloud::start(app.handle().clone());
            launcher::appimage_desktop::integrate();
            launcher::start_discord_presence();
            launcher::start_instance_packs(app.handle().clone());
            launcher::start_shortcut_listener(app.handle().clone());
            if let Some(cfg) = app.config().app.windows.iter().find(|w| w.label == "main").cloned() {
                tauri::WebviewWindowBuilder::from_config(app.handle(), &cfg)?
                    .data_directory(launcher::webview_dir())
                    .build()?;
            }
            if let Err(e) = launcher::install_tray(app.handle()) {
                eprintln!("tray: {e}");
            }
            if let Some(w) = app.get_webview_window("main") {
                launcher::hide_browser_keys(&w);
                let _ = w.set_zoom(1.2);
                if let Ok(Some(monitor)) = w.current_monitor() {
                    let scale = monitor.scale_factor();
                    let area = monitor.work_area().size.to_logical::<f64>(scale);
                    let width = (area.width * 0.86).clamp(1000.0, 1720.0).min(area.width);
                    let height = (area.height * 0.88).clamp(640.0, 1080.0).min(area.height);
                    let _ = w.set_size(tauri::LogicalSize::new(width, height));
                    let _ = w.center();
                }
                if launcher::kid_cold_quiet() {
                    launcher::launcher_log_line("Детский ярлык: запускаю игру тихо, лаунчер не показываю");
                } else {
                    let _ = w.show();
                    let _ = w.set_focus();
                }
            }
            Ok(())
        })
        .run(context)
        .expect("error while running tauri application");
}
