use serde_json::{json, Value};

const LWJGL_ARM: &str = "3.3.1-mmachina.1";
const MIRROR: &str = "https://b0b0b0.dev/launcher/lwjgl/3.3.1-mmachina.1/";
const RELEASE: &str = "https://github.com/MinecraftMachina/lwjgl3/releases/download/3.3.1-mmachina.1/";
const MAVEN_CENTRAL: &str = "https://repo1.maven.org/maven2/";
const STOCK_ARM: &str = "3.3.1";

const PATCHED: &[(&str, &str, u64, &str, u64)] = &[
    ("lwjgl", "8e664dd69ad7bbcf2053da23efc7848e39e498db", 719038, "984df31fadaab86838877b112e5b4e4f68a00ccf", 42693),
    ("lwjgl-glfw", "e9a101bca4fa30d26b21b526ff28e7c2d8927f1b", 130128, "71d793d0a5a42e3dfe78eb882abc2523a2c6b496", 129076),
    ("lwjgl-jemalloc", "4fb94224378d3588d52d2beb172f2eeafea2d546", 36976, "b0be721188d2e7195798780b1c5fe7eafe8091c1", 103478),
    ("lwjgl-openal", "d48e753d85916fc8a200ccddc709b36e3865cc4e", 88880, "6b80fc0b982a0723b141e88859c42d6f71bd723f", 346131),
    ("lwjgl-opengl", "962c2a8d2a8cdd3b89de3d78d766ab5e2133c2f4", 929233, "bb575058e0372f515587b5d2d04ff7db185f3ffe", 41667),
    ("lwjgl-stb", "703e4b533e2542560e9f94d6d8bd148be1c1d572", 113273, "98f0ad956c754723ef354d50057cc30417ef376a", 178409),
    ("lwjgl-tinyfd", "1203660b3131cbb8681b17ce6437412545be95e0", 6802, "015b931a2daba8f0c317d84c9d14e8e98ae56e0c", 41384),
];
const OBJC_BRIDGE_OLD: &str = "ca.weblite:java-objc-bridge:1.0.0";
const OBJC_BRIDGE_PATH: &str = "ca/weblite/java-objc-bridge/1.1/java-objc-bridge-1.1.jar";

pub fn for_this_mac(ver: Value) -> Value {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        patch(ver)
    } else {
        ver
    }
}

fn old_lwjgl3(name: &str) -> Option<(&str, Option<&str>)> {
    let mut parts = name.split(':');
    let (group, artifact, version) = (parts.next()?, parts.next()?, parts.next()?);
    if group != "org.lwjgl" {
        return None;
    }
    let mut nums = version.split('.').map(|n| n.parse::<u32>().ok());
    let major = nums.next()??;
    let minor = nums.next()??;
    (major == 3 && minor < 3).then_some((artifact, parts.next()))
}

fn with_rules(mut lib: Value, rules: Option<&Value>) -> Value {
    if let Some(r) = rules {
        lib["rules"] = r.clone();
    }
    lib
}

fn lwjgl_entry(artifact: &str, natives: bool, rules: Option<&Value>) -> Value {
    let classifier = natives.then_some("natives-macos-arm64");
    let lib = match PATCHED.iter().find(|(a, ..)| *a == artifact) {
        Some((_, sha1, size, natives_sha1, natives_size)) => {
            let (name, file, sha1, size) = match classifier {
                Some(c) => (
                    format!("org.lwjgl:{artifact}:{LWJGL_ARM}:{c}"),
                    format!("{artifact}-{LWJGL_ARM}-{c}.jar"),
                    natives_sha1,
                    natives_size,
                ),
                None => (format!("org.lwjgl:{artifact}:{LWJGL_ARM}"), format!("{artifact}-{LWJGL_ARM}.jar"), sha1, size),
            };
            let remote = match classifier {
                Some(c) => format!("{artifact}-{c}.jar"),
                None => format!("{artifact}.jar"),
            };
            json!({
                "name": name,
                "downloads": { "artifact": {
                    "path": format!("org/lwjgl/{artifact}/{LWJGL_ARM}/{file}"),
                    "url": format!("{MIRROR}{remote}"),
                    "mirrors": [format!("{RELEASE}{remote}")],
                    "sha1": sha1,
                    "size": size
                } }
            })
        }
        None => {
            let (name, file) = match classifier {
                Some(c) => (format!("org.lwjgl:{artifact}:{STOCK_ARM}:{c}"), format!("{artifact}-{STOCK_ARM}-{c}.jar")),
                None => (format!("org.lwjgl:{artifact}:{STOCK_ARM}"), format!("{artifact}-{STOCK_ARM}.jar")),
            };
            let path = format!("org/lwjgl/{artifact}/{STOCK_ARM}/{file}");
            json!({
                "name": name,
                "downloads": { "artifact": { "path": path, "url": format!("{MAVEN_CENTRAL}{path}") } }
            })
        }
    };
    with_rules(lib, rules)
}

