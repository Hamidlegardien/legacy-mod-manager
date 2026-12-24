//! API officielle CurseForge (clé `x-api-key` fournie par l'utilisateur, jamais dans le code).
//! On ne contourne jamais `allowModDistribution = false` ni un `downloadUrl` vide :
//! la version est alors marquée « téléchargement manuel requis » (`manual_url`).

use super::*;
use serde::de::DeserializeOwned;

const API: &str = "https://api.curseforge.com/v1";
const GAME_MINECRAFT: &str = "432";
const CLASS_MODS: &str = "6";
const REL_REQUIRED: u8 = 3;

pub struct CurseForge {
    client: reqwest::Client,
    key: String,
}

#[derive(Deserialize)]
struct Data<T> {
    data: T,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Mod {
    id: u64,
    name: String,
    slug: String,
    #[serde(default)]
    summary: String,
    #[serde(default)]
    download_count: f64,
    logo: Option<Logo>,
    #[serde(default)]
    authors: Vec<Author>,
    links: Option<Links>,
    #[serde(default)]
    latest_files_indexes: Vec<FileIndex>,
    allow_mod_distribution: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Logo {
    thumbnail_url: Option<String>,
}
#[derive(Deserialize)]
struct Author {
    name: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Links {
    website_url: Option<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FileIndex {
    mod_loader: Option<u32>,
}

#[derive(Deserialize)]
struct Hash {
    value: String,
    algo: u8,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfDep {
    mod_id: u64,
    relation_type: u8,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CfFile {
    id: u64,
    display_name: String,
    file_name: String,
    release_type: u8,
    file_date: String,
    #[serde(default)]
    file_length: u64,
    download_url: Option<String>,
    #[serde(default)]
    hashes: Vec<Hash>,
    #[serde(default)]
    dependencies: Vec<CfDep>,
    #[serde(default)]
    game_versions: Vec<String>,
}

fn loader_name(t: u32) -> Option<&'static str> {
    match t {
        1 => Some("forge"),
        4 => Some("fabric"),
        5 => Some("quilt"),
        6 => Some("neoforge"),
        _ => None,
    }
}

impl Mod {
    fn website(&self) -> String {
        self.links
            .as_ref()
            .and_then(|l| l.website_url.clone())
            .unwrap_or_else(|| {
                format!("https://www.curseforge.com/minecraft/mc-mods/{}", self.slug)
            })
    }

    fn into_hit(self) -> ModHit {
        let mut loaders: Vec<String> = self
            .latest_files_indexes
            .iter()
            .filter_map(|i| loader_name(i.mod_loader?).map(String::from))
            .collect();
        loaders.sort();
        loaders.dedup();
        ModHit {
            source: SourceId::Curseforge,
            page_url: self.website(),
            loaders,
            id: self.id.to_string(),
            author: self
                .authors
                .first()
                .map(|a| a.name.clone())
                .unwrap_or_default(),
            description: self.summary,
            downloads: self.download_count as u64,
            icon_url: self.logo.and_then(|l| l.thumbnail_url),
            name: self.name,
        }
    }
}

impl CurseForge {
    pub fn new(client: reqwest::Client, key: String) -> Self {
        Self { client, key }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        if self.key.is_empty() {
            return Err(msg("CurseForge est désactivé : ajoute ta clé API dans Réglages (voir le README pour l'obtenir)."));
        }
        let resp = self
            .client
            .get(format!("{API}{path}"))
            .header("x-api-key", &self.key)
            .query(query)
            .send()
            .await?;
        Ok(resp.error_for_status()?.json().await?)
    }
}

#[async_trait]
impl ModSource for CurseForge {
    async fn search(&self, q: &SearchQuery) -> Result<Vec<ModHit>> {
        let mut query = vec![
            ("gameId", GAME_MINECRAFT.to_string()),
            ("classId", CLASS_MODS.to_string()),
            ("searchFilter", q.query.clone()),
            ("sortField", "2".into()), // popularité
            ("sortOrder", "desc".into()),
            ("pageSize", "20".into()),
            ("index", q.offset.to_string()),
        ];
        if let Some(mc) = q.mc_version.as_deref().filter(|s| !s.is_empty()) {
            query.push(("gameVersion", mc.to_string()));
        }
        if let Some(l) = q.loader {
            query.push(("modLoaderType", l.curseforge_type().to_string()));
        }
        let r: Data<Vec<Mod>> = self.get("/mods/search", &query).await?;
        Ok(r.data.into_iter().map(Mod::into_hit).collect())
    }

    async fn get_project(&self, id: &str) -> Result<ModHit> {
        let r: Data<Mod> = self.get(&format!("/mods/{id}"), &[]).await?;
        Ok(r.data.into_hit())
    }

    async fn get_versions(
        &self,
        project_id: &str,
        mc: Option<&str>,
        loader: Option<Loader>,
    ) -> Result<Vec<ModVersion>> {
        let mut query = vec![("pageSize", "50".to_string())];
        if let Some(mc) = mc.filter(|s| !s.is_empty()) {
            query.push(("gameVersion", mc.to_string()));
        }
        if let Some(l) = loader {
            query.push(("modLoaderType", l.curseforge_type().to_string()));
        }
        let project: Data<Mod> = self.get(&format!("/mods/{project_id}"), &[]).await?;
        let (website, allowed) = (
            project.data.website(),
            project.data.allow_mod_distribution != Some(false),
        );
        let files: Data<Vec<CfFile>> = self
            .get(&format!("/mods/{project_id}/files"), &query)
            .await?;
        let mut out: Vec<ModVersion> = files
            .data
            .into_iter()
            .map(|f| {
                let url = f.download_url.filter(|_| allowed);
                let hash = |algo| {
                    f.hashes
                        .iter()
                        .find(|h| h.algo == algo)
                        .map(|h| h.value.clone())
                };
                ModVersion {
                    source: SourceId::Curseforge,
                    project_id: project_id.to_string(),
                    id: f.id.to_string(),
                    manual_url: url.is_none().then(|| format!("{website}/files/{}", f.id)),
                    name: f.display_name.clone(),
                    version_number: f.display_name,
                    channel: match f.release_type {
                        1 => "release",
                        2 => "beta",
                        _ => "alpha",
                    }
                    .into(),
                    mc_versions: f
                        .game_versions
                        .iter()
                        .filter(|v| v.starts_with(|c: char| c.is_ascii_digit()))
                        .cloned()
                        .collect(),
                    loaders: known_loaders(f.game_versions.iter().map(String::as_str)),
                    date: f.file_date,
                    file: ModFile {
                        filename: f.file_name,
                        url,
                        size: f.file_length,
                        sha1: hash(1),
                        sha512: None,
                    },
                    dependencies: f
                        .dependencies
                        .iter()
                        .map(|d| Dependency {
                            project_id: d.mod_id.to_string(),
                            required: d.relation_type == REL_REQUIRED,
                        })
                        .collect(),
                }
            })
            .collect();
        out.sort_by(|a, b| b.date.cmp(&a.date));
        Ok(out)
    }
}
