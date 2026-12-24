use serde_json::Value;

pub fn is_forge_version_id(version_id: &str) -> bool {
    version_id.ends_with("-forge") && !version_id.ends_with("-neoforge")
}

pub fn json_uses_forge_wrapper(v: &Value) -> bool {
    v.get("mainClass")
        .and_then(|m| m.as_str())
        .map(|s| {
            let l = s.to_lowercase();
            l.contains("zekerzhayard") || l.contains("forgewrapper")
        })
        .unwrap_or(false)
}

pub fn prism_forge_json_missing_installer_tool_deps(v: &Value) -> bool {
    let Some(libs) = v.get("libraries").and_then(|l| l.as_array()) else {
        return true;
    };
    let mut gson_210 = false;
    let mut asm_97 = false;
    let mut asm_tree_97 = false;
    let mut asm_commons_97 = false;
    let mut jopt_simple = false;
    for el in libs {
        let Some(name) = el.get("name").and_then(|n| n.as_str()) else {
            continue;
        };
        if name == "com.google.code.gson:gson:2.10.1" {
            gson_210 = true;
        }
        if name == "org.ow2.asm:asm:9.7" {
            asm_97 = true;
        }
        if name == "org.ow2.asm:asm-tree:9.7" {
            asm_tree_97 = true;
        }
        if name == "org.ow2.asm:asm-commons:9.7" {
            asm_commons_97 = true;
        }
        if name.starts_with("net.sf.jopt-simple:jopt-simple:") {
            jopt_simple = true;
        }
    }
    !(gson_210 && asm_97 && asm_tree_97 && asm_commons_97 && jopt_simple)
}
