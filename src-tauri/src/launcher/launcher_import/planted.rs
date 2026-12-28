use std::path::{Path, PathBuf};

use super::sources::{data_dir, home_dir, read_json};
use crate::launcher::server_list::{self, same_server};

struct Planted {
    name: String,
    address: String,
}

fn records_in(dir: &Path) -> Vec<Planted> {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name().to_string_lossy().into_owned();
            name.starts_with("InnerStateServer-") && name.ends_with(".json")
        })
        .filter_map(|e| read_json(&e.path()))
        .flat_map(|json| json.as_array().cloned().unwrap_or_default())
        .filter(|s| s["remote"].as_bool() == Some(true))
        .filter_map(|s| Some(Planted { name: s["name"].as_str()?.to_string(), address: s["address"].as_str()?.to_string() }))
        .collect()
}

fn record_dirs(source: &Path) -> Vec<PathBuf> {
    let mut out = vec![source.to_path_buf()];
    out.extend(source.parent().filter(|p| p.ends_with("versions")).and_then(Path::parent).map(Path::to_path_buf));
    for base in [data_dir(), home_dir()].into_iter().flatten() {
        out.extend([base.join(".tlauncher"), base.join("tlauncher")]);
    }
    out
}

fn drop_known(target: &Path, planted: &[Planted]) -> Vec<String> {
    let ours = |name: &str, ip: &str| planted.iter().any(|p| p.name == name && same_server(&p.address, ip));
    let names: Vec<String> = server_list::entries(target).into_iter().filter(|(name, ip)| ours(name, ip)).map(|(name, _)| name).collect();
    if names.is_empty() || server_list::forget(target, ours).is_err() {
        return Vec::new();
    }
    names
}

pub fn drop_planted(source: &Path, target: &Path) -> Vec<String> {
    let planted: Vec<Planted> = record_dirs(source).iter().flat_map(|dir| records_in(dir)).collect();
    drop_known(target, &planted)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_servers_written_down_by_the_launcher_go_away() {
        let dir = std::env::temp_dir().join(format!("blau-planted-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let pack = dir.join("versions").join("Pack");
        std::fs::create_dir_all(&pack).unwrap();
        let record = |name: &str, address: &str, remote: bool| serde_json::json!({ "name": name, "address": address, "remote": remote });
        let body = serde_json::json!([record("Подсунутый", "ad.example.org:25565", true), record("Свой", "own.example.org", false)]);
        std::fs::write(dir.join("InnerStateServer-1.3.json"), body.to_string()).unwrap();
        for (name, ip) in [("Подсунутый", "ad.example.org"), ("Играю тут", "ad.example.org:25570"), ("Свой", "own.example.org")] {
            server_list::remember(&pack, name, ip).unwrap();
        }
        assert_eq!(drop_planted(&pack, &pack), ["Подсунутый"]);
        let mut left: Vec<String> = server_list::entries(&pack).into_iter().map(|(name, _)| name).collect();
        left.sort();
        assert_eq!(left, ["Играю тут", "Свой"]);
        assert!(drop_planted(&pack, &pack).is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn same_address_under_the_players_own_name_stays() {
        let dir = std::env::temp_dir().join(format!("blau-planted-own-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        server_list::remember(&dir, "Мой любимый", "ad.example.org").unwrap();
        let planted = [Planted { name: "Подсунутый".into(), address: "ad.example.org:25565".into() }];
        assert!(drop_known(&dir, &planted).is_empty());
        assert_eq!(server_list::entries(&dir).len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
