//! Sources de mods. Pour en ajouter une : implémenter `ModSource` et l'ajouter à `source()`.

pub mod curseforge;
pub mod modrinth;

use crate::error::{msg, Result};
use crate::fs::download;
use crate::loaders::Loader;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;

pub const USER_AGENT: &str = concat!(
    "legacy-mod-manager/",
    env!("CARGO_PKG_VERSION"),
    " (github.com/Hamidlegardien/legacy-mod-manager)"
);

pub fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(300))
        .build()
        .unwrap_or_default()
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SourceId {
    Modrinth,
    Curseforge,
}

impl SourceId {
    pub fn as_str(self) -> &'static str {
        match self {
            SourceId::Modrinth => "modrinth",
            SourceId::Curseforge => "curseforge",
        }
    }
}

#[derive(Deserialize, Debug)]
pub struct SearchQuery {
    pub query: String,
    pub mc_version: Option<String>,
    pub loader: Option<Loader>,
    pub offset: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModHit {
    pub source: SourceId,
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    /// Loaders connus ; vide = information indisponible.
    pub loaders: Vec<String>,
    pub page_url: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModFile {
    pub filename: String,
    /// `None` : l'auteur interdit le téléchargement par un outil tiers.
    pub url: Option<String>,
    pub size: u64,
    pub sha1: Option<String>,
    pub sha512: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Dependency {
    pub project_id: String,
    pub required: bool,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ModVersion {
    pub source: SourceId,
    pub project_id: String,
    pub id: String,
    pub name: String,
    pub version_number: String,
    /// « release », « beta » ou « alpha ».
    pub channel: String,
    pub mc_versions: Vec<String>,
    pub loaders: Vec<String>,
    pub date: String,
    pub file: ModFile,
    pub dependencies: Vec<Dependency>,
    /// Page à ouvrir quand un téléchargement manuel est requis.
    pub manual_url: Option<String>,
}

#[derive(Serialize)]
pub struct ResolvedDep {
    pub project: ModHit,
    pub version: Option<ModVersion>,
}

#[async_trait]
pub trait ModSource: Send + Sync {
    async fn search(&self, q: &SearchQuery) -> Result<Vec<ModHit>>;
    async fn get_project(&self, id: &str) -> Result<ModHit>;
    /// Versions compatibles, la plus récente en premier.
    async fn get_versions(
        &self,
        project_id: &str,
        mc: Option<&str>,
        loader: Option<Loader>,
    ) -> Result<Vec<ModVersion>>;

    /// Dépendances obligatoires (et leurs propres dépendances, sur 3 niveaux au plus).
    async fn get_dependencies(
        &self,
        v: &ModVersion,
        mc: Option<&str>,
        loader: Option<Loader>,
    ) -> Result<Vec<ResolvedDep>> {
        let mut seen: HashSet<String> = HashSet::from([v.project_id.clone()]);
        let mut queue: Vec<(String, u8)> = vec![];
        let mut out = vec![];
        for d in v.dependencies.iter().filter(|d| d.required) {
            queue.push((d.project_id.clone(), 1));
        }
        while let Some((pid, depth)) = queue.pop() {
            if !seen.insert(pid.clone()) {
                continue;
            }
            let project = self.get_project(&pid).await?;
            let versions = self
                .get_versions(&pid, mc, loader)
                .await
                .unwrap_or_default();
            let version = versions
                .iter()
                .find(|x| x.channel == "release")
                .or(versions.first())
                .cloned();
            if let (Some(ver), true) = (&version, depth < 3) {
                for d in ver.dependencies.iter().filter(|d| d.required) {
                    queue.push((d.project_id.clone(), depth + 1));
                }
            }
            out.push(ResolvedDep { project, version });
        }
        Ok(out)
    }
}

pub fn source(client: &reqwest::Client, id: SourceId, curseforge_key: &str) -> Box<dyn ModSource> {
    match id {
        SourceId::Modrinth => Box::new(modrinth::Modrinth::new(client.clone())),
        SourceId::Curseforge => Box::new(curseforge::CurseForge::new(
            client.clone(),
            curseforge_key.trim().to_string(),
        )),
    }
}

/// Télécharge le fichier d'une version vers `dest`, hash vérifié.
pub async fn download_version(
    client: &reqwest::Client,
    v: &ModVersion,
    dest: &Path,
    on_progress: impl FnMut(u64, u64),
) -> Result<()> {
    let url = v
        .file
        .url
        .as_deref()
        .ok_or_else(|| msg("Téléchargement manuel requis pour ce mod."))?;
    download::download(
        client,
        url,
        dest,
        v.file.sha1.as_deref(),
        v.file.sha512.as_deref(),
        on_progress,
    )
    .await
}

pub fn known_loaders<'a>(it: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    it.into_iter()
        .filter_map(|s| Loader::parse(s).map(|l| l.id().to_string()))
        .collect()
}
