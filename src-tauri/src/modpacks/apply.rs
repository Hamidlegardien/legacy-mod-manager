//! « Jouer avec ce modpack » : copie les mods du modpack dans le dossier mods visé,
//! après avoir mis les fichiers existants à l'abri (jamais supprimés).
//!
//! - Méthode A : Sous-dossiers de Legacy Launcher activés -> `home/<famille ou version>/mods`.
//! - Méthode B : pas de sous-dossiers -> le dossier `mods` principal (sauvegarde puis remplacement).

use super::{load, pack_dir, Modpack};
use crate::config::{app_dir, read_json, write_json, Settings, Subfolders};
use crate::error::{msg, Result};
use crate::fs::{move_file, now_secs};
use crate::loaders::{major_minor, InstalledVersion, Loader};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize)]
pub struct PlayTarget {
    pub dir: String,
    pub method: &'static str,
    /// Identifiant de la version à choisir dans Legacy Launcher (si trouvée).
    pub version_hint: Option<String>,
    pub loader_installed: bool,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ActiveState {
    pub modpack: String,
    pub target_dir: String,
    pub backup_dir: String,
    pub files: Vec<String>,
}

/// Nom de dossier « famille » supposé d'après la doc (ex. Forge-1.12, Fabric-1.19).
pub fn family_guess(loader: Loader, mc: &str) -> String {
    let mm = major_minor(mc);
    match loader {
        Loader::Forge => format!("Forge-{mm}"),
        Loader::Neoforge => format!("NeoForge-{mm}"),
        Loader::Fabric | Loader::Quilt => format!("Fabric-{mm}"),
    }
}

pub fn play_target(
    s: &Settings,
    pack: &Modpack,
    installed: &[InstalledVersion],
) -> Result<PlayTarget> {
    let mc = s.mc_dir()?;
    let hint = installed
        .iter()
        .filter(|v| v.loader == Some(pack.loader) && v.mc_version == pack.mc_version)
        .max_by_key(|v| pack.loader_version.is_some() && v.loader_version == pack.loader_version)
        .map(|v| v.id.clone());
    let home = mc.join("home");
    let (dir, method) = match s.subfolders {
        Subfolders::Off => (s.mods_dir()?, "B"),
        Subfolders::Version => {
            let name = hint
                .clone()
                .unwrap_or_else(|| format!("{} {}", pack.loader.id(), pack.mc_version));
            (home.join(name).join("mods"), "A")
        }
        Subfolders::Family => {
            let guess = family_guess(pack.loader, &pack.mc_version);
            let existing = std::fs::read_dir(&home).ok().and_then(|rd| {
                rd.flatten()
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .find(|n| n.eq_ignore_ascii_case(&guess))
            });
            (home.join(existing.unwrap_or(guess)).join("mods"), "A")
        }
    };
    Ok(PlayTarget {
        dir: dir.to_string_lossy().into_owned(),
        method,
        loader_installed: hint.is_some(),
        version_hint: hint,
    })
}

fn state_path() -> Result<PathBuf> {
    Ok(app_dir()?.join("active.json"))
}

pub fn active() -> Result<Option<ActiveState>> {
    read_json(&state_path()?)
}

fn is_mod_file(p: &Path) -> bool {
    let n = p
        .file_name()
        .map(|n| n.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    n.ends_with(".jar") || n.ends_with(".jar.disabled") || n.ends_with(".zip")
}

/// Retire les fichiers copiés puis remet la sauvegarde en place.
fn undo(st: &ActiveState) -> Result<()> {
    let target = Path::new(&st.target_dir);
    for f in &st.files {
        let _ = std::fs::remove_file(target.join(f));
    }
    if let Ok(rd) = std::fs::read_dir(&st.backup_dir) {
        for e in rd.flatten() {
            move_file(&e.path(), &target.join(e.file_name()))?;
        }
    }
    let _ = std::fs::remove_dir(&st.backup_dir);
    Ok(())
}

pub fn apply(name: &str, target_dir: &str) -> Result<ActiveState> {
    load(name)?;
    let target = PathBuf::from(target_dir);
    if !target
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("mods"))
    {
        return Err(msg("Le dossier visé doit s'appeler « mods »."));
    }
    let has_mods = std::fs::read_dir(pack_dir(name)?.join("mods"))?
        .flatten()
        .any(|e| e.path().is_file() && is_mod_file(&e.path()));
    if !has_mods {
        return Err(msg(
            "Ce modpack ne contient aucun mod : ajoutes-en d'abord (Rechercher ou Ajouter manuellement), sinon il n'y aurait rien à copier.",
        ));
    }
    if active()?.is_some() {
        restore()?;
    }
    std::fs::create_dir_all(&target)?;
    let backup =
        app_dir()?
            .join("backups")
            .join(format!("{}-{}", now_secs(), name.replace(' ', "_")));
    let mut st = ActiveState {
        modpack: name.into(),
        target_dir: target_dir.into(),
        backup_dir: backup.to_string_lossy().into_owned(),
        files: vec![],
    };
    for e in std::fs::read_dir(&target)?.flatten() {
        if e.path().is_file() && is_mod_file(&e.path()) {
            move_file(&e.path(), &backup.join(e.file_name()))?;
        }
    }
    let mut copy = || -> Result<()> {
        for e in std::fs::read_dir(pack_dir(name)?.join("mods"))?.flatten() {
            if e.path().is_file() && is_mod_file(&e.path()) {
                std::fs::copy(e.path(), target.join(e.file_name()))?;
                st.files.push(e.file_name().to_string_lossy().into_owned());
            }
        }
        Ok(())
    };
    if let Err(e) = copy() {
        let _ = undo(&st);
        return Err(e);
    }
    write_json(&state_path()?, &st)?;
    Ok(st)
}

/// Revient à l'état d'avant « Jouer ». Renvoie le nom du modpack désactivé.
pub fn restore() -> Result<Option<String>> {
    let Some(st) = active()? else {
        return Ok(None);
    };
    undo(&st)?;
    let _ = std::fs::remove_file(state_path()?);
    Ok(Some(st.modpack))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn family_names() {
        assert_eq!(family_guess(Loader::Quilt, "1.19.2"), "Fabric-1.19");
        assert_eq!(family_guess(Loader::Forge, "1.12.2"), "Forge-1.12");
    }
}
