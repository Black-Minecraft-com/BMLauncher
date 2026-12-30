use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::auto_memory;
use crate::launcher::console_bus::{self, ProgressVariant};
use crate::launcher::crash_doctor;
use crate::launcher::home::HomePersist;
use crate::launcher::install_control;
use crate::launcher::cosmetics::{self, Owner, Placed};
use crate::launcher::costume;
use crate::launcher::pseudo_skin;
use crate::launcher::instance_launch::{GameHooks, InstanceLaunch};
use crate::launcher::instance_media;
use crate::launcher::instance_prefs::JoinTarget;
use crate::launcher::java_cmd_builder;
use crate::launcher::java_resolve;
use crate::launcher::java_runtime;
use crate::launcher::launch_tweaks;
use crate::launcher::forge_client_jar;
use crate::launcher::forge_maven;
use crate::launcher::forge_meta;
use crate::launcher::forge_runtime_classpath;
use crate::launcher::forge_signals;
use crate::launcher::game_log;
use crate::launcher::gpu_preference::GpuPreference;
use crate::launcher::long_paths;
use crate::launcher::minecraft_log_hints;
use crate::launcher::offline_uuid;
use crate::launcher::old_assets;
use crate::launcher::paths;
use crate::launcher::vanilla_prepare;
use crate::launcher::version_merge;

fn classpath_sep() -> char {
    if cfg!(windows) {
        ';'
    } else {
        ':'
    }
}

fn join_classpath_entries(entries: &[std::path::PathBuf]) -> Result<String, String> {
    let sep = classpath_sep();
    let mut s = String::new();
    for (i, p) in entries.iter().enumerate() {
        if i > 0 {
            s.push(sep);
        }
        if p.to_str().is_none() {
            return Err("Путь не UTF-8".to_string());
        }
        s.push_str(&paths::path_for_display(p));
    }
    Ok(s)
}

fn spawn_java(
    app: &AppHandle,
    mut argv: Vec<String>,
    java: &Path,
    env: &[(String, String)],
    hooks: GameHooks,
    cwd: &Path,
    stat_key: &str,
    version_id: &str,
    java_source: java_resolve::JavaSource,
    tweaked: bool,
    player: &str,
) -> Result<u32, String> {
    if argv.is_empty() {
        return Err("Пустая команда Java".into());
    }
    console_bus::push(app, format!("Команда запуска Java: {}", crate::launcher::game_log::anonymize(&argv.join(" "))));
    if long_paths::fit(&mut argv, java, cwd)? {
        console_bus::push(app, "Команда слишком длинная для Windows — список библиотек передаю Java файлом");
    }
    let boxed = crate::launcher::sandbox::wanted(stat_key);
    let prog = argv[0].clone();
    let mut cmd = Command::new(&prog);
    for a in argv.iter().skip(1) {
        cmd.arg(a);
    }
    cmd.current_dir(cwd);
    cmd.envs(env.iter().cloned());
    cmd.stdin(Stdio::null());
    cmd.stdout(Stdio::piped());
    cmd.stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let started = if boxed {
        console_bus::push(app, "Песочница: игра видит только свою сборку и открытые ей папки");
        crate::launcher::sandbox::start_boxed(stat_key, argv, java, env, cwd)
    } else {
        crate::launcher::sandbox::start_plain(cmd).map_err(|e| {
            if e.raw_os_error() == Some(86) {
                "Эта Java собрана для Intel, а Rosetta 2 на Mac не установлен. Открой Терминал и выполни: softwareupdate --install-rosetta --agree-to-license".to_string()
            } else {
                format!("Не удалось запустить Java: {}", e)
            }
        })
    };
    let mut child = started?;
    let (stdout, stderr) = child.outputs();

    let pid = child.id();
    let hint_gen = minecraft_log_hints::hint_generation_snapshot();
    let output = crash_doctor::GameOutput::default();
    let mut readers = Vec::new();
    crash_doctor::clear_row(stat_key);

    let live = game_log::begin(stat_key, pid);
    let guard = crate::launcher::kid_guard::attach(stat_key, pid);
    if !guard.is_kid() && crate::launcher::home::load_home().map(|h| h.open_logs_on_launch).unwrap_or(false) {
        let _ = crate::launcher::log_window::open(app, stat_key);
    }
    if let Some(out) = stdout {
        let app_c = app.clone();
        let output_c = output.clone();
        let live_c = live.clone();
        let guard_c = guard.clone();
        let dir_c = cwd.to_path_buf();
        readers.push(thread::spawn(move || {
            game_log::read_lines(out, |line| {
                guard_c.on_line(line);
                crate::launcher::discord::on_line(pid, &dir_c, line);
                output_c.push(line);
                live_c.push(line, false);
                console_bus::push(&app_c, format!("[MC {} stdout] {}", pid, line));
                minecraft_log_hints::on_client_log_line(&app_c, line, hint_gen);
            });
        }));
    }
    if let Some(err) = stderr {
        let app_c = app.clone();
        let output_c = output.clone();
        readers.push(thread::spawn(move || {
            game_log::read_lines(err, |line| {
                guard.on_line(line);
                output_c.push(line);
                live.push(line, true);
                console_bus::push(&app_c, format!("[MC {} stderr] {}", pid, line));
                minecraft_log_hints::on_client_log_line(&app_c, line, hint_gen);
            });
        }));
    }

    install_control::spawn_game_wait_thread(
        app.clone(),
        child,
        crash_doctor::CrashWatch {
            row_id: stat_key.to_string(),
            game_dir: cwd.to_path_buf(),
            output,
            readers,
            started: std::time::SystemTime::now(),
            hint_generation: hint_gen,
            java_path: java.to_path_buf(),
            java_source,
            tweaked,
        },
        version_id,
        player,
        hooks,
    );

    Ok(pid)
}

