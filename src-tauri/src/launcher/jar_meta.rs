use std::fs::File;
use std::io::Read;
use std::path::Path;

use base64::Engine;
use serde::Serialize;
use serde_json::Value;

const ICON_LIMIT: u64 = 96 * 1024;
const AUTHORS_LIMIT: usize = 4;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JarMeta {
    pub title: Option<String>,
    pub version: Option<String>,
    pub authors: Vec<String>,
    pub icon: Option<String>,
}

struct JarArchive {
    zip: zip::ZipArchive<File>,
}

impl JarArchive {
    fn open(path: &Path) -> Option<Self> {
        let zip = zip::ZipArchive::new(File::open(path).ok()?).ok()?;
        Some(Self { zip })
    }

    fn text(&mut self, name: &str) -> Option<String> {
        let mut entry = self.zip.by_name(name).ok()?;
        let mut s = String::new();
        entry.read_to_string(&mut s).ok()?;
        Some(s)
    }

    fn json(&mut self, name: &str) -> Option<Value> {
        serde_json::from_str(&self.text(name)?).ok()
    }

    fn image(&mut self, name: &str) -> Option<String> {
        let name = name.trim_start_matches('/');
        let mut entry = self.zip.by_name(name).ok()?;
        if entry.size() > ICON_LIMIT {
            return None;
        }
        let mut bytes = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut bytes).ok()?;
        let mime = if name.to_ascii_lowercase().ends_with(".jpg") || name.to_ascii_lowercase().ends_with(".jpeg") {
            "image/jpeg"
        } else {
            "image/png"
        };
        Some(format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes)))
    }
}

struct Clean;

impl Clean {
    fn text(v: Option<&str>) -> Option<String> {
        v.map(str::trim).filter(|s| !s.is_empty() && !s.contains("${")).map(str::to_string)
    }

    fn people(list: impl IntoIterator<Item = String>) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for name in list.into_iter().map(|s| s.trim().to_string()) {
            if !name.is_empty() && !name.contains("${") && !out.contains(&name) {
                out.push(name);
            }
            if out.len() == AUTHORS_LIMIT {
                break;
            }
        }
        out
    }

    fn icon_path(v: &Value) -> Option<String> {
        match v {
            Value::String(s) => Some(s.clone()),
            Value::Object(sizes) => sizes
                .iter()
                .filter_map(|(k, v)| Some((k.parse::<u32>().ok()?, v.as_str()?)))
                .min_by_key(|(size, _)| size.abs_diff(64))
                .map(|(_, p)| p.to_string()),
            _ => None,
        }
    }
}

trait MetaSource {
    fn read(&self, jar: &mut JarArchive) -> Option<JarMeta>;
}

struct FabricSource;

impl MetaSource for FabricSource {
    fn read(&self, jar: &mut JarArchive) -> Option<JarMeta> {
        let v = jar.json("fabric.mod.json")?;
        let authors = v["authors"].as_array().map(|a| {
            a.iter()
                .filter_map(|p| p.as_str().or_else(|| p["name"].as_str()).map(str::to_string))
                .collect::<Vec<_>>()
        });
        let icon = Clean::icon_path(&v["icon"]).and_then(|p| jar.image(&p));
        Some(JarMeta {
            title: Clean::text(v["name"].as_str()),
            version: Clean::text(v["version"].as_str()),
            authors: Clean::people(authors.unwrap_or_default()),
            icon,
        })
    }
}

struct QuiltSource;

impl MetaSource for QuiltSource {
    fn read(&self, jar: &mut JarArchive) -> Option<JarMeta> {
        let v = jar.json("quilt.mod.json")?;
        let ql = &v["quilt_loader"];
        let meta = &ql["metadata"];
        let authors = meta["contributors"].as_object().map(|o| o.keys().cloned().collect::<Vec<_>>());
        let icon = Clean::icon_path(&meta["icon"]).and_then(|p| jar.image(&p));
        Some(JarMeta {
            title: Clean::text(meta["name"].as_str()),
            version: Clean::text(ql["version"].as_str()),
            authors: Clean::people(authors.unwrap_or_default()),
            icon,
        })
    }
}

