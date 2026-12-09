use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::Path;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "lowercase")]
pub enum Loader {
    Forge,
    Neoforge,
    Fabric,
    Quilt,
}

impl Loader {
    pub fn id(self) -> &'static str {
        match self {
            Loader::Forge => "forge",
            Loader::Neoforge => "neoforge",
            Loader::Fabric => "fabric",
            Loader::Quilt => "quilt",
        }
    }

    pub fn parse(s: &str) -> Option<Loader> {
        match s.to_ascii_lowercase().as_str() {
            "forge" => Some(Loader::Forge),
            "neoforge" => Some(Loader::Neoforge),
            "fabric" => Some(Loader::Fabric),
            "quilt" => Some(Loader::Quilt),
            _ => None,
        }
    }

    /// Valeur `modLoaderType` de l'API CurseForge.
    pub fn curseforge_type(self) -> u32 {
        match self {
            Loader::Forge => 1,
            Loader::Fabric => 4,
            Loader::Quilt => 5,
            Loader::Neoforge => 6,
        }
    }
}

/// Une version installée dans `.minecraft/versions`.
#[derive(Serialize, Clone, Debug)]
pub struct InstalledVersion {
    pub id: String,
    pub mc_version: String,
    pub loader: Option<Loader>,
    pub loader_version: Option<String>,
}

pub fn list_installed(mc_dir: &Path) -> Vec<InstalledVersion> {
    let Ok(rd) = std::fs::read_dir(mc_dir.join("versions")) else {
        return vec![];
    };
    let mut out: Vec<_> = rd
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let id = e.file_name().to_string_lossy().into_owned();
            let txt = std::fs::read_to_string(e.path().join(format!("{id}.json"))).ok()?;
            let json: Value = serde_json::from_str(&txt).ok()?;
            Some(parse_version(&id, &json))
        })
        .collect();
    out.sort_by(|a, b| b.id.cmp(&a.id));
    out
}

pub fn parse_version(id: &str, json: &Value) -> InstalledVersion {
    let mut loader = None;
    let mut loader_version = None;
    let libs = json["libraries"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    for lib in libs {
        let name = lib["name"].as_str().unwrap_or("");
        let mut parts = name.split(':');
        let (group, art, ver) = (
            parts.next().unwrap_or(""),
            parts.next().unwrap_or(""),
            parts.next(),
        );
        match (group, art) {
            ("net.fabricmc", "fabric-loader") => {
                loader = Some(Loader::Fabric);
                loader_version = ver.map(String::from);
            }
            ("org.quiltmc", "quilt-loader") => {
                loader = Some(Loader::Quilt);
                loader_version = ver.map(String::from);
            }
            _ if group.starts_with("net.neoforged") && loader.is_none() => {
                loader = Some(Loader::Neoforge)
            }
            _ if group == "net.minecraftforge" && loader.is_none() => loader = Some(Loader::Forge),
            _ => {}
        }
    }
    // Repli sur le nom de la version (ex. « 1.20.1-forge-47.2.0 »).
    if loader.is_none() {
        let lower = id.to_ascii_lowercase();
        loader = if lower.contains("neoforge") {
            Some(Loader::Neoforge)
        } else if lower.contains("forge") {
            Some(Loader::Forge)
        } else if lower.contains("quilt") {
            Some(Loader::Quilt)
        } else if lower.contains("fabric") {
            Some(Loader::Fabric)
        } else {
            None
        };
    }
    let mc_version = json["inheritsFrom"]
        .as_str()
        .map(String::from)
        .or_else(|| extract_mc_version(id))
        .unwrap_or_else(|| id.to_string());
    if loader_version.is_none() && matches!(loader, Some(Loader::Forge | Loader::Neoforge)) {
        loader_version = id
            .split(['-', ' '])
            .rev()
            .find(|s| s.starts_with(|c: char| c.is_ascii_digit()) && *s != mc_version)
            .map(String::from);
    }
    InstalledVersion {
        id: id.to_string(),
        mc_version,
        loader,
        loader_version,
    }
}

/// Premier segment qui ressemble à « 1.20.1 ».
pub fn extract_mc_version(id: &str) -> Option<String> {
    id.split(['-', ' ', '_'])
        .find(|s| s.contains('.') && s.chars().all(|c| c.is_ascii_digit() || c == '.'))
        .map(String::from)
}

/// « 1.20.1 » -> « 1.20 »
pub fn major_minor(mc: &str) -> String {
    mc.split('.').take(2).collect::<Vec<_>>().join(".")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_fabric_from_libraries() {
        let j = serde_json::json!({"inheritsFrom":"1.20.1","libraries":[{"name":"net.fabricmc:fabric-loader:0.15.7"}]});
        let v = parse_version("fabric-loader-0.15.7-1.20.1", &j);
        assert_eq!(v.loader, Some(Loader::Fabric));
        assert_eq!(v.loader_version.as_deref(), Some("0.15.7"));
        assert_eq!(v.mc_version, "1.20.1");
    }

    #[test]
    fn detects_old_forge_from_id() {
        let j = serde_json::json!({"inheritsFrom":"1.12.2","libraries":[]});
        let v = parse_version("1.12.2-forge1.12.2-14.23.5.2860", &j);
        assert_eq!(v.loader, Some(Loader::Forge));
        assert_eq!(v.loader_version.as_deref(), Some("14.23.5.2860"));
    }

    #[test]
    fn mc_helpers() {
        assert_eq!(
            extract_mc_version("1.20.1-forge-47.2.0").as_deref(),
            Some("1.20.1")
        );
        assert_eq!(major_minor("1.19.2"), "1.19");
    }
}
