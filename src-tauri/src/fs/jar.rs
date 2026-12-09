use crate::error::Result;
use serde::Serialize;
use sha1::Digest;
use std::io::Read;
use std::path::Path;

/// Métadonnées lues dans un .jar de mod.
#[derive(Serialize, Clone, Debug, Default)]
pub struct JarInfo {
    pub name: Option<String>,
    pub version: Option<String>,
    pub mod_id: Option<String>,
    /// Loaders détectés (un jar « multi-loader » peut en avoir plusieurs).
    pub loaders: Vec<String>,
    /// Vrai si seul `mods.toml` a été trouvé : Forge ou NeoForge (ancienne génération).
    pub forge_or_neoforge: bool,
}

fn read_entry(zip: &mut zip::ZipArchive<std::fs::File>, name: &str) -> Option<String> {
    let mut f = zip.by_name(name).ok()?;
    let mut s = String::new();
    // Limite de lecture : un fichier de métadonnées ne dépasse jamais 2 Mo.
    f.by_ref()
        .take(2 * 1024 * 1024)
        .read_to_string(&mut s)
        .ok()?;
    Some(s)
}

fn clean(v: Option<&str>) -> Option<String> {
    v.filter(|s| !s.is_empty() && !s.contains("${"))
        .map(String::from)
}

pub fn inspect(path: &Path) -> Result<JarInfo> {
    let mut zip = zip::ZipArchive::new(std::fs::File::open(path)?)?;
    let mut info = JarInfo::default();

    if let Some(t) = read_entry(&mut zip, "fabric.mod.json") {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
            info.loaders.push("fabric".into());
            info.mod_id = clean(j["id"].as_str());
            info.name = clean(j["name"].as_str());
            info.version = clean(j["version"].as_str());
        }
    }
    if let Some(t) = read_entry(&mut zip, "quilt.mod.json") {
        if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
            let q = &j["quilt_loader"];
            info.loaders.push("quilt".into());
            info.mod_id = info.mod_id.take().or(clean(q["id"].as_str()));
            info.name = info.name.take().or(clean(q["metadata"]["name"].as_str()));
            info.version = info.version.take().or(clean(q["version"].as_str()));
        }
    }
    let neo = read_entry(&mut zip, "META-INF/neoforge.mods.toml");
    let forge = read_entry(&mut zip, "META-INF/mods.toml");
    if neo.is_some() {
        info.loaders.push("neoforge".into());
    }
    if forge.is_some() {
        if neo.is_none() {
            info.forge_or_neoforge = true;
        }
        info.loaders.push("forge".into());
    }
    if let Some(m) = neo
        .or(forge)
        .and_then(|t| t.parse::<toml::Table>().ok())
        .and_then(|t| t.get("mods")?.as_array()?.first()?.as_table().cloned())
    {
        info.mod_id = info
            .mod_id
            .take()
            .or(clean(m.get("modId").and_then(|v| v.as_str())));
        info.name = info
            .name
            .take()
            .or(clean(m.get("displayName").and_then(|v| v.as_str())));
        info.version = info
            .version
            .take()
            .or(clean(m.get("version").and_then(|v| v.as_str())));
    }
    // Très anciens Forge (1.12 et avant) : mcmod.info.
    if info.loaders.is_empty() {
        if let Some(t) = read_entry(&mut zip, "mcmod.info") {
            if let Ok(j) = serde_json::from_str::<serde_json::Value>(&t) {
                let first = j
                    .get("modList")
                    .unwrap_or(&j)
                    .get(0)
                    .cloned()
                    .unwrap_or_default();
                info.loaders.push("forge".into());
                info.mod_id = clean(first["modid"].as_str());
                info.name = clean(first["name"].as_str());
                info.version = clean(first["version"].as_str());
            }
        }
    }
    Ok(info)
}

pub fn sha1_of(path: &Path) -> Result<String> {
    let mut f = std::fs::File::open(path)?;
    let mut h = sha1::Sha1::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(hex::encode(h.finalize()))
}
