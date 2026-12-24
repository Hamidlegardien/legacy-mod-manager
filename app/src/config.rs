use crate::error::{msg, Result};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    Manual,
    Modpack,
}

/// Option « Sous-dossiers » de Legacy Launcher.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Subfolders {
    #[default]
    Off,
    Family,
    Version,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
#[serde(default)]
pub struct Settings {
    pub setup_done: bool,
    pub minecraft_dir: String,
    pub mode: Mode,
    pub subfolders: Subfolders,
    /// Chemin du dossier `mods` forcé par l'utilisateur (vide = automatique).
    pub mods_dir_override: String,
    /// Stockée localement uniquement, jamais dans le dépôt.
    pub curseforge_key: String,
    pub launcher_path: String,
}

pub fn app_dir() -> Result<PathBuf> {
    dirs::config_dir()
        .map(|d| d.join("LegacyModManager"))
        .ok_or_else(|| msg("Impossible de trouver le dossier %APPDATA%."))
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<Option<T>> {
    match std::fs::read_to_string(path) {
        Ok(t) => Ok(Some(serde_json::from_str(&t)?)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// Écriture atomique (fichier temporaire puis renommage).
pub fn write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p)?;
    }
    let tmp = path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(value)?)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

impl Settings {
    fn path() -> Result<PathBuf> {
        Ok(app_dir()?.join("settings.json"))
    }

    pub fn load() -> Settings {
        let mut s: Settings = Self::path()
            .and_then(|p| read_json(&p))
            .ok()
            .flatten()
            .unwrap_or_default();
        // Legacy Launcher fait foi : son dossier de jeu et son mode sous-dossiers priment.
        if let Some((dir, sub)) = launcher_config() {
            s.minecraft_dir = dir;
            s.subfolders = sub.unwrap_or(s.subfolders);
        }
        s
    }

    pub fn save(&self) -> Result<()> {
        write_json(&Self::path()?, self)
    }

    pub fn mc_dir(&self) -> Result<PathBuf> {
        if self.minecraft_dir.trim().is_empty() {
            return Err(msg("Le dossier .minecraft n'est pas configuré (Réglages)."));
        }
        Ok(PathBuf::from(&self.minecraft_dir))
    }

    /// Dossier `mods` utilisé en mode manuel.
    pub fn mods_dir(&self) -> Result<PathBuf> {
        if !self.mods_dir_override.trim().is_empty() {
            return Ok(PathBuf::from(&self.mods_dir_override));
        }
        Ok(self.mc_dir()?.join("mods"))
    }
}

/// Dossier de jeu et mode sous-dossiers lus dans les réglages de Legacy Launcher.
fn launcher_config() -> Option<(String, Option<Subfolders>)> {
    let file = dirs::config_dir()?.join(".tlauncher/legacy/Minecraft/tl.properties");
    parse_launcher_config(&String::from_utf8_lossy(&std::fs::read(file).ok()?))
}

fn parse_launcher_config(text: &str) -> Option<(String, Option<Subfolders>)> {
    let get = |key: &str| {
        text.lines()
            .find_map(|l| l.strip_prefix(key)?.strip_prefix('='))
            .map(unescape)
    };
    let dir = get("minecraft.gamedir").filter(|d| !d.trim().is_empty())?;
    let sub = match get("minecraft.gamedir.separate").as_deref() {
        Some("none") => Some(Subfolders::Off),
        Some("family") => Some(Subfolders::Family),
        Some("version") => Some(Subfolders::Version),
        _ => None,
    };
    Some((dir, sub))
}

/// Échappements des fichiers `.properties` Java (`\\`, `\:`, `\uXXXX`).
fn unescape(v: &str) -> String {
    let mut out = Vec::<u16>::new();
    let mut chars = v.chars();
    while let Some(mut c) = chars.next() {
        if c == '\\' {
            let Some(next) = chars.next() else { break };
            if next == 'u' {
                let hex: String = chars.by_ref().take(4).collect();
                out.extend(u16::from_str_radix(&hex, 16));
                continue;
            }
            c = next;
        }
        out.extend_from_slice(c.encode_utf16(&mut [0; 2]));
    }
    String::from_utf16_lossy(&out)
}

/// Cherche un dossier `.minecraft` plausible (la doc de Legacy Launcher ne donne pas
/// d'emplacement par défaut : on teste les emplacements usuels).
pub fn detect_minecraft_dir() -> Option<PathBuf> {
    if let Some((dir, _)) = launcher_config() {
        return Some(PathBuf::from(dir));
    }
    let roaming = dirs::config_dir()?;
    [".minecraft", ".tlauncher", ".legacylauncher"]
        .iter()
        .map(|n| roaming.join(n))
        .find(|p| p.join("versions").is_dir())
        .or_else(|| Some(roaming.join(".minecraft")).filter(|p| p.is_dir()))
}

#[cfg(test)]
mod launcher_tests {
    use super::*;

    #[test]
    fn reads_legacy_launcher_properties() {
        let text = "#x\nminecraft.gamedir=C\\:\\\\Users\\\\Andr\\u00e9\\\\game\nminecraft.gamedir.separate=none\n";
        let (dir, sub) = parse_launcher_config(text).unwrap();
        assert_eq!(dir, "C:\\Users\\André\\game");
        assert!(matches!(sub, Some(Subfolders::Off)));
        assert!(parse_launcher_config("minecraft.gamedir.separate=none").is_none());
    }
}
