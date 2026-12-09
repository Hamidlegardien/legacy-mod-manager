pub mod download;
pub mod jar;
pub mod mods_dir;

use crate::error::{msg, Result};
use std::path::Path;

/// Refuse tout nom de fichier qui pourrait sortir du dossier visé (path traversal).
pub fn safe_filename(name: &str) -> Result<&str> {
    let ok = !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains(['/', '\\', ':', '\0'])
        && Path::new(name).file_name().is_some_and(|f| f == name);
    if ok {
        Ok(name)
    } else {
        Err(msg(format!("Nom de fichier refusé : « {name} »")))
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Déplace un fichier, avec repli copie+suppression entre disques différents.
pub fn move_file(from: &Path, to: &Path) -> Result<()> {
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p)?;
    }
    if std::fs::rename(from, to).is_err() {
        std::fs::copy(from, to)?;
        std::fs::remove_file(from)?;
    }
    Ok(())
}

pub fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    for entry in walkdir::WalkDir::new(from).into_iter().flatten() {
        let rel = entry
            .path()
            .strip_prefix(from)
            .map_err(|e| msg(e.to_string()))?;
        let dest = to.join(rel);
        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest)?;
        } else {
            std::fs::copy(entry.path(), &dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_traversal() {
        assert!(safe_filename("mod.jar").is_ok());
        for bad in ["../x.jar", "a/b.jar", "a\\b.jar", "..", "", "C:evil.jar"] {
            assert!(safe_filename(bad).is_err(), "{bad}");
        }
    }
}
