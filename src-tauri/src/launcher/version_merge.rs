use std::collections::HashMap;

use serde_json::{Map, Value};

use crate::launcher::paths::MinecraftPaths;

pub fn resolve_inheritance(mc: &MinecraftPaths, child: &Value) -> Result<Value, String> {
    let Some(parent_id) = child
        .get("inheritsFrom")
        .and_then(|x| x.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(child.clone());
    };
    let parent_path = mc.version_json_path(parent_id);
    let raw = std::fs::read_to_string(&parent_path).map_err(|e| {
        format!(
            "inheritsFrom «{}»: не прочитан {} ({})",
            parent_id,
            parent_path.display(),
            e
        )
    })?;
    let parent: Value = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
    let parent = resolve_inheritance(mc, &parent)?;
    Ok(merge_profile(&parent, child))
}

fn lib_coord_key(lib: &Value) -> Option<String> {
    let name = lib.get("name").and_then(|x| x.as_str()).map(str::trim)?;
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let classifier = parts.get(3).copied().unwrap_or("");
    if classifier.is_empty() {
        Some(format!("{}:{}", parts[0], parts[1]))
    } else {
        Some(format!("{}:{}:{}", parts[0], parts[1], classifier))
    }
}

fn merge_library_arrays(parent: &[Value], child: &[Value]) -> Vec<Value> {
    let mut ordered: Vec<Value> = parent.to_vec();
    let mut idx: HashMap<String, usize> = HashMap::new();
    for (i, lib) in ordered.iter().enumerate() {
        if let Some(k) = lib_coord_key(lib) {
            idx.insert(k, i);
        }
    }
    for lib in child {
        let Some(k) = lib_coord_key(lib) else {
            ordered.push(lib.clone());
            continue;
        };
        if let Some(&i) = idx.get(&k) {
            ordered[i] = lib.clone();
        } else {
            idx.insert(k.clone(), ordered.len());
            ordered.push(lib.clone());
        }
    }
    ordered
}

pub fn merge_version_libraries(parent: &[Value], child: &[Value]) -> Vec<Value> {
    merge_library_arrays(parent, child)
}

fn merge_launch_arguments(parent_args: Option<&Value>, child_args: &Value) -> Value {
    let Some(child_obj) = child_args.as_object() else {
        return child_args.clone();
    };
    let parent_obj = parent_args.and_then(|p| p.as_object());

    let mut out = Map::new();

    let mut jvm = Vec::new();
    if let Some(po) = parent_obj {
        if let Some(Value::Array(arr)) = po.get("jvm") {
            jvm.extend(arr.iter().cloned());
        }
    }
    if let Some(Value::Array(arr)) = child_obj.get("jvm") {
        jvm.extend(arr.iter().cloned());
    }
    out.insert("jvm".to_string(), Value::Array(jvm));

    let mut game = Vec::new();
    if let Some(po) = parent_obj {
        if let Some(Value::Array(arr)) = po.get("game") {
            game.extend(arr.iter().cloned());
        }
    }
    if let Some(Value::Array(arr)) = child_obj.get("game") {
        game.extend(arr.iter().cloned());
    }
    out.insert("game".to_string(), Value::Array(game));

    if let Some(po) = parent_obj {
        for (k, v) in po {
            if k == "jvm" || k == "game" {
                continue;
            }
            out.entry(k.clone()).or_insert_with(|| v.clone());
        }
    }
    for (k, v) in child_obj {
        if k == "jvm" || k == "game" {
            continue;
        }
        out.insert(k.clone(), v.clone());
    }

    Value::Object(out)
}

fn merge_profile(parent: &Value, child: &Value) -> Value {
    let Some(mut out_map) = parent.as_object().cloned() else {
        return child.clone();
    };

    if let Some(child_libs) = child.get("libraries").and_then(|x| x.as_array()) {
        let parent_libs = out_map
            .get("libraries")
            .and_then(|x| x.as_array())
            .cloned()
            .unwrap_or_default();
        let merged = merge_library_arrays(&parent_libs, child_libs);
        out_map.insert("libraries".to_string(), Value::Array(merged));
    }

    if let Some(cd) = child.get("downloads").and_then(|x| x.as_object()) {
        let mut merged_dl = out_map
            .get("downloads")
            .and_then(|x| x.as_object())
            .cloned()
            .unwrap_or_default();
        for (k, v) in cd {
            merged_dl.insert(k.clone(), v.clone());
        }
        out_map.insert("downloads".to_string(), Value::Object(merged_dl));
    }

    if let Some(args) = child.get("arguments") {
        let merged = merge_launch_arguments(out_map.get("arguments"), args);
        out_map.insert("arguments".to_string(), merged);
    }

    for k in [
        "id",
        "mainClass",
        "minecraftArguments",
        "minimumLauncherVersion",
        "releaseTime",
        "time",
        "type",
        "assets",
        "jar",
        "logging",
    ] {
        if let Some(v) = child.get(k) {
            out_map.insert(k.to_string(), v.clone());
        }
    }

    if let Some(v) = child.get("assetIndex") {
        out_map.insert("assetIndex".to_string(), v.clone());
    }
    if let Some(v) = child.get("javaVersion") {
        out_map.insert("javaVersion".to_string(), v.clone());
    }

    out_map.remove("inheritsFrom");
    Value::Object(out_map)
}
