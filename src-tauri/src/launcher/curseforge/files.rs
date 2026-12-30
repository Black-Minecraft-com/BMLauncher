use serde_json::Value;

use crate::launcher::content::{self, InstanceTarget};

use super::api::{get, text};
use super::ids::loader_type;

const FILES_PAGE: u32 = 50;
const FILES_PAGES: u32 = 10;

pub(super) async fn all_files(client: &reqwest::Client, mod_id: u64) -> Result<Vec<Value>, String> {
    let mut out = Vec::new();
    for page in 0..FILES_PAGES {
        let body = get(client, &format!("/mods/{mod_id}/files?index={}&pageSize={FILES_PAGE}", page * FILES_PAGE)).await?;
        let list = body["data"].as_array().cloned().unwrap_or_default();
        let done = (list.len() as u32) < FILES_PAGE;
        out.extend(list);
        if done {
            break;
        }
    }
    out.sort_by_key(|f| std::cmp::Reverse(text(&f["fileDate"])));
    Ok(out)
}

pub(super) async fn file_info(client: &reqwest::Client, mod_id: u64, file_id: u64) -> Result<Value, String> {
    Ok(get(client, &format!("/mods/{mod_id}/files/{file_id}")).await?["data"].take())
}

pub(super) fn pick_release(list: &[Value]) -> Option<Value> {
    list.iter().find(|f| f["releaseType"].as_u64() == Some(1)).or_else(|| list.first()).cloned()
}

pub(super) fn client_files(body: &Value) -> Vec<Value> {
    body["data"].as_array().cloned().unwrap_or_default().into_iter().filter(|f| f["isServerPack"].as_bool() != Some(true)).collect()
}

pub(super) async fn best_file(client: &reqwest::Client, mod_id: u64, target: &InstanceTarget, project_type: &str) -> Result<Value, String> {
    find_file(client, mod_id, target, project_type)
        .await?
        .ok_or_else(|| format!("Нет подходящей версии для Minecraft {}", target.game_version))
}

pub(super) async fn find_file(client: &reqwest::Client, mod_id: u64, target: &InstanceTarget, project_type: &str) -> Result<Option<Value>, String> {
    let gv = content::urlencode(&target.game_version);
    if project_type == "mod" {
        let loaders = content::compatible_loaders(target.loader.as_deref());
        if loaders.is_empty() {
            return Err("Моды не работают в обычной версии без загрузчика — выбери сборку с Fabric, Forge, NeoForge или Quilt.".into());
        }
        for loader in loaders {
            let Some(lt) = loader_type(loader) else { continue };
            let body = get(client, &format!("/mods/{mod_id}/files?gameVersion={gv}&modLoaderType={lt}&pageSize={FILES_PAGE}")).await?;
            if let Some(f) = pick_release(&client_files(&body)) {
                return Ok(Some(f));
            }
        }
        return Ok(None);
    }
    let body = get(client, &format!("/mods/{mod_id}/files?gameVersion={gv}&pageSize={FILES_PAGE}")).await?;
    if let Some(f) = pick_release(&client_files(&body)) {
        return Ok(Some(f));
    }
    if project_type == "datapack" {
        return Ok(None);
    }
    let any = get(client, &format!("/mods/{mod_id}/files?pageSize=10")).await?;
    Ok(pick_release(&client_files(&any)))
}

pub(super) fn file_sha1(file: &Value) -> String {
    file["hashes"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|h| h["algo"].as_u64() == Some(1))
        .map(|h| text(&h["value"]).to_lowercase())
        .unwrap_or_default()
}

pub(super) fn required_mods(file: &Value) -> Vec<u64> {
    file["dependencies"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| d["relationType"].as_u64() == Some(3))
        .filter_map(|d| d["modId"].as_u64())
        .collect()
}
