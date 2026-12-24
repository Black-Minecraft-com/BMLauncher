use std::path::Path;

const PLACES: [&str; 3] = ["config/iris.properties", "config/oculus.properties", "optionsshaders.txt"];
const NOTHING: [&str; 4] = ["", "OFF", "(internal)", "(off)"];

fn unescape(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('u') => {
                let code: String = chars.by_ref().take(4).collect();
                out.extend(u32::from_str_radix(&code, 16).ok().and_then(char::from_u32));
            }
            Some(other) => out.push(other),
            None => {}
        }
    }
    out
}

fn chosen(text: &str) -> Option<String> {
    let value = |key: &str| text.lines().find_map(|l| l.trim().strip_prefix(key)?.trim_start().strip_prefix('=')).map(str::trim);
    if value("enableShaders") == Some("false") {
        return None;
    }
    value("shaderPack").map(unescape).filter(|v| !NOTHING.contains(&v.as_str()))
}

pub(crate) fn active_shader(game_dir: &Path) -> Option<String> {
    PLACES.iter().find_map(|p| chosen(&std::fs::read_to_string(game_dir.join(p)).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_iris_and_optifine_choice() {
        assert_eq!(chosen("#now\nshaderPack=Glow v2\\:1.zip\nenableShaders=true\n").as_deref(), Some("Glow v2:1.zip"));
        assert_eq!(chosen("shaderPack=\\u0421\\u0432\\u0435\\u0442.zip\n").as_deref(), Some("Свет.zip"));
        assert_eq!(chosen("shaderPack=Glow.zip\nenableShaders=false\n"), None);
        assert_eq!(chosen("shaderPack=OFF\n"), None);
        assert_eq!(chosen("shaderPack=\n"), None);
    }
}