pub struct LaunchAuth {
    pub name: String,
    pub uuid: Option<String>,
    pub token: String,
    pub agent: Option<String>,
    pub ely: bool,
    pub unplugged: bool,
}

fn server_address(raw: &str) -> Option<String> {
    let s = raw.trim();
    let ok = !s.is_empty()
        && s.len() <= 255
        && s.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_' | b':'));
    ok.then(|| s.to_string())
}

pub const RESERVED_NICKS: &[&str] = &["b0bob0", "bobobo", "b0b0b0"];

pub fn is_reserved_nick(nick: &str) -> bool {
    let n = nick.trim().to_ascii_lowercase();
    RESERVED_NICKS.contains(&n.as_str())
}

impl LaunchAuth {
    pub fn offline(nick: &str) -> Self {
        Self { name: nick.to_string(), uuid: None, token: "0".into(), agent: None, ely: false, unplugged: false }
    }
}

pub async fn run_vanilla_client(
    app: &AppHandle,
    version_id: &str,
    auth: &LaunchAuth,
    home: &HomePersist,
    game_dir_override: Option<PathBuf>,
    costume_over: bool,
    stat_key: &str,
    join: Option<&JoinTarget>,
) -> Result<(), String> {
    let _version = crate::launcher::jobs::hold(crate::launcher::jobs::version_key(version_id)).await?;
    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr("progress.init", serde_json::json!({})),
        ProgressVariant::Indeterminate,
    );
    let out = run_vanilla_client_inner(app, version_id, auth, home, game_dir_override, costume_over, stat_key, join).await;
    if out.is_err() {
        minecraft_log_hints::launch_pipeline_disable();
    }
    out
}

