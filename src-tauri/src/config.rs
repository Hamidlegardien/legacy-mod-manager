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
        Self::path()
            .and_then(|p| read_json(&p))
            .ok()
            .flatten()
            .unwrap_or_default()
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

/// Cherche un dossier `.minecraft` plausible (la doc de Legacy Launcher ne donne pas
/// d'emplacement par défaut : on teste les emplacements usuels).
pub fn detect_minecraft_dir() -> Option<PathBuf> {
    let roaming = dirs::config_dir()?;
    [".minecraft", ".tlauncher", ".legacylauncher"]
        .iter()
        .map(|n| roaming.join(n))
        .find(|p| p.join("versions").is_dir())
        .or_else(|| Some(roaming.join(".minecraft")).filter(|p| p.is_dir()))
}
