use super::{jar, safe_filename};
use crate::error::{msg, Result};
use crate::modpacks::PackMod;
use serde::Serialize;
use std::path::Path;

#[derive(Serialize)]
pub struct LocalMod {
    pub file_name: String,
    pub enabled: bool,
    pub size: u64,
    pub info: Option<jar::JarInfo>,
    /// Présent si le mod a été installé par l'application.
    pub managed: Option<PackMod>,
}

fn base_name(file: &str) -> &str {
    file.strip_suffix(".disabled").unwrap_or(file)
}

pub fn list(dir: &Path, managed: &[PackMod]) -> Result<Vec<LocalMod>> {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return Ok(vec![]);
    };
    let mut out = vec![];
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let enabled = name.ends_with(".jar");
        if !enabled && !name.ends_with(".jar.disabled") {
            continue;
        }
        out.push(LocalMod {
            size: e.metadata().map(|m| m.len()).unwrap_or(0),
            info: jar::inspect(&e.path()).ok(),
            managed: managed
                .iter()
                .find(|m| m.filename == base_name(&name))
                .cloned(),
            enabled,
            file_name: name,
        });
    }
    out.sort_by_key(|m| m.file_name.to_lowercase());
    Ok(out)
}

/// Active/désactive en renommant `.jar` <-> `.jar.disabled`.
pub fn set_enabled(dir: &Path, file: &str, enabled: bool) -> Result<String> {
    let file = safe_filename(file)?;
    let base = base_name(file);
    let new = if enabled {
        base.to_string()
    } else {
        format!("{base}.disabled")
    };
    std::fs::rename(dir.join(file), dir.join(&new))?;
    Ok(new)
}

pub fn remove(dir: &Path, file: &str) -> Result<()> {
    let file = safe_filename(file)?;
    if !(file.ends_with(".jar") || file.ends_with(".jar.disabled")) {
        return Err(msg("Seuls les fichiers .jar peuvent être supprimés ici."));
    }
    std::fs::remove_file(dir.join(file))?;
    Ok(())
}
