use serde_json::{json, Map, Value};

use crate::launcher::version_merge;

pub fn prism_requires_minecraft(prism: &Value, base_id: &str) -> bool {
    let Some(req) = prism.get("requires").and_then(|r| r.as_array()) else {
        return false;
    };
    for e in req {
        let Some(o) = e.as_object() else {
            continue;
        };
        if o.get("uid").and_then(|u| u.as_str()) == Some("net.minecraft") {
            return o.get("equals").and_then(|x| x.as_str()) == Some(base_id);
        }
    }
    false
}

fn snapshot_arguments_baseline(merged_vanilla: &Value) -> Value {
    if let Some(Value::Object(a)) = merged_vanilla.get("arguments") {
        Value::Object(a.clone())
    } else {
        json!({ "jvm": [] })
    }
}

fn tokenize_minecraft_arguments(trimmed: &str) -> Value {
    let mut arr = Vec::new();
    for token in trimmed.split_whitespace() {
        if !token.is_empty() {
            arr.push(Value::String(token.to_string()));
        }
    }
    Value::Array(arr)
}

fn extract_legacy_vanilla_game_tokens(merged: &Value) -> Option<Value> {
    if let Some(s) = merged.get("minecraftArguments").and_then(|x| x.as_str()) {
        return Some(tokenize_minecraft_arguments(s.trim()));
    }
    if let Some(Value::Object(a)) = merged.get("arguments") {
        if let Some(Value::Array(arr)) = a.get("game") {
            return Some(Value::Array(arr.clone()));
        }
    }
    None
}

fn compose_game_arguments(merged_out: &Value, prism_patch: &Value) -> Result<Value, String> {
    if let Some(s) = prism_patch
        .get("minecraftArguments")
        .and_then(|x| x.as_str())
    {
        return Ok(tokenize_minecraft_arguments(s.trim()));
    }
    if let Some(Value::Object(p_args)) = prism_patch.get("arguments") {
        if let Some(Value::Array(arr)) = p_args.get("game") {
            return Ok(Value::Array(arr.clone()));
        }
    }
    extract_legacy_vanilla_game_tokens(merged_out).ok_or_else(|| {
        "Forge meta: нужны minecraftArguments, arguments.game или ванильные game-аргументы".into()
    })
}

fn append_legacy_prism_tweakers(game_args: &mut Vec<Value>, prism_patch: &Value) {
    let Some(arr) = prism_patch
        .get("+tweakers")
        .and_then(|x| x.as_array())
    else {
        return;
    };
    for el in arr {
        if let Some(c) = el.as_str().map(str::trim) {
            if !c.is_empty() {
                game_args.push(Value::String("--tweakClass".into()));
                game_args.push(Value::String(c.to_string()));
            }
        }
    }
}

fn merge_prism_jvm_hints(args: &mut Map<String, Value>, prism_patch: &Value) {
    let Some(Value::Object(p_args)) = prism_patch.get("arguments") else {
        return;
    };
    let Some(Value::Array(src)) = p_args.get("jvm") else {
        return;
    };
    if !args.contains_key("jvm") {
        args.insert("jvm".into(), Value::Array(Vec::new()));
    }
    let Some(Value::Array(tgt)) = args.get_mut("jvm") else {
        return;
    };
    for je in src {
        tgt.push(je.clone());
    }
}

pub fn merge_vanilla_with_prism(vanilla: &Value, prism_patch: &Value) -> Result<Value, String> {
    let mut out = vanilla.clone();
    {
        let out_obj = out
            .as_object_mut()
            .ok_or_else(|| "vanilla: не объект".to_string())?;

        let parent_libs: Vec<Value> = out_obj
            .get("libraries")
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default();
        let prism_libs: Vec<Value> = prism_patch
            .get("libraries")
            .and_then(|l| l.as_array())
            .cloned()
            .unwrap_or_default();
        let merged_libs = version_merge::merge_version_libraries(&parent_libs, &prism_libs);
        out_obj.insert("libraries".into(), Value::Array(merged_libs));

        if let Some(mc) = prism_patch.get("mainClass") {
            out_obj.insert("mainClass".into(), mc.clone());
        }
    }

    let mut args = snapshot_arguments_baseline(&out)
        .as_object()
        .cloned()
        .ok_or_else(|| "arguments baseline".to_string())?;

    let mut game_arr = compose_game_arguments(&out, prism_patch)?
        .as_array()
        .cloned()
        .unwrap_or_default();
    append_legacy_prism_tweakers(&mut game_arr, prism_patch);
    args.insert("game".into(), Value::Array(game_arr));
    merge_prism_jvm_hints(&mut args, prism_patch);

    let out_obj = out
        .as_object_mut()
        .ok_or_else(|| "vanilla: не объект".to_string())?;
    out_obj.insert("arguments".into(), Value::Object(args));
    out_obj.remove("minecraftArguments");
    out_obj.remove("inheritsFrom");

    if let Some(mf) = prism_patch.get("mavenFiles") {
        out_obj.insert("mavenFiles".into(), mf.clone());
    }

    Ok(out)
}