async fn run_vanilla_client_inner(
    app: &AppHandle,
    version_id: &str,
    auth: &LaunchAuth,
    home: &HomePersist,
    game_dir_override: Option<PathBuf>,
    costume_over: bool,
    stat_key: &str,
    join: Option<&JoinTarget>,
) -> Result<(), String> {
    minecraft_log_hints::launch_pipeline_begin();

    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr("progress.preparingMinecraft", serde_json::json!({ "version": version_id })),
        ProgressVariant::Indeterminate,
    );
    console_bus::push(app, format!("Запуск {}…", version_id));

    let mc = paths::MinecraftPaths::resolve(home.minecraft_directory.as_deref())?;
    let json_path = mc.version_json_path(version_id);
    let raw = tokio::fs::read_to_string(&json_path)
        .await
        .map_err(|e| format!("version.json: {}", e))?;
    let ver_raw: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let ver = version_merge::resolve_inheritance(&mc, &ver_raw)?;

    let profile_home = mc.version_home_path(version_id);
    let game_dir = game_dir_override.unwrap_or_else(|| profile_home.clone());
    crate::launcher::old_logs::sweep_before_launch(game_dir.clone());
    if forge_signals::is_forge_version_id(version_id) {
        forge_client_jar::try_delete_stale_forge_client_jars_before_launch(profile_home.as_path());
    }

    let libs_root = mc.libraries_dir(version_id);
    let natives_dir = mc.natives_dir(version_id);
    let assets_dir = mc.assets_root_dir();

    let client = crate::launcher::net::client_builder(crate::launcher::net::Service::Minecraft)?
        .timeout(std::time::Duration::from_secs(600))
        .build()
        .map_err(|e| e.to_string())?;

    let _ = &client;
    let (java_bin, req_java, java_source) =
        java_runtime::ensure_java_for_launch(app, home, version_id, &ver, stat_key).await?;

    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr(
            "progress.checkingJavaPath",
            serde_json::json!({
                "java": java_resolve::requirement_summary(&req_java),
                "path": paths::path_for_display(java_bin.as_path())
            }),
        ),
        ProgressVariant::Indeterminate,
    );
    console_bus::push(
        app,
        format!(
            "Java {} ({})",
            java_resolve::requirement_summary(&req_java),
            paths::path_for_display(java_bin.as_path())
        ),
    );

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr("progress.checkingFiles", serde_json::json!({})),
        ProgressVariant::Indeterminate,
    );

    let mut cp =
        vanilla_prepare::ensure_vanilla_assets_and_libs(app, &client, home, version_id, &ver)
            .await?;

    if install_control::cancel_requested() {
        return Err("Отменено".into());
    }

    console_bus::emit_progress_with_variant(
        app,
        "launch",
        0,
        1,
        console_bus::tr("progress.starting", serde_json::json!({})),
        ProgressVariant::Indeterminate,
    );

    let client_jar = mc.version_jar_path(version_id);
    cp.push(client_jar);

    let json_prism_wrapper =
        forge_signals::is_forge_version_id(version_id) && forge_signals::json_uses_forge_wrapper(&ver);
    let mut prism_for_cp = json_prism_wrapper;
    let mut main_class_override: Option<String> = None;
    if forge_signals::is_forge_version_id(version_id) {
        if prism_for_cp
            && forge_client_jar::patched_forge_client_ready_for_native_launch(profile_home.as_path())
            && forge_runtime_classpath::forge_bootstrap_artifacts_present(profile_home.as_path())
        {
            main_class_override = Some("net.minecraftforge.bootstrap.ForgeBootstrap".into());
            prism_for_cp = false;
            console_bus::push(
                app,
                "Forge: client.jar + bootstrap — ForgeBootstrap",
            );
        }
        let base_mc = version_id
            .strip_suffix("-forge")
            .expect("forge id must end with -forge");
        cp = forge_runtime_classpath::resolve_forge_runtime(
            app,
            &client,
            profile_home.as_path(),
            base_mc,
            cp,
            prism_for_cp,
        )
        .await?;
        if !prism_for_cp {
            forge_runtime_classpath::inject_forge_patched_client_if_absent(
                app,
                profile_home.as_path(),
                &ver,
                &mut cp,
            );
        }
    } else if version_id.ends_with("-fabric") || version_id.ends_with("-quilt") {
        cp = forge_runtime_classpath::dedup_fabric_quilt_classpath(cp);
    } else {
        cp = forge_runtime_classpath::dedup_asm_gson_classpath(cp);
    }

    let classpath = join_classpath_entries(&cp)?;

    let uuid_str = auth
        .uuid
        .clone()
        .unwrap_or_else(|| offline_uuid::offline_player_uuid(&auth.name));
    let user_type = if auth.ely {
        "mojang"
    } else if auth.uuid.is_some() {
        "msa"
    } else {
        "legacy"
    };
    let natives_abs = natives_dir
        .canonicalize()
        .unwrap_or_else(|_| natives_dir.clone());
    let libs_abs = libs_root
        .canonicalize()
        .unwrap_or_else(|_| libs_root.clone());
    let game_abs = game_dir.canonicalize().unwrap_or_else(|_| game_dir.clone());
    let assets_abs = assets_dir
        .canonicalize()
        .unwrap_or_else(|_| assets_dir.clone());

    let natives_s = paths::path_for_display(natives_abs.as_path());
    let libs_s = paths::path_for_display(libs_abs.as_path());
    let game_s = paths::path_for_display(game_abs.as_path());
    let assets_s = paths::path_for_display(assets_abs.as_path());
    let sep = classpath_sep();

    let forge_wrapper_jvm =
        if forge_signals::is_forge_version_id(version_id) && prism_for_cp {
            let base_mc = version_id
                .strip_suffix("-forge")
                .ok_or_else(|| "Внутренняя ошибка: версия -forge без суффикса".to_string())?;
            let full_forge = if let Some(f) = forge_maven::full_forge_id_from_version_json(&ver) {
                f
            } else {
                let promos = forge_meta::fetch_forge_promotions(&client)
                    .await
                    .map_err(|e| format!("Forge promotions (запуск): {}", e))?;
                forge_meta::resolve_full_forge_id(&promos, base_mc).ok_or_else(|| {
                    format!(
                        "Не удалось определить полный id Forge для {} (JSON и promotions)",
                        base_mc
                    )
                })?
            };
            forge_maven::ensure_installer_shim_under_libraries(
                app,
                &client,
                &mc,
                libs_root.as_path(),
                full_forge.as_str(),
            )
            .await?;
            let vanilla_jar = mc.version_jar_path(base_mc);
            let vanilla_jar = vanilla_jar.canonicalize().unwrap_or(vanilla_jar);
            let dest_installer = forge_maven::installer_jar_under_libraries_root(
                libs_root.as_path(),
                full_forge.as_str(),
            );
            let dest_installer = dest_installer.canonicalize().unwrap_or(dest_installer);
            Some(java_cmd_builder::ForgeWrapperJvm {
                vanilla_client_jar: paths::path_for_display(vanilla_jar.as_path()),
                libraries_dir: libs_s.clone(),
                installer_jar: paths::path_for_display(dest_installer.as_path()),
            })
        } else {
            None
        };

    let mut argv = java_cmd_builder::build_launch_argv(
        java_bin.as_path(),
        version_id,
        &ver,
        &classpath,
        sep,
        natives_s.as_str(),
        libs_s.as_str(),
        game_s.as_str(),
        assets_s.as_str(),
        &auth.name,
        &uuid_str,
        &auth.token,
        user_type,
        forge_wrapper_jvm,
        main_class_override.as_deref(),
    )?;

    if let Some(index_id) = ver.pointer("/assetIndex/id").and_then(Value::as_str) {
        let (assets, game, index_id) = (assets_abs.clone(), game_abs.clone(), index_id.to_string());
        let laid = tokio::task::spawn_blocking(move || old_assets::lay(&assets, &game, &index_id)).await.map_err(|e| e.to_string())?;
        match laid {
            Ok(Some((root, added))) => {
                console_bus::push(app, format!("Ресурсы старой версии: {} (новых файлов {added})", root.display()));
                if ver.to_string().contains("${game_assets}") {
                    old_assets::point_to(&mut argv, &paths::path_for_display(&root));
                }
            }
            Ok(None) => {}
            Err(e) => console_bus::push(app, format!("Ресурсы старой версии не разложились, звуков может не быть: {e}")),
        }
    }

    let memory_mb = super::commands::capped_memory(home.memory_mb);
    let heap_mb = match memory_mb.filter(|mb| *mb >= 512) {
        Some(mb) => Some(mb),
        None => {
            let (version, dir) = (version_id.to_string(), game_dir.clone());
            tokio::task::spawn_blocking(move || auto_memory::pick(&version, &dir)).await.map_err(|e| e.to_string())?
        }
    };
    if let Some(mb) = heap_mb {
        argv.insert(1, format!("-Xmx{}M", mb));
    }

    let inst = InstanceLaunch::load(stat_key);
    let skip_tweaks = launch_tweaks::take_skip_once();
    let tweaks = inst.tweaks(launch_tweaks::load());
    let java_major = java_resolve::probe_java_major(&java_bin);
    let applied = launch_tweaks::build(&tweaks, java_major, memory_mb, skip_tweaks);
    if !applied.jvm.is_empty() {
        let jb = java_bin.clone();
        let jv = applied.jvm.clone();
        let mem = heap_mb;
        let tested = tokio::task::spawn_blocking(move || launch_tweaks::test_jvm(&jb, &jv, mem))
            .await
            .map_err(|e| e.to_string())?;
        if let Err(line) = tested {
            return Err(format!("{}{}", launch_tweaks::BAD_ARGS_MARK, line));
        }
        argv.splice(1..1, applied.jvm.iter().cloned());
    }
    if let Some(slim) = launch_tweaks::slim_objects(java_major, skip_tweaks) {
        let (jb, args) = (java_bin.clone(), vec![slim.clone()]);
        let tested = tokio::task::spawn_blocking(move || launch_tweaks::test_jvm(&jb, &args, heap_mb)).await.map_err(|e| e.to_string())?;
        match tested {
            Ok(_) => argv.insert(1, slim),
            Err(line) => crate::launcher::launcher_log::append_line(&format!("Экономия памяти: эта Java не приняла {slim}, запускаю без неё ({line})")),
        }
    }

    let natives = inst.natives_jvm();
    if !natives.is_empty() {
        console_bus::push(app, format!("Свои библиотеки: {}", natives.join(" ")));
        argv.splice(1..1, natives);
    }

    if let Some(agent) = &auth.agent {
        argv.insert(1, agent.clone());
    }

    let cosmetics_mods = costume::mods_dir(&game_abs, costume_over);
    if costume_over {
        std::fs::create_dir_all(&cosmetics_mods).map_err(|e| e.to_string())?;
        argv.insert(1, format!("-Dfabric.modsFolder={}", paths::path_for_display(&cosmetics_mods)));
    }
    let wearer = Owner::of_auth(auth)?;
    match cosmetics::ensure_skin(&wearer) {
        Ok(true) => console_bus::push(app, "Скин: у ника не было скина, надет «Коготь»"),
        Ok(false) => {}
        Err(e) => console_bus::push(app, format!("Скин: «Коготь» не надет — {e}")),
    }
    if let Err(e) = cosmetics::bring(app, version_id, &cosmetics_mods, &wearer).await {
        console_bus::push(app, format!("Косметика: мод не скачался — {e}"));
    }
    match cosmetics::prepare(version_id, &cosmetics_mods, &ver, &wearer) {
        Ok((placed, argument)) => {
            match placed {
                Placed::LoaderTooOld(loader) => console_bus::push(app, format!("Косметика: загрузчик модов {loader} слишком старый, обнови загрузчик сборки")),
                Placed::Missing => console_bus::push(app, "Косметика: мода нет, запускаю без костюма"),
                Placed::Ready | Placed::Skipped => {}
            }
            if let Some(argument) = argument {
                console_bus::push(app, "Косметика: мод на месте");
                if let Err(e) = pseudo_skin::stock(&game_abs) {
                    console_bus::push(app, format!("Скин: запас скинов лаунчера не положен — {e}"));
                }
                argv.insert(1, argument);
                argv.splice(1..1, crate::launcher::kid_guard::mod_args(stat_key));
            }
        }
        Err(e) => console_bus::push(app, format!("Косметика: мод не поставился, запускаю без него: {e}")),
    }

    if cfg!(target_os = "macos") {
        let mut dock = vec!["-Xdock:name=Minecraft".to_string()];
        if java_major.is_some_and(|m| m >= 9) {
            dock.push("--add-exports=java.desktop/com.apple.eawt=ALL-UNNAMED".to_string());
        }
        let remote = mac_remote_dock_icon(stat_key).await;
        let icon = mac_dock_icon(stat_key, &assets_dir, &ver, remote.as_deref()).or_else(bundled_dock_icon);
        match icon {
            Some(icon) => dock.push(format!("-Xdock:icon={}", icon.display())),
            None => console_bus::push(app, "Иконка в Dock не найдена: нет ни иконки сборки, ни иконки Minecraft в ассетах"),
        }
        argv.splice(1..1, dock);
    }

    if cfg!(target_arch = "x86_64") {
        argv.splice(
            1..1,
            [
                "-XX:+IgnoreUnrecognizedVMOptions".to_string(),
                "-XX:-UseBASE64Intrinsics".to_string(),
            ],
        );
    }

    let (server, world) = match join {
        Some(JoinTarget::Server(s)) => (Some(s.as_str()), None),
        Some(JoinTarget::World(w)) => (None, Some(w.trim()).filter(|w| !w.is_empty())),
        None => (inst.join_server(None), inst.join_world(false)),
    };
    if let Some(addr) = server.and_then(server_address) {
        if ver.to_string().contains("quickPlayMultiplayer") {
            argv.push("--quickPlayMultiplayer".into());
            argv.push(addr);
        } else {
            let (host, port) = match addr.rsplit_once(':') {
                Some((h, p)) if p.parse::<u16>().is_ok() => (h.to_string(), p.to_string()),
                _ => (addr.clone(), "25565".to_string()),
            };
            argv.push("--server".into());
            argv.push(host);
            argv.push("--port".into());
            argv.push(port);
        }
    }

    if let Some(world) = world {
        if ver.to_string().contains("quickPlaySingleplayer") {
            console_bus::push(app, format!("Автоподключение: сразу в мир «{world}»"));
            argv.push("--quickPlaySingleplayer".into());
            argv.push(world.to_string());
        } else {
            console_bus::push(app, format!("Автоподключение: в мир «{world}» сразу зайти нельзя — эта версия Minecraft так не умеет"));
        }
    }

    let extra_game = launch_tweaks::drop_duplicate_game_args(&argv, applied.game.clone());
    argv.extend(extra_game);

    let java_args: Vec<String> = argv.iter().skip(1).cloned().collect();
    let mut env = inst.env();
    let vars = inst.inst_vars(&crate::launcher::instances::row_label(stat_key), game_abs.as_path(), game_abs.as_path(), java_bin.as_path(), &java_args);
    if let Some(pre) = inst.pre_launch(&vars, game_abs.as_path()) {
        let app_c = app.clone();
        tokio::task::spawn_blocking(move || pre.run(Some(&app_c)))
            .await
            .map_err(|e| e.to_string())??;
    }
    let wrapper = inst.wrapper(&vars);
    if !wrapper.is_empty() {
        console_bus::push(app, format!("Команда-обёртка: {}", wrapper.join(" ")));
        argv.splice(0..0, wrapper);
    }
    let hooks = inst.hooks(home, inst.post_exit(&vars, game_abs.as_path()));

    console_bus::push(app, format!("Старт процесса Java: {}", prog_display(&argv)));

    let cwd_pb = PathBuf::from(&game_s);
    {
        let prog = java_bin.display().to_string();
        let enabled = home.gpu_high_performance;
        let _ = tokio::task::spawn_blocking(move || GpuPreference::before_launch(&prog, enabled)).await;
        if enabled {
            let offload = tokio::task::spawn_blocking(crate::launcher::gpu_preference::launch_env).await.unwrap_or_default();
            for (key, value) in offload {
                if env.iter().any(|(k, _)| *k == key) || std::env::var_os(&key).is_some() {
                    continue;
                }
                console_bus::push(app, format!("Мощная видеокарта: {key}={value}"));
                env.push((key, value));
            }
        }
    }
    let pid = spawn_java(app, argv, java_bin.as_path(), &env, hooks, cwd_pb.as_path(), stat_key, version_id, java_source, applied.tweaked, &auth.name)?;


    minecraft_log_hints::launch_pipeline_detach();
    console_bus::push(
        app,
        format!(
            "Клиент Minecraft {version_id} («{stat_key}») запущен, PID {pid}, сейчас запущено игр: {}. Его строки в логе — с префиксом [MC {pid} …].",
            install_control::games_running()
        ),
    );
    Ok(())
}

