//! Export / import de modpacks (.json, .zip) et import .mrpack (Modrinth).

use super::{create, load, pack_dir, save, unique_name, Modpack, PackMod};
use crate::config::write_json;
use crate::error::{msg, Result};
use crate::fs::{download, safe_filename};
use crate::loaders::Loader;
use serde::Deserialize;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;

const MAX_ENTRY: u64 = 512 * 1024 * 1024;

pub fn export_json(name: &str, dest: &Path) -> Result<()> {
    write_json(dest, &load(name)?)
}

pub fn export_zip(name: &str, dest: &Path) -> Result<()> {
    let pack = load(name)?;
    let mut zip = zip::ZipWriter::new(std::fs::File::create(dest)?);
    let opts = zip::write::SimpleFileOptions::default();
    zip.start_file("modpack.json", opts)?;
    zip.write_all(&serde_json::to_vec_pretty(&pack)?)?;
    for e in std::fs::read_dir(pack_dir(name)?.join("mods"))?.flatten() {
        if e.path().is_file() {
            zip.start_file(format!("mods/{}", e.file_name().to_string_lossy()), opts)?;
            std::io::copy(&mut std::fs::File::open(e.path())?, &mut zip)?;
        }
    }
    zip.finish()?;
    Ok(())
}

fn is_jar(n: &str) -> bool {
    n.ends_with(".jar") || n.ends_with(".jar.disabled")
}

/// Extrait un fichier d'archive vers `dir` après avoir validé son nom (anti path traversal).
fn extract_flat(entry: &mut impl Read, dir: &Path, file: &str) -> Result<()> {
    let file = safe_filename(file)?;
    std::fs::create_dir_all(dir)?;
    std::io::copy(
        &mut entry.take(MAX_ENTRY),
        &mut std::fs::File::create(dir.join(file))?,
    )?;
    Ok(())
}

pub fn import_zip(src: &Path) -> Result<Modpack> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(src)?)?;
    let mut pack: Modpack = {
        let mut f = zip.by_name("modpack.json").map_err(|_| {
            msg("Archive sans modpack.json : ce n'est pas un export de l'application.")
        })?;
        let mut s = String::new();
        f.by_ref().take(5 * 1024 * 1024).read_to_string(&mut s)?;
        serde_json::from_str(&s)?
    };
    pack.name = unique_name(&pack.name)?;
    // Les noms de fichiers du modpack.json importé ne sont pas fiables.
    pack.mods.retain(|m| safe_filename(&m.filename).is_ok());
    let mods_dir = pack_dir(&pack.name)?.join("mods");
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        let mut comps = path
            .components()
            .map(|c| c.as_os_str().to_string_lossy().into_owned());
        if let (Some(d), Some(f), None) = (comps.next(), comps.next(), comps.next()) {
            if d == "mods" && is_jar(&f) {
                extract_flat(&mut entry, &mods_dir, &f)?;
            }
        }
    }
    save(&pack)?;
    Ok(pack)
}

#[derive(Deserialize)]
struct MrIndex {
    name: String,
    dependencies: HashMap<String, String>,
    files: Vec<MrFile>,
}
#[derive(Deserialize)]
struct MrFile {
    path: String,
    hashes: MrHashes,
    downloads: Vec<String>,
    env: Option<serde_json::Value>,
}
#[derive(Deserialize)]
struct MrHashes {
    sha1: Option<String>,
    sha512: Option<String>,
}

/// Importe un .mrpack : télécharge les mods listés (CDN Modrinth uniquement) et extrait les mods des overrides.
/// Renvoie le modpack et la liste des avertissements.
pub async fn import_mrpack(
    client: &reqwest::Client,
    src: &Path,
    emit: impl Fn(&str, u64, u64),
) -> Result<(Modpack, Vec<String>)> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(src)?)?;
    let index: MrIndex = {
        let mut f = zip
            .by_name("modrinth.index.json")
            .map_err(|_| msg("Fichier .mrpack invalide (modrinth.index.json absent)."))?;
        let mut s = String::new();
        f.by_ref().take(20 * 1024 * 1024).read_to_string(&mut s)?;
        serde_json::from_str(&s)?
    };
    let mc = index
        .dependencies
        .get("minecraft")
        .ok_or_else(|| msg("Version de Minecraft absente du .mrpack."))?;
    let (loader, lv) = [
        ("neoforge", Loader::Neoforge),
        ("forge", Loader::Forge),
        ("fabric-loader", Loader::Fabric),
        ("quilt-loader", Loader::Quilt),
    ]
    .iter()
    .find_map(|(k, l)| index.dependencies.get(*k).map(|v| (*l, v.clone())))
    .ok_or_else(|| msg("Ce modpack n'utilise aucun loader pris en charge."))?;
    let name = unique_name(&index.name)?;
    let mut pack = create(&name, mc, loader, Some(lv))?;
    let mods_dir = pack_dir(&name)?.join("mods");
    let mut warnings = vec![];

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(path) = entry.enclosed_name() else {
            continue;
        };
        let p = path.to_string_lossy().replace('\\', "/");
        let rel = p
            .strip_prefix("overrides/mods/")
            .or_else(|| p.strip_prefix("client-overrides/mods/"));
        if let Some(f) = rel.filter(|f| is_jar(f)) {
            extract_flat(&mut entry, &mods_dir, f)?;
            pack.mods.push(PackMod {
                source: "manual".into(),
                project_id: String::new(),
                name: f.trim_end_matches(".jar").into(),
                version_id: String::new(),
                version_number: String::new(),
                filename: f.into(),
                sha1: None,
            });
        }
    }
    for f in index.files.iter().filter(|f| f.path.starts_with("mods/")) {
        if f.env.as_ref().is_some_and(|e| e["client"] == "unsupported") {
            continue;
        }
        let Ok(file) = safe_filename(&f.path["mods/".len()..]).map(String::from) else {
            warnings.push(format!("{} : nom de fichier refusé, ignoré.", f.path));
            continue;
        };
        let Some(url) = f.downloads.iter().find(|u| download::is_allowed_url(u)) else {
            warnings.push(format!(
                "{file} : aucune adresse de téléchargement autorisée, ignoré."
            ));
            continue;
        };
        let res = download::download(
            client,
            url,
            &mods_dir.join(&file),
            f.hashes.sha1.as_deref(),
            f.hashes.sha512.as_deref(),
            |d, t| emit(&file, d, t),
        )
        .await;
        match res {
            Ok(()) => pack.mods.push(PackMod {
                source: "mrpack".into(),
                project_id: String::new(),
                name: file.trim_end_matches(".jar").into(),
                version_id: String::new(),
                version_number: String::new(),
                filename: file.clone(),
                sha1: f.hashes.sha1.clone(),
            }),
            Err(e) => warnings.push(format!("{file} : {e}")),
        }
    }
    save(&pack)?;
    Ok((pack, warnings))
}
