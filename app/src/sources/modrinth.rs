//! API publique Modrinth v2 (pas de clé). User-Agent défini dans `build_client`.

use super::*;
use serde::de::DeserializeOwned;
use std::time::Duration;

const API: &str = "https://api.modrinth.com/v2";

pub struct Modrinth {
    client: reqwest::Client,
}

#[derive(Deserialize)]
struct Hit {
    project_id: String,
    slug: String,
    title: String,
    #[serde(default)]
    author: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    downloads: u64,
    icon_url: Option<String>,
    #[serde(default)]
    categories: Vec<String>,
}

#[derive(Deserialize)]
struct SearchResp {
    hits: Vec<Hit>,
}

#[derive(Deserialize)]
struct Project {
    id: String,
    slug: String,
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    downloads: u64,
    icon_url: Option<String>,
    #[serde(default)]
    loaders: Vec<String>,
}

#[derive(Deserialize)]
struct Hashes {
    sha1: Option<String>,
    sha512: Option<String>,
}

#[derive(Deserialize)]
struct File {
    hashes: Hashes,
    url: String,
    filename: String,
    #[serde(default)]
    primary: bool,
    #[serde(default)]
    size: u64,
}

#[derive(Deserialize)]
struct Dep {
    project_id: Option<String>,
    dependency_type: String,
}

#[derive(Deserialize)]
struct Ver {
    id: String,
    project_id: String,
    name: String,
    version_number: String,
    version_type: String,
    date_published: String,
    game_versions: Vec<String>,
    loaders: Vec<String>,
    files: Vec<File>,
    #[serde(default)]
    dependencies: Vec<Dep>,
}

impl Ver {
    fn into_version(self) -> Option<ModVersion> {
        let idx = self.files.iter().position(|f| f.primary).unwrap_or(0);
        let f = self.files.into_iter().nth(idx)?;
        Some(ModVersion {
            source: SourceId::Modrinth,
            project_id: self.project_id,
            id: self.id,
            name: self.name,
            version_number: self.version_number,
            channel: self.version_type,
            mc_versions: self.game_versions,
            loaders: self.loaders,
            date: self.date_published,
            file: ModFile {
                filename: f.filename,
                url: Some(f.url),
                size: f.size,
                sha1: f.hashes.sha1,
                sha512: f.hashes.sha512,
            },
            dependencies: self
                .dependencies
                .into_iter()
                .filter_map(|d| {
                    Some(Dependency {
                        project_id: d.project_id?,
                        required: d.dependency_type == "required",
                    })
                })
                .collect(),
            manual_url: None,
        })
    }
}

impl Modrinth {
    pub fn new(client: reqwest::Client) -> Self {
        Self { client }
    }

    async fn get<T: DeserializeOwned>(&self, path: &str, query: &[(&str, String)]) -> Result<T> {
        for attempt in 0..2 {
            let resp = self
                .client
                .get(format!("{API}{path}"))
                .query(query)
                .send()
                .await?;
            if resp.status().as_u16() == 429 && attempt == 0 {
                let wait = resp
                    .headers()
                    .get("retry-after")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.parse::<u64>().ok())
                    .unwrap_or(2)
                    .min(10);
                tokio::time::sleep(Duration::from_secs(wait)).await;
                continue;
            }
            return Ok(resp.error_for_status()?.json().await?);
        }
        Err(msg(
            "Modrinth limite le nombre de requêtes, réessaie dans un instant.",
        ))
    }

    /// Retrouve la version Modrinth d'un fichier à partir de son sha1 (None si inconnu).
    pub async fn identify(&self, sha1: &str) -> Result<Option<ModVersion>> {
        let resp = self
            .client
            .get(format!("{API}/version_file/{sha1}"))
            .query(&[("algorithm", "sha1")])
            .send()
            .await?;
        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        let v: Ver = resp.error_for_status()?.json().await?;
        Ok(v.into_version())
    }
}

fn page_url(slug: &str) -> String {
    format!("https://modrinth.com/mod/{slug}")
}

#[async_trait]
impl ModSource for Modrinth {
    async fn search(&self, q: &SearchQuery) -> Result<Vec<ModHit>> {
        let mut facets = vec![vec!["project_type:mod".to_string()]];
        if let Some(mc) = q.mc_version.as_deref().filter(|s| !s.is_empty()) {
            facets.push(vec![format!("versions:{mc}")]);
        }
        if let Some(l) = q.loader {
            facets.push(vec![format!("categories:{}", l.id())]);
        }
        let index = if q.query.trim().is_empty() {
            "downloads"
        } else {
            "relevance"
        };
        let r: SearchResp = self
            .get(
                "/search",
                &[
                    ("query", q.query.clone()),
                    ("facets", serde_json::to_string(&facets)?),
                    ("limit", "20".into()),
                    ("offset", q.offset.to_string()),
                    ("index", index.into()),
                ],
            )
            .await?;
        Ok(r.hits
            .into_iter()
            .map(|h| ModHit {
                source: SourceId::Modrinth,
                page_url: page_url(&h.slug),
                loaders: known_loaders(h.categories.iter().map(String::as_str)),
                id: h.project_id,
                name: h.title,
                author: h.author,
                description: h.description,
                downloads: h.downloads,
                icon_url: h.icon_url,
            })
            .collect())
    }

    async fn get_project(&self, id: &str) -> Result<ModHit> {
        let p: Project = self.get(&format!("/project/{id}"), &[]).await?;
        Ok(ModHit {
            source: SourceId::Modrinth,
            page_url: page_url(&p.slug),
            loaders: known_loaders(p.loaders.iter().map(String::as_str)),
            id: p.id,
            name: p.title,
            author: String::new(),
            description: p.description,
            downloads: p.downloads,
            icon_url: p.icon_url,
        })
    }

    async fn get_versions(
        &self,
        project_id: &str,
        mc: Option<&str>,
        loader: Option<Loader>,
    ) -> Result<Vec<ModVersion>> {
        let mut query = vec![];
        if let Some(l) = loader {
            query.push(("loaders", serde_json::to_string(&[l.id()])?));
        }
        if let Some(mc) = mc.filter(|s| !s.is_empty()) {
            query.push(("game_versions", serde_json::to_string(&[mc])?));
        }
        let vers: Vec<Ver> = self
            .get(&format!("/project/{project_id}/version"), &query)
            .await?;
        Ok(vers.into_iter().filter_map(Ver::into_version).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test réseau (lancer avec `cargo test -- --ignored`).
    #[tokio::test]
    #[ignore]
    async fn live_search_versions_and_dependencies() {
        let m = Modrinth::new(build_client());
        let q = SearchQuery {
            query: "sodium".into(),
            mc_version: Some("1.20.1".into()),
            loader: Some(Loader::Fabric),
            offset: 0,
        };
        let hits = m.search(&q).await.expect("search");
        assert!(!hits.is_empty());
        let sodium = hits
            .iter()
            .find(|h| h.name.to_lowercase().contains("sodium"))
            .expect("sodium");
        let vers = m
            .get_versions(&sodium.id, Some("1.20.1"), Some(Loader::Fabric))
            .await
            .expect("versions");
        assert!(vers[0]
            .file
            .url
            .as_deref()
            .is_some_and(download::is_allowed_url));
        let deps = m
            .get_dependencies(&vers[0], Some("1.20.1"), Some(Loader::Fabric))
            .await
            .expect("deps");
        println!(
            "{} -> {} deps, file {}",
            sodium.name,
            deps.len(),
            vers[0].file.filename
        );
    }
}
