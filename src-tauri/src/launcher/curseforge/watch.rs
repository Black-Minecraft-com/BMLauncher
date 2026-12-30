use std::collections::HashMap;
use std::path::PathBuf;

use futures_util::{StreamExt, stream};
use serde_json::{Value, json};
use tauri::AppHandle;

use super::api::{MINECRAFT_GAME_ID, get, http, opt_url, post, text};
use super::download::{ManualFile, fetch_manual, manual_page};
use super::files::{all_files, file_sha1, required_mods};
use super::ids::{class_type, file_game_versions, file_loaders, loader_type, project_key, project_num, version_key, version_nums};
use super::project::{mod_info, release_type};

const CHUNK: usize = 400;
const PARALLEL_LOGS: usize = 5;

#[derive(Debug, Clone)]
pub(crate) struct CfFile {
    pub id: String,
    pub project_id: String,
    pub name: String,
    pub published: String,
    pub channel: &'static str,
    pub loaders: Vec<String>,
    pub game_versions: Vec<String>,
    pub sha1: String,
    pub file_name: String,
    pub size: u64,
    pub url: Option<String>,
    pub page: Option<String>,
    pub requires: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct CfMod {
    raw: Value,
    pub project_id: String,
    pub title: String,
    pub slug: String,
    pub project_type: &'static str,
    pub icon_url: Option<String>,
    pub updated: String,
}

pub(crate) struct ByHand {
    pub name: String,
    pub page: String,
    pub file_name: String,
    pub sha1: String,
    pub size: u64,
    pub dest: PathBuf,
}

pub(crate) struct CfWatch {
    pub client: reqwest::Client,
}

pub(crate) fn fingerprint(bytes: &[u8]) -> u32 {
    const M: u32 = 0x5bd1_e995;
    let blank = |b: &u8| matches!(b, 9 | 10 | 13 | 32);
    let len = bytes.iter().filter(|b| !blank(b)).count() as u32;
    let mut h = 1 ^ len;
    let mut word = 0u32;
    let mut shift = 0;
    for b in bytes.iter().filter(|b| !blank(b)) {
        word |= u32::from(*b) << shift;
        shift += 8;
        if shift == 32 {
            let mut k = word.wrapping_mul(M);
            k ^= k >> 24;
            h = h.wrapping_mul(M) ^ k.wrapping_mul(M);
            word = 0;
            shift = 0;
        }
    }
    if shift > 0 {
        h = (h ^ word).wrapping_mul(M);
    }
    h ^= h >> 13;
    h = h.wrapping_mul(M);
    h ^ (h >> 15)
}

impl CfFile {
    pub(super) fn parse(file: &Value, owner: Option<&CfMod>) -> Option<Self> {
        let mod_id = file["modId"].as_u64()?;
        let file_id = file["id"].as_u64()?;
        let url = opt_url(&file["downloadUrl"]);
        Some(Self {
            id: version_key(mod_id, file_id),
            project_id: project_key(mod_id),
            name: text(&file["displayName"]),
            published: text(&file["fileDate"]),
            channel: release_type(file),
            loaders: file_loaders(file),
            game_versions: file_game_versions(file),
            sha1: file_sha1(file),
            file_name: text(&file["fileName"]),
            size: file["fileLength"].as_u64().unwrap_or(0),
            page: owner.filter(|_| url.is_none()).map(|m| manual_page(&m.raw, file_id)),
            url,
            requires: required_mods(file).into_iter().map(project_key).collect(),
        })
    }
}

impl CfMod {
    fn parse(raw: &Value) -> Option<Self> {
        Some(Self {
            project_id: project_key(raw["id"].as_u64()?),
            title: text(&raw["name"]),
            slug: text(&raw["slug"]),
            project_type: class_type(raw["classId"].as_u64().unwrap_or(6)),
            icon_url: opt_url(&raw["logo"]["thumbnailUrl"]).or_else(|| opt_url(&raw["logo"]["url"])),
            updated: text(&raw["dateModified"]),
            raw: raw.clone(),
        })
    }

