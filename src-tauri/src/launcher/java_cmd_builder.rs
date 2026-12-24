use std::path::Path;

use serde_json::Value;

const LAUNCHER_NAME: &str = "BMLauncher";
const LAUNCHER_VERSION_PROP: &str = "1";

pub fn bm_os_rule_name() -> &'static str {
    if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "osx"
    } else {
        "linux"
    }
}

#[derive(Clone, Copy, Default)]
struct LaunchFeatureCtx {
    is_demo_user: bool,
    has_custom_resolution: bool,
    has_quick_plays_support: bool,
    is_quick_play_singleplayer: bool,
    is_quick_play_multiplayer: bool,
    is_quick_play_realms: bool,
}

fn launch_feature_value(ctx: &LaunchFeatureCtx, key: &str) -> bool {
    match key {
        "is_demo_user" => ctx.is_demo_user,
        "has_custom_resolution" => ctx.has_custom_resolution,
        "has_quick_plays_support" => ctx.has_quick_plays_support,
        "is_quick_play_singleplayer" => ctx.is_quick_play_singleplayer,
        "is_quick_play_multiplayer" => ctx.is_quick_play_multiplayer,
        "is_quick_play_realms" => ctx.is_quick_play_realms,
        _ => false,
    }
}

fn bm_host_arch_matches(rule_arch: &str) -> bool {
    let host = if cfg!(target_arch = "x86") {
        "x86"
    } else if cfg!(target_arch = "x86_64") {
        "x86_64"
    } else if cfg!(target_arch = "aarch64") {
        "arm64"
    } else {
        ""
    };
    !host.is_empty() && host == rule_arch
}

fn argument_rule_applies(rule_obj: &serde_json::Map<String, Value>, os_rule: &str, ctx: &LaunchFeatureCtx) -> bool {
    let mut applies = true;
    if let Some(os) = rule_obj.get("os").and_then(|o| o.as_object()) {
        if let Some(name) = os.get("name").and_then(|n| n.as_str()) {
            if name != os_rule {
                applies = false;
            }
        }
        if applies {
            if let Some(arch) = os.get("arch").and_then(|a| a.as_str()) {
                if !bm_host_arch_matches(arch) {
                    applies = false;
                }
            }
        }
    }
    if applies {
        if let Some(fmap) = rule_obj.get("features").and_then(|f| f.as_object()) {
            if !fmap.is_empty()
                && !fmap.iter().all(|(k, v)| {
                    let required = v.as_bool().unwrap_or(false);
                    launch_feature_value(ctx, k) == required
                })
            {
                applies = false;
            }
        }
    }
    applies
}

fn bm_argument_rules_allow(
    rules: Option<&Vec<Value>>,
    os_rule: &str,
    features: &LaunchFeatureCtx,
) -> bool {
    let rules = match rules {
        Some(r) if !r.is_empty() => r,
        _ => return true,
    };
    let mut any_applies = false;
    let mut allow = true;
    for r in rules {
        let obj = match r.as_object() {
            Some(o) => o,
            None => continue,
        };
        let action = match obj.get("action").and_then(|a| a.as_str()) {
            Some(a) => a,
            None => continue,
        };
        if !argument_rule_applies(obj, os_rule, features) {
            continue;
        }
        any_applies = true;
        allow = action == "allow";
    }
    any_applies && allow
}

fn list_contains_arg(cmd: &[String], flag: &str) -> bool {
    cmd.iter().any(|s| s == flag)
}

fn add_one_jvm(
    cmd: &mut Vec<String>,
    s: &str,
    natives: &str,
    lib_dir: &str,
    version_id: &str,
    classpath_sep: char,
) {
    if s.trim().is_empty() {
        return;
    }
    if s.contains("${classpath}") {
        return;
    }
    let t = s.trim();
    if t == "-cp" || t == "-classpath" {
        return;
    }
    let mut out = s.replace("${natives_directory}", natives);
    out = out.replace("${library_directory}", lib_dir);
    out = out.replace("${version_name}", version_id);
    out = out.replace("${launcher_name}", LAUNCHER_NAME);
    out = out.replace("${launcher_version}", LAUNCHER_VERSION_PROP);
    out = out.replace("${classpath_separator}", &classpath_sep.to_string());
    let out = out.trim();
    if out.is_empty() {
        return;
    }
    if out.starts_with("-Djava.library.path=") {
        return;
    }
    cmd.push(out.to_string());
}