async fn mac_remote_dock_icon(row_id: &str) -> Option<PathBuf> {
    let cache = instance_media::custom_icon_path(row_id).ok()?.with_extension("remote.png");
    if cache.is_file() {
        return Some(cache);
    }
    let url = crate::launcher::instances::library_snapshot()
        .ok()?
        .rows
        .into_iter()
        .find(|r| r.row_id == row_id)?
        .icon_url
        .filter(|u| u.starts_with("https://"))?;
    let client = crate::launcher::content::http().ok()?;
    let fetch = async {
        let resp = client.get(&url).send().await.ok()?.error_for_status().ok()?;
        resp.bytes().await.ok()
    };
    let bytes = tokio::time::timeout(std::time::Duration::from_secs(10), fetch).await.ok().flatten()?;
    if bytes.is_empty() || bytes.len() > 4 * 1024 * 1024 {
        return None;
    }
    std::fs::create_dir_all(cache.parent()?).ok()?;
    std::fs::write(&cache, &bytes).ok()?;
    Some(cache)
}

fn bundled_dock_icon() -> Option<PathBuf> {
    const ICNS: &[u8] = include_bytes!("../../icons/icon.icns");
    let path = paths::app_dir().ok()?.join("dock").join("launcher.icns");
    if std::fs::read(&path).map(|old| old != ICNS).unwrap_or(true) {
        std::fs::create_dir_all(path.parent()?).ok()?;
        std::fs::write(&path, ICNS).ok()?;
    }
    Some(path)
}