    pub(crate) fn newest(&self, game_version: &str, loaders: &[String], untagged: bool, allows: impl Fn(&str) -> bool) -> Option<u64> {
        let wanted: Vec<u64> = loaders.iter().filter_map(|l| loader_type(l)).map(u64::from).collect();
        self.raw["latestFilesIndexes"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|i| i["gameVersion"].as_str() == Some(game_version))
            .filter(|i| allows(release_type(i)))
            .filter(|i| match i["modLoader"].as_u64().filter(|l| *l > 0) {
                Some(loader) => wanted.is_empty() || wanted.contains(&loader),
                None => untagged,
            })
            .filter_map(|i| i["fileId"].as_u64())
            .max()
    }
}

impl CfWatch {
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self { client: http()? })
    }

    pub(crate) async fn known(&self, prints: &[(u32, String)]) -> Result<HashMap<String, CfFile>, String> {
        let mut out: HashMap<String, CfFile> = HashMap::new();
        for chunk in prints.chunks(CHUNK) {
            let list: Vec<u32> = chunk.iter().map(|(print, _)| *print).collect();
            let body = post(&self.client, &format!("/fingerprints/{MINECRAFT_GAME_ID}"), &json!({ "fingerprints": list })).await?;
            let mut found: Vec<&Value> = body["data"]["exactMatches"].as_array().into_iter().flatten().map(|m| &m["file"]).collect();
            found.sort_by_key(|f| f["modId"].as_u64());
            for file in found.into_iter().filter_map(|f| CfFile::parse(f, None)) {
                if chunk.iter().any(|(_, sha1)| sha1.eq_ignore_ascii_case(&file.sha1)) {
                    out.entry(file.sha1.clone()).or_insert(file);
                }
            }
        }
        Ok(out)
    }

    pub(crate) async fn mods(&self, ids: &[String]) -> Result<HashMap<String, CfMod>, String> {
        let nums: Vec<u64> = ids.iter().filter_map(|id| project_num(id).ok()).collect();
        let mut out = HashMap::new();
        for chunk in nums.chunks(CHUNK) {
            let body = post(&self.client, "/mods", &json!({ "modIds": chunk, "filterPcOnly": false })).await?;
            out.extend(body["data"].as_array().into_iter().flatten().filter_map(CfMod::parse).map(|m| (m.project_id.clone(), m)));
        }
        Ok(out)
    }

    pub(crate) async fn files(&self, ids: &[u64], mods: &HashMap<String, CfMod>) -> Result<Vec<CfFile>, String> {
        let mut out = Vec::new();
        for chunk in ids.chunks(CHUNK) {
            let body = post(&self.client, "/mods/files", &json!({ "fileIds": chunk })).await?;
            for file in body["data"].as_array().into_iter().flatten().filter(|f| f["isAvailable"].as_bool() != Some(false)) {
                let owner = file["modId"].as_u64().and_then(|id| mods.get(&project_key(id)));
                out.extend(CfFile::parse(file, owner));
            }
        }
        Ok(out)
    }

    pub(crate) async fn all(&self, project_id: &str) -> Result<Vec<CfFile>, String> {
        let id = project_num(project_id)?;
        let owner = CfMod::parse(&mod_info(&self.client, id).await?);
        let list = all_files(&self.client, id).await?;
        Ok(list.iter().filter(|f| f["isServerPack"].as_bool() != Some(true)).filter_map(|f| CfFile::parse(f, owner.as_ref())).collect())
    }

    pub(crate) async fn changelogs(&self, ids: &[String]) -> HashMap<String, String> {
        let mut jobs = Vec::new();
        for id in ids {
            if let Ok((mod_id, file_id)) = version_nums(id) {
                jobs.push(changelog(self.client.clone(), id.clone(), mod_id, file_id));
            }
        }
        let logs: Vec<Option<(String, String)>> = stream::iter(jobs).buffer_unordered(PARALLEL_LOGS).collect().await;
        logs.into_iter().flatten().collect()
    }
}

async fn changelog(client: reqwest::Client, id: String, mod_id: u64, file_id: u64) -> Option<(String, String)> {
    let body = get(&client, &format!("/mods/{mod_id}/files/{file_id}/changelog")).await.ok()?;
    Some((id, body["data"].as_str()?.to_string()))
}

