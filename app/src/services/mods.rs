use super::Progress;
use crate::config::Settings;
use crate::error::{msg, Result};
use crate::fs::mods_dir::{self, LocalMod};
use crate::fs::safe_filename;
use crate::loaders::Loader;
use crate::modpacks::{self, PackMod, Target};
use crate::sources::{self, ModHit, ModVersion, ResolvedDep, SearchQuery, SourceId};

pub async fn search_mods(
    client: &reqwest::Client,
    source: SourceId,
    query: SearchQuery,
) -> Result<Vec<ModHit>> {
    let s = Settings::load();
    sources::source(client, source, &s.curseforge_key)
        .search(&query)
        .await
}

pub async fn get_mod_versions(
    client: &reqwest::Client,
    source: SourceId,
    project_id: String,
    mc_version: Option<String>,
    loader: Option<Loader>,
) -> Result<Vec<ModVersion>> {
    let s = Settings::load();
    sources::source(client, source, &s.curseforge_key)
        .get_versions(&project_id, mc_version.as_deref(), loader)
        .await
}

pub async fn get_required_dependencies(
    client: &reqwest::Client,
    version: ModVersion,
    mc_version: Option<String>,
    loader: Option<Loader>,
) -> Result<Vec<ResolvedDep>> {
    let s = Settings::load();
    sources::source(client, version.source, &s.curseforge_key)
        .get_dependencies(&version, mc_version.as_deref(), loader)
        .await
}

/// Télécharge et installe un mod. Renvoie le nom du fichier.
pub async fn install_mod(
    progress: &Progress,
    client: &reqwest::Client,
    version: ModVersion,
    name: String,
    target: Target,
) -> Result<String> {
    let s = Settings::load();
    let t = modpacks::resolve_target(&s, &target)?;
    if version.file.url.is_none() {
        return Err(msg("Téléchargement manuel requis pour ce mod."));
    }
    let file = safe_filename(&version.file.filename)?.to_string();
    if !file.ends_with(".jar") {
        return Err(msg("Ce fichier n'est pas un .jar : installation refusée."));
    }
    let progress = progress.emitter(&version.id);
    sources::download_version(client, &version, &t.dir.join(&file), progress).await?;

    // Remplace l'ancienne version du même mod (installée par l'application) pour éviter les doublons.
    // safe_filename : un modpack importé peut contenir des noms piégés (« ..\..\ »).
    for old in modpacks::managed(&t)?.iter().filter(|m| {
        safe_filename(&m.filename).is_ok()
            && m.source == version.source.as_str()
            && m.project_id == version.project_id
            && m.filename != file
    }) {
        let _ = std::fs::remove_file(t.dir.join(&old.filename));
        let _ = std::fs::remove_file(t.dir.join(format!("{}.disabled", old.filename)));
    }
    modpacks::record(
        &t,
        PackMod {
            source: version.source.as_str().into(),
            project_id: version.project_id,
            name,
            version_id: version.id,
            version_number: version.version_number,
            filename: file.clone(),
            sha1: version.file.sha1,
        },
    )?;
    Ok(file)
}

pub async fn list_mods(target: Target) -> Result<Vec<LocalMod>> {
    let t = modpacks::resolve_target(&Settings::load(), &target)?;
    tokio::task::spawn_blocking(move || mods_dir::list(&t.dir, &modpacks::managed(&t)?))
        .await
        .map_err(|e| msg(e.to_string()))?
}

pub fn toggle_mod(target: Target, file_name: String, enabled: bool) -> Result<String> {
    let t = modpacks::resolve_target(&Settings::load(), &target)?;
    mods_dir::set_enabled(&t.dir, &file_name, enabled)
}

pub fn delete_mod(target: Target, file_name: String) -> Result<()> {
    let t = modpacks::resolve_target(&Settings::load(), &target)?;
    mods_dir::remove(&t.dir, &file_name)?;
    modpacks::forget(&t, &file_name)
}
