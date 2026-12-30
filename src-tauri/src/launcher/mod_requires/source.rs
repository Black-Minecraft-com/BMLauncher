use std::future::Future;
use std::time::Duration;

use serde_json::Value;
use sha1::{Digest, Sha1};

use crate::launcher::content::{self, InstanceTarget};
use crate::launcher::curseforge::lookup::Named;

const ANSWER_LIMIT: Duration = Duration::from_secs(45);
const PEOPLE: usize = 3;
const NOT_THERE: &str = "Не найдено на Modrinth";

#[derive(Clone, Debug, Default)]
pub(crate) struct Release {
    pub(super) id: String,
    pub(super) project: String,
    pub(super) number: String,
    pub(super) stable: bool,
    pub(super) file_name: String,
    pub(super) url: String,
    pub(super) sha1: String,
    pub(super) requires: Vec<String>,
    pub(super) loose: Vec<String>,
}

impl Release {
    fn parse(v: &Value) -> Option<Self> {
        let files = v["files"].as_array()?;
        let file = files.iter().find(|f| f["primary"].as_bool() == Some(true)).or_else(|| files.first())?;
        Some(Self {
            id: v["id"].as_str()?.to_string(),
            project: v["project_id"].as_str()?.to_string(),
            number: v["version_number"].as_str().unwrap_or_default().to_string(),
            stable: v["version_type"].as_str() == Some("release"),
            file_name: file["filename"].as_str()?.to_string(),
            url: file["url"].as_str()?.to_string(),
            sha1: file["hashes"]["sha1"].as_str().unwrap_or_default().to_string(),
            requires: content::required_projects(v),
            loose: content::required_links(v).into_iter().filter(|l| l.project.is_none()).filter_map(|l| l.version).collect(),
        })
    }
}

pub(crate) struct JarPrint {
    pub(super) sha1: String,
    pub(super) bytes: Vec<u8>,
}

impl JarPrint {
    pub(super) fn of(bytes: Vec<u8>) -> Self {
        Self { sha1: content::hex(&Sha1::digest(&bytes)), bytes }
    }
}

pub(crate) trait ModSource: Sync {
    fn projects(&self, slug: &str) -> impl Future<Output = Result<Vec<String>, String>> + Send;
    fn release(&self, version_id: &str) -> impl Future<Output = Result<Option<Release>, String>> + Send;
    fn releases_of_jar(&self, jar: &JarPrint) -> impl Future<Output = Result<Vec<Release>, String>> + Send;
    fn releases(&self, project: &str, target: Option<&InstanceTarget>) -> impl Future<Output = Result<Vec<Release>, String>> + Send;
    fn same_author(&self, project: &str) -> impl Future<Output = Result<Vec<Named>, String>> + Send;
    fn download(&self, release: &Release) -> impl Future<Output = Result<Vec<u8>, String>> + Send;

    fn asked_everywhere(&self) -> bool {
        false
    }
}

pub(crate) struct Modrinth {
    client: reqwest::Client,
}

impl Modrinth {
    pub(crate) fn new() -> Result<Self, String> {
        Ok(Self { client: content::http()? })
    }

    async fn get(&self, path: &str) -> Result<Option<Value>, String> {
        match tokio::time::timeout(ANSWER_LIMIT, content::api_get(&self.client, path)).await {
            Ok(Ok(v)) => Ok(Some(v)),
            Ok(Err(e)) if e == NOT_THERE => Ok(None),
            Ok(Err(e)) => Err(e),
            Err(_) => Err("Modrinth недоступен: долго не отвечает".into()),
        }
    }
}

impl ModSource for Modrinth {
    async fn projects(&self, slug: &str) -> Result<Vec<String>, String> {
        let found = self.get(&format!("/project/{}", content::urlencode(slug))).await?;
        Ok(found
            .filter(|p| p["project_type"].as_str().is_none_or(|t| t == "mod"))
            .and_then(|p| p["id"].as_str().map(str::to_string))
            .into_iter()
            .collect())
    }

    async fn release(&self, version_id: &str) -> Result<Option<Release>, String> {
        let found = self.get(&format!("/version/{}", content::urlencode(version_id))).await?;
        Ok(found.as_ref().and_then(Release::parse))
    }

    async fn releases_of_jar(&self, jar: &JarPrint) -> Result<Vec<Release>, String> {
        let found = self.get(&format!("/version_file/{}?algorithm=sha1", content::urlencode(&jar.sha1))).await?;
        Ok(found.as_ref().and_then(Release::parse).into_iter().collect())
    }

    async fn releases(&self, project: &str, target: Option<&InstanceTarget>) -> Result<Vec<Release>, String> {
        let mut path = format!("/project/{}/version", content::urlencode(project));
        if let Some(t) = target {
            path.push_str(&format!(
                "?game_versions={}&loaders={}",
                content::json_list(&[t.game_version.as_str()]),
                content::json_list(&content::compatible_loaders(t.loader.as_deref()))
            ));
        }
        let list = self.get(&path).await?.unwrap_or_default();
        Ok(list.as_array().into_iter().flatten().filter_map(Release::parse).collect())
    }

    async fn same_author(&self, project: &str) -> Result<Vec<Named>, String> {
        let team = self.get(&format!("/project/{}/members", content::urlencode(project))).await?.unwrap_or_default();
        let people: Vec<&str> = team.as_array().into_iter().flatten().filter_map(|m| m["user"]["id"].as_str()).collect();
        let mut out = Vec::new();
        for person in people.into_iter().take(PEOPLE) {
            let list = self.get(&format!("/user/{}/projects", content::urlencode(person))).await?.unwrap_or_default();
            out.extend(list.as_array().into_iter().flatten().filter(|p| p["project_type"].as_str() == Some("mod")).filter_map(|p| {
                let names = [&p["slug"], &p["title"]].into_iter().filter_map(|v| v.as_str().map(str::to_string)).collect();
                Some(Named { project: p["id"].as_str()?.to_string(), names })
            }));
        }
        Ok(out)
    }

    async fn download(&self, release: &Release) -> Result<Vec<u8>, String> {
        content::fetch_verified(&self.client, &[release.url.clone()], &release.sha1).await
    }
}