fn append_jvm_template(
    cmd: &mut Vec<String>,
    arr: &[Value],
    natives: &str,
    lib_dir: &str,
    version_id: &str,
    classpath_sep: char,
    features: &LaunchFeatureCtx,
) {
    let os_rule = bm_os_rule_name();
    for el in arr {
        if let Some(s) = el.as_str() {
            add_one_jvm(cmd, s, natives, lib_dir, version_id, classpath_sep);
            continue;
        }
        let obj = match el.as_object() {
            Some(o) => o,
            None => continue,
        };
        if let Some(rules) = obj.get("rules").and_then(|r| r.as_array()) {
            if !bm_argument_rules_allow(Some(rules), os_rule, features) {
                continue;
            }
        }
        let val = match obj.get("value") {
            Some(v) => v,
            None => continue,
        };
        if let Some(s) = val.as_str() {
            add_one_jvm(cmd, s, natives, lib_dir, version_id, classpath_sep);
        } else if let Some(inner) = val.as_array() {
            for e in inner {
                if let Some(s) = e.as_str() {
                    add_one_jvm(cmd, s, natives, lib_dir, version_id, classpath_sep);
                }
            }
        }
    }
}

fn subst_game_bm(
    s: &str,
    nick: &str,
    uuid: &str,
    token: &str,
    game_dir: &str,
    assets_dir: &str,
    version_id: &str,
    user_type: &str,
    version_type: &str,
    asset_index: &str,
    classpath_sep: char,
) -> String {
    s.replace("${auth_player_name}", nick)
        .replace("${auth_uuid}", uuid)
        .replace("${auth_access_token}", token)
        .replace("${auth_session}", token)
        .replace("${version_name}", version_id)
        .replace("${game_directory}", game_dir)
        .replace("${assets_root}", assets_dir)
        .replace("${game_assets}", assets_dir)
        .replace("${assets_index_name}", asset_index)
        .replace("${user_properties}", "{}")
        .replace("${user_type}", user_type)
        .replace("${version_type}", version_type)
        .replace("${classpath_separator}", &classpath_sep.to_string())
}

