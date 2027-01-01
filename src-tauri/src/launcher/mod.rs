mod account_store;
pub mod appimage_desktop;
mod asset_install;
mod commands;
mod console_bus;
mod content;
mod curseforge;
mod boost;
mod content_deps;
mod content_scan;
mod content_updates;
mod cosmetics;
mod cosmetics_mod;
mod pseudo_skin;
mod snap_layouts;
mod old_assets;
mod costume;
mod wearer;
mod browse_upload;
mod loader_catalog;
mod loader_upgrade;
mod loader_version;
mod wipe;
mod updates_commands;
mod whats_new;
mod crash_doctor;
mod jar_meta;
mod mod_dupes;
mod mod_requires;
pub(crate) mod discord;
mod fabric_meta;
mod file_copy;
pub mod farewell;
mod folder_pick;
mod game_langs;
mod game_options;
mod resource_load;
mod import_commands;
mod instance_backup;
mod instance_transfer;
mod launcher_import;
mod transfer_prefs;
mod quilt_meta;
mod forge_bm_catalog;
mod forge_client_jar;
mod forge_maven;
mod forge_meta;
mod forge_prism;
mod forge_signals;
mod gpu_preference;
mod game_log;
mod log_editor;
mod log_mask;
mod forge_runtime_classpath;
pub mod hidden_accounts;
mod home;
mod net;
mod backdrop;
mod songs;
mod system_language;
mod shortcuts;
mod deep_link;
pub(crate) mod friends;
mod instance_lock;
mod instance_prefs;
mod instance_launch;
mod instances;
mod auto_memory;
mod install_control;
mod java_cmd_builder;
mod jobs;
mod haul;
mod pack_stage;
mod java_locator;
mod java_resolve;
mod java_runtime;
mod launcher_log;
pub mod log_window;
pub mod launch_tweaks;
pub mod java_updates;
pub mod self_update;
pub mod solo;
pub use self_update::{launcher_update_check, launcher_update_download, launcher_update_install, launcher_update_set_auto, launcher_update_set_watch, launcher_update_state};
pub use java_updates::java_updates_check_now;
pub use jobs::{jobs_cancel, jobs_clear, jobs_list, jobs_pause, jobs_restore, jobs_resume, jobs_retry, launcher_close_as, launcher_leave, launcher_stay};
pub use recent_joins::instance_recent_servers;
pub fn sweep_stale_uploads() {
    std::thread::spawn(browse_upload::sweep_all);
}

pub use controls_profile::{controls_apply, controls_forget, controls_plan, controls_remember, controls_state};
mod library_install;
mod long_paths;
mod mac_arm_lwjgl;
mod mc_rules;
mod minecraft_log_hints;
mod modpack;
mod neoforge_maven;
mod neoforge_meta;
mod msa;
mod nick_gen;
mod offline_uuid;
mod old_logs;
mod official_vanilla;
mod pack_export;
mod packs;
mod paths;
mod pictures;
mod server_list;
pub mod recent_joins;
mod bosses;
mod note_blocks;
mod datapack;
mod recipes;
pub mod controls_profile;
mod shader_help;
pub mod ely;
mod server_catalog;
mod content_freeze;
mod content_groups;
mod instance_media;
mod instance_packs;
mod kid_guard;
mod project_page;
mod play_stats;
pub mod pulse;
mod shell_open;
mod skins;
mod banners;
mod capes;
mod fireworks;
mod decor;
mod gear;
mod inked;
pub mod startup;
pub mod tray;
mod claws;
mod sandbox;
mod space;
mod storage;
mod sync;
mod vanilla_install;
mod vanilla_launch;
mod vanilla_prepare;
mod version_merge;
mod version_track;
mod versions_manifest;
mod game_focus;
mod left_games;
mod retreat;
mod whole_file;
mod window_front;
mod window_keeper;
mod window_rest;
mod window_seat;
mod world_backup;
mod world_call;
mod world_twin;
pub mod world_cloud;

#[cfg(all(windows, not(debug_assertions)))]
pub fn hide_browser_keys(w: &tauri::WebviewWindow) {
    let _ = w.with_webview(|wv| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Settings3;
        use windows_core::Interface;
        let Ok(core) = wv.controller().CoreWebView2() else { return };
        let Ok(settings) = core.Settings() else { return };
        if let Ok(s) = settings.cast::<ICoreWebView2Settings3>() {
            let _ = s.SetAreBrowserAcceleratorKeysEnabled(false);
        }
    });
}

