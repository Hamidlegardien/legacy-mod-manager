pub mod apply;
pub mod archive;

use crate::config::{app_dir, read_json, write_json, Settings};
use crate::error::{msg, Result};
use crate::fs::{copy_dir, now_secs};
use crate::loaders::Loader;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Un mod installé par l'application (modpack ou dossier mods direct).
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct PackMod {
    /// « modrinth », « curseforge », « mrpack » ou « manual ».
    pub source: String,
    pub project_id: String,
    pub name: String,
    pub version_id: String,
    pub version_number: String,
    pub filename: String,
    pub sha1: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Modpack {
    pub name: String,
    pub mc_version: String,
    pub loader: Loader,
    pub loader_version: Option<String>,
    pub created: u64,
    pub mods: Vec<PackMod>,
}

/// Où va un mod : le dossier mods du launcher, ou un modpack.
#[derive(Deserialize, Clone, Debug)]
pub struct Target {
    pub kind: String,
    pub modpack: Option<String>,
}

pub struct ResolvedTarget {
    pub dir: PathBuf,
    pub modpack: Option<String>,
}

pub fn packs_dir() -> Result<PathBuf> {
    Ok(app_dir()?.join("modpacks"))
}

pub fn valid_name(name: &str) -> Result<String> {
    let n = name.trim();
    let bad = n.is_empty()
        || n.len() > 64
        || n == "."
        || n == ".."
        || n.ends_with('.')
        || n.contains(['/', '\\', ':', '*', '?', '"', '<', '>', '|', '\0']);
    if bad {
        return Err(msg(
            "Nom de modpack invalide (évite / \\ : * ? \" < > | et les noms vides).",
        ));
    }
    Ok(n.to_string())
}

pub fn pack_dir(name: &str) -> Result<PathBuf> {
    Ok(packs_dir()?.join(valid_name(name)?))
}

pub fn load(name: &str) -> Result<Modpack> {
    read_json(&pack_dir(name)?.join("modpack.json"))?
        .ok_or_else(|| msg(format!("Modpack « {name} » introuvable.")))
}

pub fn save(pack: &Modpack) -> Result<()> {
    let dir = pack_dir(&pack.name)?;
    std::fs::create_dir_all(dir.join("mods"))?;
    write_json(&dir.join("modpack.json"), pack)
}

pub fn list() -> Result<Vec<Modpack>> {
    let Ok(rd) = std::fs::read_dir(packs_dir()?) else {
        return Ok(vec![]);
    };
    let mut out: Vec<Modpack> = rd
        .flatten()
        .filter_map(|e| read_json(&e.path().join("modpack.json")).ok().flatten())
        .collect();
    out.sort_by_key(|p| p.name.to_lowercase());
    Ok(out)
}

pub fn create(
    name: &str,
    mc: &str,
    loader: Loader,
    loader_version: Option<String>,
) -> Result<Modpack> {
    let name = valid_name(name)?;
    if pack_dir(&name)?.exists() {
        return Err(msg(format!("Un modpack « {name} » existe déjà.")));
    }
    if mc.trim().is_empty() {
        return Err(msg("Choisis une version de Minecraft."));
    }
    let pack = Modpack {
        name,
        mc_version: mc.trim().into(),
        loader,
        loader_version: loader_version.filter(|v| !v.trim().is_empty()),
        created: now_secs(),
        mods: vec![],
    };
    save(&pack)?;
    Ok(pack)
}

pub fn rename(old: &str, new: &str) -> Result<()> {
    let mut pack = load(old)?;
    let new = valid_name(new)?;
    let dest = pack_dir(&new)?;
    if dest.exists() {
        return Err(msg(format!("Un modpack « {new} » existe déjà.")));
    }
    std::fs::rename(pack_dir(old)?, &dest)?;
    pack.name = new;
    save(&pack)
}

pub fn duplicate(src: &str, dst: &str) -> Result<()> {
    let mut pack = load(src)?;
    let dest = pack_dir(dst)?;
    if dest.exists() {
        return Err(msg(format!("Un modpack « {} » existe déjà.", dst.trim())));
    }
    copy_dir(&pack_dir(src)?, &dest)?;
    pack.name = valid_name(dst)?;
    pack.created = now_secs();
    save(&pack)
}

pub fn delete(name: &str) -> Result<()> {
    let dir = pack_dir(name)?;
    if !dir.join("modpack.json").is_file() {
        return Err(msg("Ce dossier n'est pas un modpack de l'application."));
    }
    std::fs::remove_dir_all(dir)?;
    Ok(())
}

/// Premier nom libre « base », « base (2) », …
pub fn unique_name(base: &str) -> Result<String> {
    let base = valid_name(base)?;
    let mut n = base.clone();
    let mut i = 2;
    while pack_dir(&n)?.exists() {
        n = format!("{base} ({i})");
        i += 1;
    }
    Ok(n)
}

// --- Suivi des mods installés par l'application -----------------------------

fn manual_path() -> Result<PathBuf> {
    Ok(app_dir()?.join("manual.json"))
}

pub fn resolve_target(settings: &Settings, t: &Target) -> Result<ResolvedTarget> {
    if t.kind == "modpack" {
        let name = t
            .modpack
            .clone()
            .ok_or_else(|| msg("Aucun modpack choisi."))?;
        Ok(ResolvedTarget {
            dir: pack_dir(&name)?.join("mods"),
            modpack: Some(name),
        })
    } else {
        Ok(ResolvedTarget {
            dir: settings.mods_dir()?,
            modpack: None,
        })
    }
}

pub fn managed(t: &ResolvedTarget) -> Result<Vec<PackMod>> {
    match &t.modpack {
        Some(n) => Ok(load(n)?.mods),
        None => Ok(read_json(&manual_path()?)?.unwrap_or_default()),
    }
}

pub fn record(t: &ResolvedTarget, m: PackMod) -> Result<()> {
    let mut mods = managed(t)?;
    mods.retain(|x| {
        x.filename != m.filename
            && !(x.project_id == m.project_id && x.source == m.source && m.source != "manual")
    });
    mods.push(m);
    store(t, mods)
}

pub fn forget(t: &ResolvedTarget, filename: &str) -> Result<()> {
    let mut mods = managed(t)?;
    mods.retain(|x| x.filename != filename.trim_end_matches(".disabled"));
    store(t, mods)
}

fn store(t: &ResolvedTarget, mods: Vec<PackMod>) -> Result<()> {
    match &t.modpack {
        Some(n) => {
            let mut p = load(n)?;
            p.mods = mods;
            save(&p)
        }
        None => write_json(&manual_path()?, &mods),
    }
}

#[cfg(test)]
mod tests {
    use super::valid_name;

    #[test]
    fn pack_names() {
        assert!(valid_name("Modpack 1").is_ok());
        for bad in ["", "  ", "..", "a/b", "a:b", "x."] {
            assert!(valid_name(bad).is_err(), "{bad}");
        }
    }
}