fn append_game_template_with_ver(
    cmd: &mut Vec<String>,
    ver: &Value,
    arr: &[Value],
    nick: &str,
    uuid: &str,
    token: &str,
    game_dir: &str,
    assets_dir: &str,
    version_id: &str,
    user_type: &str,
    version_type: &str,
    classpath_sep: char,
    features: &LaunchFeatureCtx,
) {
    let os_rule = bm_os_rule_name();
    let asset_index_tile = ver
        .get("assetIndex")
        .and_then(|a| a.as_object())
        .and_then(|o| o.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or(version_id);
    for el in arr {
        if let Some(s) = el.as_str() {
            cmd.push(subst_game_bm(
                s,
                nick,
                uuid,
                token,
                game_dir,
                assets_dir,
                version_id,
                user_type,
                version_type,
                asset_index_tile,
                classpath_sep,
            ));
            continue;
        }
        let obj = match el.as_object() {
            Some(o) => o,
            None => continue,
        };
        if let Some(rules) = obj.get("rules").and_then(|r| r.as_array()) {
            if !bm_argument_rules_allow(Some(rules), os_rule, features) {
                continue;
            }
        }
        let val = match obj.get("value") {
            Some(v) => v,
            None => continue,
        };
        if let Some(s) = val.as_str() {
            cmd.push(subst_game_bm(
                s,
                nick,
                uuid,
                token,
                game_dir,
                assets_dir,
                version_id,
                user_type,
                version_type,
                asset_index_tile,
                classpath_sep,
            ));
        } else if let Some(inner) = val.as_array() {
            for e in inner {
                if let Some(s) = e.as_str() {
                    cmd.push(subst_game_bm(
                        s,
                        nick,
                        uuid,
                        token,
                        game_dir,
                        assets_dir,
                        version_id,
                        user_type,
                        version_type,
                        asset_index_tile,
                        classpath_sep,
                    ));
                }
            }
        }
    }
}

fn shell_words_split(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quote: Option<char> = None;
    for ch in s.chars() {
        match quote {
            Some(q) => {
                if ch == q {
                    quote = None;
                } else {
                    cur.push(ch);
                }
            }
            None => {
                if ch == '"' || ch == '\'' {
                    quote = Some(ch);
                } else if ch.is_whitespace() {
                    if !cur.is_empty() {
                        out.push(cur.clone());
                        cur.clear();
                    }
                } else {
                    cur.push(ch);
                }
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn base_version_after_loader_strip(version_id: &str) -> String {
    let mut s = version_id.to_string();
    for _ in 0..16 {
        let t = s
            .replace("-fabric", "")
            .replace("-neoforge", "")
            .replace("-forge", "")
            .replace("-quilt", "");
        if t == s {
            return t;
        }
        s = t;
    }
    s
}

#[derive(Clone, Debug)]
pub struct ForgeWrapperJvm {
    pub vanilla_client_jar: String,
    pub libraries_dir: String,
    pub installer_jar: String,
}

fn apply_116_network_fix(argv: &mut Vec<String>, version_id: &str) {
    let base = base_version_after_loader_strip(version_id);
    if base == "1.16.4" || base == "1.16.5" {
        argv.push("-Dminecraft.api.env=custom".into());
        argv.push("-Dminecraft.api.auth.host=https://invalid.invalid".into());
        argv.push("-Dminecraft.api.account.host=https://invalid.invalid".into());
        argv.push("-Dminecraft.api.session.host=https://invalid.invalid".into());
        argv.push("-Dminecraft.api.services.host=https://invalid.invalid".into());
    }
}

pub fn resolve_main_class(ver: &Value) -> String {
    ver.get("mainClass")
        .and_then(|m| m.as_str())
        .unwrap_or("net.minecraft.client.main.Main")
        .to_string()
}

fn asset_index_fallback(ver: &Value, version_id: &str) -> String {
    ver.get("assetIndex")
        .and_then(|a| a.as_object())
        .and_then(|o| o.get("id"))
        .and_then(|x| x.as_str())
        .unwrap_or(version_id)
        .to_string()
}

pub fn build_launch_argv(
    java_bin: &Path,
    version_id: &str,
    ver: &Value,
    classpath_joined: &str,
    classpath_sep: char,
    natives_abs: &str,
    libs_abs: &str,
    game_dir_abs: &str,
    assets_dir_abs: &str,
    nick: &str,
    uuid_hyphens: &str,
    access_token: &str,
    user_type: &str,
    forge_wrapper: Option<ForgeWrapperJvm>,
    main_class_override: Option<&str>,
) -> Result<Vec<String>, String> {
    let main_class = main_class_override
        .map(|s| s.to_string())
        .unwrap_or_else(|| resolve_main_class(ver));

    let features = LaunchFeatureCtx::default();

    let mut argv: Vec<String> = Vec::new();
    argv.push(
        java_bin
            .to_str()
            .ok_or_else(|| "Java: путь не UTF-8".to_string())?
            .to_string(),
    );

    if crate::launcher::forge_signals::is_forge_version_id(version_id) && main_class == "net.minecraft.launchwrapper.Launch" {
        argv.push("-Dfml.ignoreInvalidMinecraftCertificates=true".into());
    }

    if let Some(jvm) = ver
        .get("arguments")
        .and_then(|a| a.get("jvm"))
        .and_then(|j| j.as_array())
    {
        append_jvm_template(
            &mut argv,
            jvm,
            natives_abs,
            libs_abs,
            version_id,
            classpath_sep,
            &features,
        );
    }

    if let Some(fw) = &forge_wrapper {
        argv.push(format!(
            "-Dforgewrapper.minecraft={}",
            fw.vanilla_client_jar
        ));
        argv.push(format!(
            "-Dforgewrapper.librariesDir={}",
            fw.libraries_dir
        ));
        argv.push(format!(
            "-Dforgewrapper.installer={}",
            fw.installer_jar
        ));
    }

    if user_type == "legacy" {
        apply_116_network_fix(&mut argv, version_id);
    }

    if ver.pointer("/assetIndex/id").and_then(Value::as_str) == Some("pre-1.6") {
        argv.push("-Djava.util.Arrays.useLegacyMergeSort=true".into());
    }
    argv.push(format!("-Djava.library.path={}", natives_abs));

    argv.push("-cp".into());
    argv.push(classpath_joined.to_string());
    argv.push(main_class);

    let version_type = ver
        .get("type")
        .and_then(|t| t.as_str())
        .unwrap_or("release");

    if let Some(game) = ver
        .get("arguments")
        .and_then(|a| a.get("game"))
        .and_then(|g| g.as_array())
    {
        append_game_template_with_ver(
            &mut argv,
            ver,
            game,
            nick,
            uuid_hyphens,
            access_token,
            game_dir_abs,
            assets_dir_abs,
            version_id,
            user_type,
            version_type,
            classpath_sep,
            &features,
        );
    } else if let Some(legacy) = ver.get("minecraftArguments").and_then(|x| x.as_str()) {
        let ai = asset_index_fallback(ver, version_id);
        argv.extend(shell_words_split(legacy).iter().map(|word| {
            subst_game_bm(
                word,
                nick,
                uuid_hyphens,
                access_token,
                game_dir_abs,
                assets_dir_abs,
                version_id,
                user_type,
                version_type,
                &ai,
                classpath_sep,
            )
        }));
    } else {
        argv.push("--username".into());
        argv.push(nick.to_string());
        argv.push("--uuid".into());
        argv.push(uuid_hyphens.to_string());
        argv.push("--accessToken".into());
        argv.push(access_token.to_string());
        argv.push("--version".into());
        argv.push(version_id.to_string());
        argv.push("--gameDir".into());
        argv.push(game_dir_abs.to_string());
        argv.push("--assetsDir".into());
        argv.push(assets_dir_abs.to_string());
        argv.push("--userType".into());
        argv.push(user_type.to_string());
        argv.push("--userProperties".into());
        argv.push("{}".into());
    }

    let idx = asset_index_fallback(ver, version_id);
    if !list_contains_arg(&argv, "--assetIndex") {
        argv.push("--assetIndex".into());
        argv.push(idx);
    }

    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn launch(game_dir: &str) -> Vec<String> {
        let ver = json!({
            "type": "old_alpha",
            "mainClass": "net.minecraft.launchwrapper.Launch",
            "minecraftArguments": "${auth_player_name} ${auth_session} --gameDir ${game_directory} --assetsDir ${game_assets} --tweakClass net.minecraft.launchwrapper.AlphaVanillaTweaker",
            "assetIndex": { "id": "pre-1.6" },
        });
        build_launch_argv(Path::new("java"), "a1.0.4", &ver, "client.jar", ';', "natives", "libs", game_dir, "assets", "Steve", "uuid", "token", "legacy", None, None).unwrap()
    }

    #[test]
    fn alpha_starts_through_launchwrapper() {
        let argv = launch("C:/game");
        let main = argv.iter().position(|arg| arg == "net.minecraft.launchwrapper.Launch").unwrap();
        assert_eq!(argv[main + 1..main + 3], ["Steve", "token"]);
        assert!(argv[..main].contains(&"-Djava.util.Arrays.useLegacyMergeSort=true".to_string()));
        assert!(argv.contains(&"net.minecraft.launchwrapper.AlphaVanillaTweaker".to_string()));
    }

    #[test]
    fn spaces_in_the_game_folder_survive() {
        let argv = launch("C:/Users/Иван Петров/O'Neil/game");
        let at = argv.iter().position(|arg| arg == "--gameDir").unwrap();
        assert_eq!(argv[at + 1], "C:/Users/Иван Петров/O'Neil/game");
        assert_eq!(argv[at + 2], "--assetsDir");
    }
}