#[cfg(not(all(windows, not(debug_assertions))))]
pub fn hide_browser_keys(_w: &tauri::WebviewWindow) {}

pub fn webview_dir() -> std::path::PathBuf {
    paths::DataLayout::current().webview_data_dir()
}

pub fn log_launcher_started(app_version: &str) {
    launcher_log::append_line(&format!("Старт лаунчера {app_version}"));
    launcher_log::catch_panics();
}

pub use cosmetics_mod::stock_installed as stock_cosmetics_mod;
pub use cosmetics::{cosmetics_first_version, cosmetics_loaders, cosmetics_save, cosmetics_state, kid_mod_installed};
pub use pseudo_skin::{pseudo_skin_clear, pseudo_skin_forget, pseudo_skin_library, pseudo_skin_set, pseudo_skin_share, pseudo_skin_state, pseudo_skin_variant};
pub use snap_layouts::window_snap_layouts;
pub use costume::costume_answer;
pub use bosses::{bosses_file, bosses_kit, bosses_shelf, bosses_shelf_save, bosses_versions, bosses_world, bosses_world_put};
pub use recipes::{recipes_file, recipes_kit, recipes_shelf, recipes_shelf_save, recipes_versions, recipes_world, recipes_world_put};
pub use decor::{decor_file, decor_inside, decor_kit, decor_put, decor_shelf, decor_shelf_save, decor_versions};
pub use capes::{capes_optifine, capes_shelf, capes_shelf_save};
pub use fireworks::{fireworks_kit, fireworks_shelf, fireworks_shelf_save};
pub use gear::{gear_kit, gear_shelf, gear_shelf_save};
pub use inked::{inked_kit, inked_rare, inked_shelf, inked_shelf_save};
pub use banners::{banners_kit, banners_picture, banners_shelf, banners_shelf_save, banners_versions};
pub use skins::{
    skins_add, skins_apply, skins_open_folder, skins_profile, skins_remove, skins_reset, skins_select_local, skins_state,
    skins_to_file, skins_update, skins_ely, skins_face,
};

pub use updates_commands::{
    content_freeze_set, content_update_changelog, content_update_requirement, content_updates_apply, content_version_list, content_version_switch, content_updates_check, instance_loader_upgrade, instance_loader_pin, loader_builds_list,
    whats_new_dismiss, whats_new_pending,
};

pub use import_commands::{
    import_cancel, import_offer, import_offer_dismiss, import_run, import_scan, import_scan_folder, transfer_cancel,
    transfer_prefs, transfer_preview, transfer_run, transfer_set_copy_controls, transfer_set_launcher_lang, transfer_set_new_look,
};

pub use launch_tweaks::{launch_tweaks_check, launch_tweaks_disable, launch_tweaks_get, launch_tweaks_set, launch_tweaks_skip_once};
pub use crash_doctor::{doctor_checkup, doctor_history, doctor_take_step, doctor_troubles};

pub use game_log::{game_log_clear, game_log_files, game_log_poll, game_log_read, launcher_log_read, log_upload};
pub use log_editor::{log_editor_choose, log_editor_open, log_editor_pick, log_editor_state};
pub use pack_export::{pack_export_cancel, pack_export_overview, pack_export_reveal, pack_export_run};
pub use instance_backup::{
    instance_backup_cancel, instance_backup_choose_dir, instance_backup_create, instance_backup_delete, instance_backup_dir, instance_backup_restore,
    instance_backup_reveal, instance_backups,
};

pub use instance_media::serve_image as serve_instance_image;
pub use instance_packs::start as start_instance_packs;
pub use shader_help::shader_help;
pub use shortcuts::{shortcut_create, shortcut_pick_folder, shortcut_take_launch};
pub use deep_link::deep_link_take;
pub use world_call::{
    world_call_answer, world_call_befriend, world_call_auto, world_call_enter, world_call_invite, world_call_knock, world_call_leave, world_call_remove, world_call_start, world_call_running,
    world_call_state, world_call_stop, world_call_way,
};
pub use net::{proxy_state, watch_proxy, proxy_test, user_agent_test};
pub use log_window::log_window_open;
pub use home::apply_limits;
pub use sandbox::{sandbox_change, sandbox_folder_add, sandbox_state};
pub use space::{space_clean, space_report};
pub use sync::{sync_apart, sync_prefs, sync_set};
pub use solo::{solo_links_set, solo_portable_set, solo_state};