struct TomlSource {
    file: &'static str,
}

impl TomlSource {
    fn value(line: &str) -> Option<String> {
        let rest = line[line.find('=')? + 1..].trim();
        let q = rest.chars().next()?;
        if !matches!(q, '"' | '\'') {
            return None;
        }
        let body = &rest[1..];
        Some(body[..body.find(q)?].to_string())
    }

    fn key(line: &str) -> &str {
        line.split('=').next().unwrap_or("").trim()
    }
}

impl MetaSource for TomlSource {
    fn read(&self, jar: &mut JarArchive) -> Option<JarMeta> {
        let text = jar.text(self.file)?;
        let mut meta = JarMeta::default();
        let mut logo: Option<String> = None;
        let mut in_mod = false;
        let mut seen_mod = false;
        for line in text.lines().map(str::trim) {
            if line.starts_with('[') {
                in_mod = line == "[[mods]]" && !seen_mod;
                seen_mod |= line == "[[mods]]";
                continue;
            }
            match (in_mod, TomlSource::key(line)) {
                (false, "logoFile") => logo = logo.or_else(|| TomlSource::value(line)),
                (true, "displayName") => meta.title = Clean::text(TomlSource::value(line).as_deref()),
                (true, "version") => meta.version = Clean::text(TomlSource::value(line).as_deref()),
                (true, "authors") => {
                    let raw = TomlSource::value(line).unwrap_or_default();
                    meta.authors = Clean::people(raw.split([',', '&']).map(str::to_string));
                }
                (true, "logoFile") => logo = TomlSource::value(line).or(logo),
                _ => {}
            }
        }
        meta.icon = logo.and_then(|p| jar.image(&p));
        Some(meta)
    }
}

impl JarMeta {
    pub fn read(path: &Path) -> Option<Self> {
        let mut jar = JarArchive::open(path)?;
        let sources: [&dyn MetaSource; 4] = [
            &FabricSource,
            &QuiltSource,
            &TomlSource { file: "META-INF/neoforge.mods.toml" },
            &TomlSource { file: "META-INF/mods.toml" },
        ];
        sources.iter().find_map(|s| s.read(&mut jar))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn jar(tag: &str, files: &[(&str, &[u8])]) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("blau-jarmeta-{tag}-{}.jar", std::process::id()));
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        for (name, body) in files {
            zip.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(body).unwrap();
        }
        zip.finish().unwrap();
        path
    }

    #[test]
    fn fabric_gives_title_version_authors_and_icon() {
        let path = jar(
            "fabric",
            &[
                (
                    "fabric.mod.json",
                    br#"{"id":"x","name":"BM Cosmetics","version":"1.4.3","authors":["b0b0b0",{"name":"Pixel"}],"icon":"assets/x/icon.png"}"#,
                ),
                ("assets/x/icon.png", b"png"),
            ],
        );
        let meta = JarMeta::read(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("BM Cosmetics"));
        assert_eq!(meta.version.as_deref(), Some("1.4.3"));
        assert_eq!(meta.authors, vec!["b0b0b0", "Pixel"]);
        assert!(meta.icon.unwrap().starts_with("data:image/png;base64,"));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn forge_toml_reads_the_first_mod_and_skips_placeholders() {
        let toml = "logoFile=\"logo.png\"\n[[mods]]\nmodId=\"a\"\nversion=\"${file.jarVersion}\"\ndisplayName=\"Alpha\"\nauthors=\"Ann, Bob\"\n[[dependencies.a]]\nversion=\"[1,)\"\n";
        let path = jar("forge", &[("META-INF/mods.toml", toml.as_bytes()), ("logo.png", b"png")]);
        let meta = JarMeta::read(&path).unwrap();
        assert_eq!(meta.title.as_deref(), Some("Alpha"));
        assert_eq!(meta.version, None);
        assert_eq!(meta.authors, vec!["Ann", "Bob"]);
        assert!(meta.icon.is_some());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_plain_zip_has_no_meta() {
        let path = jar("plain", &[("readme.txt", b"hi")]);
        assert_eq!(JarMeta::read(&path), None);
        let _ = std::fs::remove_file(path);
    }
}