pub(crate) async fn fetch_by_hand(app: &AppHandle, files: Vec<ByHand>) -> Result<(), String> {
    let files = files
        .into_iter()
        .map(|f| ManualFile { name: f.name, page: f.page, file_name: f.file_name, sha1: f.sha1, size: f.size, dest: f.dest })
        .collect();
    fetch_manual(app, files, "content").await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> CfMod {
        CfMod::parse(&json!({
            "id": 7, "name": "Пример", "slug": "sample", "classId": 6, "dateModified": "2026-01-01T00:00:00Z",
            "latestFilesIndexes": [
                { "gameVersion": "1.20.1", "fileId": 10, "releaseType": 1, "modLoader": 1 },
                { "gameVersion": "1.20.1", "fileId": 14, "releaseType": 3, "modLoader": 1 },
                { "gameVersion": "1.20.1", "fileId": 12, "releaseType": 1, "modLoader": 4 },
                { "gameVersion": "1.21.1", "fileId": 20, "releaseType": 1, "modLoader": 1 },
                { "gameVersion": "1.12.2", "fileId": 3, "releaseType": 1, "modLoader": null }
            ]
        }))
        .unwrap()
    }

    #[test]
    fn fingerprint_skips_blanks() {
        assert_eq!(fingerprint(b"a b\tc\r\nd e"), fingerprint(b"abcde"));
        assert_ne!(fingerprint(b"abcde"), fingerprint(b"abcdf"));
    }

    #[test]
    fn newest_respects_loader_version_and_channel() {
        let m = sample();
        let forge = ["forge".to_string()];
        let calm = |c: &str| c == "release";
        assert_eq!(m.newest("1.20.1", &forge, false, calm), Some(10));
        assert_eq!(m.newest("1.20.1", &forge, false, |_| true), Some(14));
        assert_eq!(m.newest("1.20.1", &["fabric".to_string()], false, calm), Some(12));
        assert_eq!(m.newest("1.19.2", &forge, false, calm), None);
        assert_eq!(m.newest("1.12.2", &forge, false, calm), None);
        assert_eq!(m.newest("1.12.2", &forge, true, calm), Some(3));
    }

    #[test]
    fn closed_file_leads_to_its_page() {
        let m = sample();
        let shut = json!({ "id": 10, "modId": 7, "displayName": "x", "fileName": "x.jar", "downloadUrl": null });
        let page = CfFile::parse(&shut, Some(&m)).unwrap().page.unwrap();
        assert_eq!(page, "https://www.curseforge.com/minecraft/mc-mods/sample/download/10");
        let open = json!({ "id": 10, "modId": 7, "fileName": "x.jar", "downloadUrl": "https://edge.forgecdn.net/x.jar" });
        assert!(CfFile::parse(&open, Some(&m)).unwrap().page.is_none());
    }

    #[tokio::test]
    #[ignore]
    async fn live_fingerprint_finds_the_mod() {
        let watch = CfWatch::new().unwrap();
        let old = watch
            .all("cf:238222")
            .await
            .unwrap()
            .into_iter()
            .filter(|f| f.game_versions.iter().any(|v| v == "1.20.1") && f.loaders.iter().any(|l| l == "forge") && f.url.is_some())
            .last()
            .unwrap();
        let bytes = watch.client.get(old.url.clone().unwrap()).send().await.unwrap().bytes().await.unwrap();
        let known = watch.known(&[(fingerprint(&bytes), old.sha1.clone())]).await.unwrap();
        assert_eq!(known.get(&old.sha1).map(|f| f.id.as_str()), Some(old.id.as_str()));
        let mods = watch.mods(&["cf:238222".to_string()]).await.unwrap();
        let next = mods["cf:238222"].newest("1.20.1", &["forge".to_string()], false, |c| c == "release").unwrap();
        let fresh = watch.files(&[next], &mods).await.unwrap().remove(0);
        println!("{} -> {}", old.name, fresh.name);
        assert!(fresh.published > old.published);
        assert!(!watch.changelogs(&[fresh.id]).await.is_empty());
    }
}