pub fn remember_shortcut_launch() {
    shortcuts::remember_from_process_args();
}

pub fn kid_cold_quiet() -> bool {
    kid_guard::cold_quiet()
}

pub fn launcher_log_line(line: &str) {
    launcher_log::append_line(line);
}

pub fn start_shortcut_listener(app: tauri::AppHandle) {
    shortcuts::start_listener(app);
}

pub fn renew_shortcut_icons() {
    std::thread::spawn(shortcuts::renew_icons);
}

pub use backdrop::{backdrop_add, backdrop_list, backdrop_remove};
pub use note_blocks::{songs_file, songs_kit, songs_sounds, songs_world, songs_world_put};
pub use songs::{songs_add, songs_list, songs_read, songs_remove};
pub use claws::{app_icon_choose, app_icon_state, set_default as set_window_icon};
pub use window_keeper::WindowKeeper;
pub use window_rest::look as window_look;
pub use window_front::{bring as bring_window, place as place_window, round_corners};
pub use window_seat::note as note_window;

pub fn meet_left_games(app: &tauri::AppHandle) {
    left_games::meet_again(app);
}

pub fn start_discord_presence() {
    discord::start();
}

pub fn install_tray(app: &tauri::AppHandle) -> tauri::Result<()> {
    tray::install(app)
}

pub use commands::{
    accounts_msa_client_id, accounts_msa_client_id_set, curseforge_key_state, curseforge_key_set, discord_presence_sync, discord_presence_texts, home_load, home_save, streamer_mode_set, instances_category_add_row, instances_category_create, instances_category_update, instances_category_icon_set,
    instances_category_delete, instances_category_remove_row, instances_browse_list,
    instances_browse_reveal, instances_browse_upload, instances_browse_upload_abort, instances_browse_open,
    servers_search, servers_details,
    instance_screenshots, instance_screenshot_delete, instance_worlds, instance_world_copies, instance_world_restore, parent_gate_get, parent_gate_set, kid_reveal_if_idle, instance_mods, content_groups_load, content_groups_save, instance_pack_load, instance_mod_set_enabled, instance_mod_links, instance_mods_remove, instance_mod_duplicates, instance_mod_duplicate_remove, instance_pack_list, instance_pack_set_enabled, instance_pack_remove, instance_watch, instances_create_copy, instances_delete, instances_delete_many, instances_world_counts,
    instances_favorite_add, instances_favorite_remove, instances_launch_row, instances_list,
    instances_rename,
    java_check_default, java_install_runtime, java_install_vendor, java_list_bundled_runtimes,
    java_list_vendors,
    java_list_system_installations, java_open_bundled_runtime_folder, java_remove_bundled_runtime, launcher_wipe_all, launcher_wipe_preview,
    launcher_installed_version_ids, launcher_log_info, launcher_log_path, launcher_log_ui, launcher_java_reset, launcher_memory_confirm, launcher_open_data_folder,
    launcher_open_log_folder, launcher_open_minecraft_game_folder, launcher_open_version_folder,
    launcher_version_installed, minecraft_apply_official_version_update,
    minecraft_decline_official_version_update, minecraft_fetch_versions, minecraft_install_vanilla,
    minecraft_launch_vanilla, system_gpus, system_languages, system_memory,
    accounts_list, accounts_login, accounts_login_cancel, accounts_login_code, accounts_remove, accounts_ely_login,
    boost_install, boost_plan, boost_remove, content_install, gone_answer, content_enable_resource_pack, games_running_now, games_close_all, content_installed, content_installed_details, content_remove, content_search, content_target,
    modpack_install, modpack_install_file, modpack_versions, datapack_plan, datapack_install, content_categories,
    content_game_versions, content_project, content_project_versions, content_version_changelogs, content_download_file, open_link,
    instances_backfill_icons,
    tray_sync, instance_prefs_get, instance_prefs_set_discord, instance_prefs_set_update_channel, instances_duplicate, instance_lock_set, instance_prefs_set_overrides, instance_prefs_set_java,
    instance_icon_set, instance_pick_file, instances_track_set, instances_track_apply,
    instances_track_decline, instances_create_tracking,
    storage_info, storage_plan_move, storage_move, storage_move_cancel, storage_pick_folder,
};
