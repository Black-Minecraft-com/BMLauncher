mod api;
mod catalog;
mod download;
mod files;
mod ids;
mod install;
mod key;
pub(crate) mod lookup;
mod pack;
mod project;
pub(crate) mod watch;

pub use catalog::{categories, search};
pub use ids::is_cf;
pub(crate) use install::fresh_version;
pub use install::{datapack_plan, install_datapack, install_version, save_version_file};
pub use key::{KeyState, set_key, state};
pub use pack::{install_local, install_modpack, pack_link};
pub use project::{details, pack_versions, versions};

#[cfg(test)]
mod tests {
    use super::*;
    use catalog::{categories, search};
    use ids::{file_game_versions, file_loaders, is_cf, project_num, version_key, version_nums};
    use key::{built_in_key, check_key, masked};
    use pack::pack_version_id;
    use project::{details, versions};
    use serde_json::json;
    use crate::launcher::content::SearchQuery;

    #[test]
    fn key_is_built_in() {
        assert!(built_in_key().is_some_and(|k| k.len() > 20), "ключ CurseForge не подставился при сборке");
    }

    #[test]
    fn mask_shows_only_tail() {
        assert_eq!(masked("abcdefgh1234"), "••••••••1234");
    }

    #[test]
    fn ids_round_trip() {
        assert!(is_cf("cf:238222"));
        assert!(!is_cf("AANobbMI"));
        assert_eq!(project_num("cf:238222").unwrap(), 238222);
        assert_eq!(version_nums(&version_key(238222, 9882487)).unwrap(), (238222, 9882487));
        assert!(version_nums("cf:238222").is_err());
    }

    #[test]
    fn pack_loader_from_manifest() {
        let m = json!({ "minecraft": { "version": "1.20.1", "modLoaders": [{ "id": "forge-47.2.0", "primary": true }] } });
        assert_eq!(pack_version_id(&m).unwrap(), "1.20.1-forge");
        let m = json!({ "minecraft": { "version": "1.21.1", "modLoaders": [{ "id": "neoforge-21.1.1", "primary": true }] } });
        assert_eq!(pack_version_id(&m).unwrap(), "1.21.1-neoforge");
    }

    #[test]
    fn file_tags_split() {
        let f = json!({ "gameVersions": ["Client", "1.20.1", "Forge", "NeoForge", "Server"] });
        assert_eq!(file_game_versions(&f), vec!["1.20.1"]);
        assert_eq!(file_loaders(&f), vec!["forge", "neoforge"]);
    }

    #[tokio::test]
    #[ignore]
    async fn built_in_key_works() {
        check_key(built_in_key().expect("нет ключа")).await.unwrap();
        assert!(check_key("definitely-not-a-key").await.is_err());
    }

    #[tokio::test]
    #[ignore]
    async fn live_search_and_files() {
        let q: SearchQuery = serde_json::from_value(json!({ "query": "jei", "projectType": "mod", "page": 1 })).unwrap();
        let page = search(&q).await.unwrap();
        assert!(page.hits.iter().any(|h| h.project_id == "cf:238222"));
        let cats = categories("mod").await.unwrap();
        assert!(cats.iter().any(|c| c.label.is_some()));
        let filtered: SearchQuery = serde_json::from_value(json!({
            "query": "", "projectType": "mod", "page": 1, "categories": [cats[0].name], "loaders": ["fabric"], "gameVersions": ["1.20.1"]
        }))
        .unwrap();
        assert!(search(&filtered).await.unwrap().total > 0);
        let v = versions("cf:238222").await.unwrap();
        assert!(v.iter().any(|x| x.loaders.contains(&"forge".to_string())));
        let d = details("cf:238222").await.unwrap();
        assert!(!d.body_html.is_empty());
    }
}