fn mac_dock_icon(row_id: &str, assets_dir: &Path, ver: &Value, remote: Option<&Path>) -> Option<PathBuf> {
    if let Ok(custom) = instance_media::custom_icon_path(row_id) {
        if custom.is_file() {
            return Some(custom);
        }
    }
    if let Some(remote) = remote {
        return Some(remote.to_path_buf());
    }
    let index_id = ver.get("assetIndex")?.get("id")?.as_str()?;
    let raw = std::fs::read_to_string(assets_dir.join("indexes").join(format!("{index_id}.json"))).ok()?;
    let index: Value = serde_json::from_str(&raw).ok()?;
    let hash = index.get("objects")?.get("icons/minecraft.icns")?.get("hash")?.as_str()?;
    if hash.len() < 3 || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let path = assets_dir.join("objects").join(&hash[..2]).join(hash);
    path.is_file().then_some(path)
}

fn prog_display(argv: &[String]) -> String {
    argv.first().cloned().unwrap_or_default()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn classpath_is_readable_by_old_java() {
        let jars = [std::path::PathBuf::from(r"\\?\C:\libs\a.jar"), std::path::PathBuf::from(r"C:\libs\b.jar")];
        assert_eq!(join_classpath_entries(&jars).unwrap(), r"C:\libs\a.jar;C:\libs\b.jar");
    }
}