fn objc_bridge_entry(rules: Option<&Value>) -> Value {
    let lib = json!({
        "name": "ca.weblite:java-objc-bridge:1.1",
        "downloads": { "artifact": {
            "path": OBJC_BRIDGE_PATH,
            "url": format!("https://libraries.minecraft.net/{OBJC_BRIDGE_PATH}")
        } }
    });
    with_rules(lib, rules)
}

fn patch(mut ver: Value) -> Value {
    let Some(libs) = ver.get("libraries").and_then(|l| l.as_array()) else {
        return ver;
    };
    let mut out = Vec::with_capacity(libs.len() + 8);
    let mut changed = false;
    for lib in libs {
        let name = lib.get("name").and_then(|n| n.as_str()).unwrap_or("");
        let rules = lib.get("rules");
        if let Some((artifact, classifier)) = old_lwjgl3(name) {
            changed = true;
            if classifier.is_none() {
                out.push(lwjgl_entry(artifact, false, rules));
                out.push(lwjgl_entry(artifact, true, rules));
            }
            continue;
        }
        if name == OBJC_BRIDGE_OLD {
            changed = true;
            out.push(objc_bridge_entry(rules));
            continue;
        }
        out.push(lib.clone());
    }
    if changed {
        ver["libraries"] = Value::Array(out);
    }
    ver
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(v: &Value) -> Vec<String> {
        v["libraries"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["name"].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn old_lwjgl_becomes_arm() {
        let v = json!({"libraries": [
            {"name": "org.lwjgl:lwjgl-glfw:3.2.1", "natives": {"osx": "natives-macos"},
             "downloads": {"artifact": {"path": "x"}, "classifiers": {"natives-macos": {}}},
             "rules": [{"action": "allow", "os": {"name": "osx"}}]},
            {"name": "org.lwjgl:lwjgl-glfw:3.2.2:natives-linux"},
            {"name": "ca.weblite:java-objc-bridge:1.0.0"},
            {"name": "com.mojang:brigadier:1.0.17"}
        ]});
        let p = patch(v);
        assert_eq!(
            names(&p),
            [
                "org.lwjgl:lwjgl-glfw:3.3.1-mmachina.1",
                "org.lwjgl:lwjgl-glfw:3.3.1-mmachina.1:natives-macos-arm64",
                "ca.weblite:java-objc-bridge:1.1",
                "com.mojang:brigadier:1.0.17"
            ]
        );
        let natives = &p["libraries"][1];
        assert_eq!(natives["rules"][0]["os"]["name"], "osx");
        assert!(natives.get("natives").is_none());
        assert_eq!(
            natives["downloads"]["artifact"]["path"],
            "org/lwjgl/lwjgl-glfw/3.3.1-mmachina.1/lwjgl-glfw-3.3.1-mmachina.1-natives-macos-arm64.jar"
        );
        assert_eq!(
            natives["downloads"]["artifact"]["url"],
            "https://b0b0b0.dev/launcher/lwjgl/3.3.1-mmachina.1/lwjgl-glfw-natives-macos-arm64.jar"
        );
        assert_eq!(
            natives["downloads"]["artifact"]["mirrors"][0],
            "https://github.com/MinecraftMachina/lwjgl3/releases/download/3.3.1-mmachina.1/lwjgl-glfw-natives-macos-arm64.jar"
        );
        assert_eq!(natives["downloads"]["artifact"]["sha1"], "71d793d0a5a42e3dfe78eb882abc2523a2c6b496");
    }

    #[test]
    fn unknown_module_falls_back_to_maven() {
        let p = patch(json!({"libraries": [{"name": "org.lwjgl:lwjgl-xxhash:3.2.2"}]}));
        assert_eq!(names(&p), ["org.lwjgl:lwjgl-xxhash:3.3.1", "org.lwjgl:lwjgl-xxhash:3.3.1:natives-macos-arm64"]);
    }

    #[test]
    fn modern_and_legacy_untouched() {
        let v = json!({"libraries": [
            {"name": "org.lwjgl:lwjgl:3.3.3"},
            {"name": "org.lwjgl.lwjgl:lwjgl:2.9.4-nightly-20150209"}
        ]});
        assert_eq!(patch(v.clone()), v);
    }

    #[test]
    fn patched_needs_no_intel() {
        let v = json!({"libraries": [{"name": "org.lwjgl:lwjgl:3.2.2"}]});
        let p = patch(v);
        assert!(names(&p).iter().any(|n| n.ends_with("natives-macos-arm64")));
    }
}
