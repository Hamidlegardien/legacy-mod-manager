//! Ajout manuel de fichiers .jar (glisser-déposer).

use super::AppState;
use crate::config::Settings;
use crate::error::{msg, Result};
use crate::fs::jar::{self, JarInfo};
use crate::fs::safe_filename;
use crate::modpacks::{self, PackMod, Target};
use crate::sources::modrinth::Modrinth;
use serde::Serialize;
use std::path::Path;
use tauri::State;

#[derive(Serialize)]
pub struct JarReport {
    pub path: String,
    pub file_name: String,
    pub size: u64,
    pub info: Option<JarInfo>,
    pub error: Option<String>,
}

fn is_jar(p: &Path) -> bool {
    p.extension().is_some_and(|e| e.eq_ignore_ascii_case("jar"))
}

#[tauri::command]
pub async fn inspect_jars(paths: Vec<String>) -> Result<Vec<JarReport>> {
    tokio::task::spawn_blocking(move || {
        paths
            .into_iter()
            .map(|path| {
                let p = Path::new(&path);
                let file_name = p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                let size = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                let (info, error) = if !is_jar(p) {
                    (None, Some("Ce n'est pas un fichier .jar.".to_string()))
                } else {
                    match jar::inspect(p) {
                        Ok(i) => (Some(i), None),
                        Err(e) => (None, Some(e.to_string())),
                    }
                };
                JarReport {
                    path,
                    file_name,
                    size,
                    info,
                    error,
                }
            })
            .collect()
    })
    .await
    .map_err(|e| msg(e.to_string()))
}

#[derive(Serialize)]
pub struct Identified {
    pub project_id: String,
    pub version_number: String,
}

/// Bonus : retrouve un mod sur Modrinth grâce à l'empreinte sha1 du fichier.
#[tauri::command]
pub async fn identify_jar(state: State<'_, AppState>, path: String) -> Result<Option<Identified>> {
    let p = path.clone();
    let sha1 = tokio::task::spawn_blocking(move || jar::sha1_of(Path::new(&p)))
        .await
        .map_err(|e| msg(e.to_string()))??;
    Ok(Modrinth::new(state.client.clone())
        .identify(&sha1)
        .await?
        .map(|v| Identified {
            project_id: v.project_id,
            version_number: v.version_number,
        }))
}

/// Copie les .jar choisis vers la destination. Ne remplace jamais un fichier existant.
#[tauri::command]
pub async fn add_local_jars(paths: Vec<String>, target: Target) -> Result<Vec<String>> {
    let t = modpacks::resolve_target(&Settings::load(), &target)?;
    tokio::task::spawn_blocking(move || {
        std::fs::create_dir_all(&t.dir)?;
        let mut done = vec![];
        for path in paths {
            let p = Path::new(&path);
            if !is_jar(p) || !p.is_file() {
                return Err(msg(format!("« {path} » n'est pas un fichier .jar.")));
            }
            let name = safe_filename(
                &p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            )?
            .to_string();
            let dest = t.dir.join(&name);
            if dest.exists() || t.dir.join(format!("{name}.disabled")).exists() {
                return Err(msg(format!("« {name} » existe déjà à cette destination.")));
            }
            std::fs::copy(p, &dest)?;
            let info = jar::inspect(&dest).unwrap_or_default();
            modpacks::record(
                &t,
                PackMod {
                    source: "manual".into(),
                    project_id: info.mod_id.clone().unwrap_or_else(|| name.clone()),
                    name: info
                        .name
                        .unwrap_or_else(|| name.trim_end_matches(".jar").to_string()),
                    version_id: String::new(),
                    version_number: info.version.unwrap_or_default(),
                    filename: name.clone(),
                    sha1: jar::sha1_of(&dest).ok(),
                },
            )?;
            done.push(name);
        }
        Ok(done)
    })
    .await
    .map_err(|e| msg(e.to_string()))?
}
