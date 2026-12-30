mod agreement;
mod cache;
mod complete;
mod failure;
mod fixing;
mod game_fit;
mod jar;
mod manifests;
mod model;
mod needs;
mod order;
mod prelaunch;
mod ranges;
mod renew;
mod repair;
mod resolve;
mod source;
mod stores;

pub(crate) use cache::scan;
pub(crate) use complete::complete;
pub(crate) use game_fit::GameFit;
pub(crate) use fixing::add_missing;
pub use fixing::{fix, instance_needs};
pub use model::DepNeed;
#[cfg(test)]
pub(crate) use fixing::fix_in;
pub(crate) use jar::ModJar;
pub(crate) use needs::{check, fabric_api_module, from_log, merge};
pub(crate) use ranges::cmp_version;
pub(crate) use order::{clashes, dependents, is_fabric_api, misfits, name_in, needed_files};
pub(crate) use renew::{Renewal, Wish, curseforge_key};
pub(crate) use source::ModSource;
pub(crate) use stores::Stores;
pub use prelaunch::before_launch;

#[cfg(test)]
pub(crate) mod fake_net;
#[cfg(test)]
mod repair_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use std::io::Cursor;
    use resolve::fits;
    use jar::info_of_bytes as info_of;
    use needs::{check, known_names};
    use ranges::{maven_ok, semver_ok};

    fn jar_bytes(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Cursor::new(Vec::new());
        {
            let mut w = zip::ZipWriter::new(&mut buf);
            for (name, body) in files {
                w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
                w.write_all(body).unwrap();
            }
            w.finish().unwrap();
        }
        buf.into_inner()
    }

    fn emotecraft_case() -> Vec<ModJar> {
        let emote = br#"{"id":"emotecraft","name":"Emotecraft","version":"3.6.0-b.build.182","depends":{"minecraft":">=26.1","fabricloader":">=0.16","fabric-rendering-v1":">=12.5.1+fbe231d52c","fabric-command-api-v2":"*","fabric-key-mapping-api-v1":"*","fabric-message-api-v1":"*","fabric-sound-api-v1":"*","player_animation_library":">=1.3.0"}}"#;
        let pal = br#"{"id":"player_animation_library","name":"Player Animation Library","version":"1.2.10+mc.26.1","depends":{"fabric-command-api-v2":"*"}}"#;
        vec![
            ModJar { file: "emotecraft.jar".into(), info: info_of(&jar_bytes(&[("fabric.mod.json", emote)])) },
            ModJar { file: "PlayerAnimationLibMerged-1.2.10+mc.26.1.jar".into(), info: info_of(&jar_bytes(&[("fabric.mod.json", pal)])) },
        ]
    }

    #[test]
    fn emotecraft_needs_fabric_api_and_newer_animation_library() {
        let needs = check(&emotecraft_case(), Some("fabric"));
        assert_eq!(needs.len(), 2);
        let api = needs.iter().find(|n| n.id == "fabric-api").unwrap();
        assert_eq!(api.name.as_deref(), Some("Fabric API"));
        assert!(api.have.is_none());
        assert!(api.min.is_none());
        assert!(fits(api, "0.155.5+26.1.2"));
        assert_eq!(api.by, vec!["Emotecraft".to_string(), "Player Animation Library".to_string()]);
        let pal = needs.iter().find(|n| n.id == "player_animation_library").unwrap();
        assert_eq!(pal.have.as_deref(), Some("1.2.10+mc.26.1"));
        assert_eq!(pal.min.as_deref(), Some("1.3.0"));
        assert_eq!(pal.have_file.as_deref(), Some("PlayerAnimationLibMerged-1.2.10+mc.26.1.jar"));
        assert!(fits(pal, "1.3.1+mc.26.x"));
        assert!(!fits(pal, "1.2.10"));
    }

    #[test]
    fn nested_fabric_api_modules_count_as_present() {
        let module = br#"{"id":"fabric-command-api-v2","version":"2.2.0"}"#;
        let inner = jar_bytes(&[("fabric.mod.json", module)]);
        let api = br#"{"id":"fabric-api","name":"Fabric API","version":"0.140.0","jars":[{"file":"META-INF/jars/cmd.jar"}]}"#;
        let user = br#"{"id":"thing","version":"1","depends":{"fabric-command-api-v2":"*"}}"#;
        let jars = vec![
            ModJar { file: "api.jar".into(), info: info_of(&jar_bytes(&[("fabric.mod.json", api), ("META-INF/jars/cmd.jar", &inner)])) },
            ModJar { file: "thing.jar".into(), info: info_of(&jar_bytes(&[("fabric.mod.json", user)])) },
        ];
        assert!(check(&jars, Some("fabric")).is_empty());
    }

    #[test]
    fn forge_mandatory_dependency_with_range() {
        let toml = br#"
[[mods]]
modId="rei"
version="9.0"
[[dependencies.rei]]
modId="architectury"
mandatory=true
versionRange="[9.1.12,)"
side="BOTH"
[[dependencies.rei]]
modId="jei"
mandatory=false
versionRange="[1,)"
"#;
        let arch = b"[[mods]]\nmodId=\"architectury\"\nversion=\"9.0.1\"\n";
        let jars = vec![
            ModJar { file: "rei.jar".into(), info: info_of(&jar_bytes(&[("META-INF/mods.toml", toml)])) },
            ModJar { file: "arch.jar".into(), info: info_of(&jar_bytes(&[("META-INF/mods.toml", arch)])) },
        ];
        let needs = check(&jars, Some("forge"));
        assert_eq!(needs.len(), 1);
        assert_eq!(needs[0].id, "architectury");
        assert_eq!(needs[0].min.as_deref(), Some("9.1.12"));
        assert_eq!(needs[0].have.as_deref(), Some("9.0.1"));
    }

    #[test]
    fn version_ranges() {
        assert!(semver_ok("1.3.0", ">=1.3.0"));
        assert!(!semver_ok("1.3.0-beta.1", ">=1.3.0"));
        assert!(semver_ok("1.20.4", "1.20.x"));
        assert!(semver_ok("1.2.5", "~1.2.0"));
        assert!(!semver_ok("1.3.0", "~1.2.0"));
        assert!(semver_ok("2.9", "^2.1"));
        assert!(!semver_ok("3.0", "^2.1"));
        assert!(semver_ok("1.5", ">=1.0 <2.0"));
        assert!(maven_ok("47.1.0", "[47,)"));
        assert!(!maven_ok("46.9", "[47,)"));
        assert!(maven_ok("1.0", "(,2.0)"));
        assert!(!maven_ok("2.0", "(,2.0)"));
    }

    #[test]
    fn quilt_maps_fabric_modules_to_qsl() {
        assert_eq!(known_names("fabric-command-api-v2", true)[0], "qsl");
        assert_eq!(known_names("fabric-command-api-v2", false)[0], "fabric-api");
    }
}
