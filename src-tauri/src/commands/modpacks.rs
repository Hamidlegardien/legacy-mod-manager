use super::settings::is_minecraft_running;
use super::{progress_emitter, AppState};
use crate::config::Settings;
use crate::error::{msg, Result};
use crate::fs::safe_filename;
use crate::loaders::{self, Loader};
use crate::modpacks::apply::{self, ActiveState, PlayTarget};
use crate::modpacks::{self, archive, Modpack, PackMod, ResolvedTarget};
use crate::sources::{self, SourceId};
use serde::Serialize;
use std::path::Path;
use tauri::{AppHandle, State};

#[tauri::command]
pub fn list_modpacks() -> Result<Vec<Modpack>> {
    modpacks::list()
}

#[tauri::command]
pub fn create_modpack(
    name: String,
    mc_version: String,
    loader: Loader,
    loader_version: Option<String>,
) -> Result<Modpack> {
    modpacks::create(&name, &mc_version, loader, loader_version)
}

#[tauri::command]
pub fn rename_modpack(old: String, new: String) -> Result<()> {
    if apply::active()?.is_some_and(|a| a.modpack == old) {
        return Err(msg(
            "Ce modpack est en cours d'utilisation : restaure d'abord tes mods d'origine.",
        ));
    }
    modpacks::rename(&old, &new)
}

#[tauri::command]
pub fn duplicate_modpack(name: String, new_name: String) -> Result<()> {
    modpacks::duplicate(&name, &new_name)
}

#[tauri::command]
pub fn delete_modpack(name: String) -> Result<()> {
    if apply::active()?.is_some_and(|a| a.modpack == name) {
        return Err(msg(
            "Ce modpack est en cours d'utilisation : restaure d'abord tes mods d'origine.",
        ));
    }
    modpacks::delete(&name)
}

#[tauri::command]
pub fn get_play_target(name: String) -> Result<PlayTarget> {
    let s = Settings::load();
    let installed = loaders::list_installed(&s.mc_dir()?);
    apply::play_target(&s, &modpacks::load(&name)?, &installed)
}

fn ensure_not_running() -> Result<()> {
    if is_minecraft_running(&Settings::load().mc_dir()?) {
        return Err(msg(
            "Minecraft semble lancé. Ferme le jeu (et Legacy Launcher) puis réessaie.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn play_modpack(name: String, target_dir: String) -> Result<ActiveState> {
    tokio::task::spawn_blocking(move || {
        ensure_not_running()?;
        apply::apply(&name, &target_dir)
    })
    .await
    .map_err(|e| msg(e.to_string()))?
}

#[tauri::command]
pub fn get_active_modpack() -> Result<Option<ActiveState>> {
    apply::active()
}

#[tauri::command]
pub async fn restore_original_mods() -> Result<Option<String>> {
    tokio::task::spawn_blocking(|| {
        ensure_not_running()?;
        apply::restore()
    })
    .await
    .map_err(|e| msg(e.to_string()))?
}

/// `format` : « zip » (avec les .jar) ou « json » (métadonnées seules).
#[tauri::command]
pub fn export_modpack(name: String, path: String, format: String) -> Result<()> {
    let p = Path::new(&path);
    match format.as_str() {
        "zip" => archive::export_zip(&name, p),
        "json" => archive::export_json(&name, p),
        _ => Err(msg("Format d'export inconnu.")),
    }
}

#[derive(Serialize)]
pub struct ImportResult {
    pub modpack: Modpack,
    pub warnings: Vec<String>,
}

#[tauri::command]
pub async fn import_modpack(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<ImportResult> {
    let p = Path::new(&path);
    let ext = p
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "zip" => Ok(ImportResult {
            modpack: archive::import_zip(p)?,
            warnings: vec![],
        }),
        "mrpack" => {
            let emit_app = app.clone();
            let (modpack, warnings) = archive::import_mrpack(&state.client, p, move |f, d, t| {
                progress_emitter(&emit_app, "import", f)(d, t)
            })
            .await?;
            Ok(ImportResult { modpack, warnings })
        }
        "json" => import_json(&app, &state.client, p).await,
        _ => Err(msg("Format non pris en charge (.zip, .json ou .mrpack).")),
    }
}

/// Un export .json ne contient pas les fichiers : on retélécharge chaque mod depuis sa source.
async fn import_json(
    app: &AppHandle,
    client: &reqwest::Client,
    path: &Path,
) -> Result<ImportResult> {
    let src: Modpack = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    let name = modpacks::unique_name(&src.name)?;
    let mut pack = modpacks::create(
        &name,
        &src.mc_version,
        src.loader,
        src.loader_version.clone(),
    )?;
    let target = ResolvedTarget {
        dir: modpacks::pack_dir(&name)?.join("mods"),
        modpack: Some(name),
    };
    let key = Settings::load().curseforge_key;
    let mut warnings = vec![];
    for m in &src.mods {
        let source_id = match m.source.as_str() {
            "modrinth" => SourceId::Modrinth,
            "curseforge" => SourceId::Curseforge,
            _ => {
                warnings.push(format!(
                    "{} : fichier local, non inclus dans un export .json.",
                    m.name
                ));
                continue;
            }
        };
        match fetch_mod(app, client, &key, source_id, m, &pack, &target).await {
            Ok(pm) => pack.mods.push(pm),
            Err(e) => warnings.push(format!("{} : {e}", m.name)),
        }
    }
    modpacks::save(&pack)?;
    Ok(ImportResult {
        modpack: pack,
        warnings,
    })
}

async fn fetch_mod(
    app: &AppHandle,
    client: &reqwest::Client,
    key: &str,
    source_id: SourceId,
    m: &PackMod,
    pack: &Modpack,
    target: &ResolvedTarget,
) -> Result<PackMod> {
    // L'identifiant vient d'un fichier importé : il finit dans l'adresse de l'API.
    let id_ok = !m.project_id.is_empty()
        && m.project_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
    if !id_ok {
        return Err(msg("identifiant de mod invalide"));
    }
    let versions = sources::source(client, source_id, key)
        .get_versions(&m.project_id, Some(&pack.mc_version), Some(pack.loader))
        .await?;
    let v = versions
        .iter()
        .find(|v| v.id == m.version_id)
        .or(versions.first())
        .ok_or_else(|| msg("aucune version compatible"))?;
    if v.manual_url.is_some() {
        return Err(msg("téléchargement manuel requis"));
    }
    let file = safe_filename(&v.file.filename)?.to_string();
    sources::download_version(
        client,
        v,
        &target.dir.join(&file),
        progress_emitter(app, "import", &file),
    )
    .await?;
    Ok(PackMod {
        filename: file,
        version_id: v.id.clone(),
        version_number: v.version_number.clone(),
        sha1: v.file.sha1.clone(),
        ..m.clone()
    })
}
