use serde_json::Value;

use crate::launcher::content::{self, InstanceTarget};

use super::api::{MINECRAFT_GAME_ID, get, text};
use super::files::client_files;
use super::ids::{class_id, loader_type, project_key, project_num, version_nums};
use super::project::mod_info;
use super::watch::{CfFile, CfWatch, fingerprint};

const PAGE: u32 = 50;
const AUTHORS: usize = 3;
const NOT_THERE: &str = "Не найдено на CurseForge";

pub(crate) struct Named {
    pub(crate) project: String,
    pub(crate) names: Vec<String>,
}

fn absent<T: Default>(answer: Result<T, String>) -> Result<T, String> {
    match answer {
        Err(e) if e == NOT_THERE => Ok(T::default()),
        other => other,
    }
}

fn named(list: &Value) -> Vec<Named> {
    let read = |m: &Value| Some(Named { project: project_key(m["id"].as_u64()?), names: vec![text(&m["slug"]), text(&m["name"])] });
    list.as_array().into_iter().flatten().filter_map(read).collect()
}

impl CfWatch {
    pub(crate) async fn mods_by_slug(&self, slug: &str) -> Result<Vec<String>, String> {
        let path = format!("/mods/search?gameId={MINECRAFT_GAME_ID}&classId={}&slug={}", class_id("mod")?, content::urlencode(slug));
        let body = absent(get(&self.client, &path).await)?;
        Ok(named(&body["data"]).into_iter().filter(|m| m.names[0].eq_ignore_ascii_case(slug)).map(|m| m.project).collect())
    }

    pub(crate) async fn same_author(&self, project: &str) -> Result<Vec<Named>, String> {
        let owner = absent(mod_info(&self.client, project_num(project)?).await)?;
        let authors: Vec<u64> = owner["authors"].as_array().into_iter().flatten().filter_map(|a| a["id"].as_u64()).collect();
        let mut out = Vec::new();
        for author in authors.into_iter().take(AUTHORS) {
            let path = format!("/mods/search?gameId={MINECRAFT_GAME_ID}&classId={}&authorId={author}&pageSize={PAGE}", class_id("mod")?);
            out.extend(named(&absent(get(&self.client, &path).await)?["data"]));
        }
        Ok(out)
    }

    pub(crate) async fn file(&self, version_id: &str) -> Result<Option<CfFile>, String> {
        let (mod_id, file_id) = version_nums(version_id)?;
        let body = absent(get(&self.client, &format!("/mods/{mod_id}/files/{file_id}")).await)?;
        Ok(CfFile::parse(&body["data"], None))
    }

    pub(crate) async fn file_of_jar(&self, bytes: &[u8], sha1: &str) -> Result<Option<CfFile>, String> {
        Ok(self.known(&[(fingerprint(bytes), sha1.to_string())]).await?.into_values().next())
    }

    pub(crate) async fn fitting(&self, project: &str, target: Option<&InstanceTarget>) -> Result<Vec<CfFile>, String> {
        let mod_id = project_num(project)?;
        let mut filters = vec![String::new()];
        if let Some(t) = target {
            let game = content::urlencode(&t.game_version);
            let loaders = content::compatible_loaders(t.loader.as_deref());
            filters = loaders.iter().filter_map(|l| loader_type(l)).map(|l| format!("&gameVersion={game}&modLoaderType={l}")).collect();
        }
        for filter in filters {
            let body = absent(get(&self.client, &format!("/mods/{mod_id}/files?pageSize={PAGE}{filter}")).await)?;
            let mut files: Vec<CfFile> = client_files(&body).iter().filter_map(|f| CfFile::parse(f, None)).collect();
            if !files.is_empty() {
                files.sort_by(|a, b| b.published.cmp(&a.published));
                return Ok(files);
            }
        }
        Ok(Vec::new())
    }
}
