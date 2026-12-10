//! Mise à jour depuis les Releases GitHub du dépôt : vérification, puis installation à la demande.
use super::AppState;
use crate::error::{msg, Result};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tauri::{AppHandle, State};
use tokio::io::AsyncWriteExt;

const REPO: &str = "Hamidlegardien/legacy-mod-manager";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    body: Option<String>,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
    /// « sha256:… », calculé par GitHub à l'envoi du fichier.
    digest: Option<String>,
}

#[derive(Serialize)]
pub struct UpdateInfo {
    version: String,
    notes: String,
    url: String,
    sha256: String,
}

fn parse(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v
        .trim_start_matches('v')
        .split(['.', '-', '+'])
        .map(|p| p.parse::<u64>());
    Some((it.next()?.ok()?, it.next()?.ok()?, it.next()?.ok()?))
}

/// Adresse de téléchargement acceptée : uniquement les fichiers de Release de ce dépôt.
fn is_release_url(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| {
        u.scheme() == "https"
            && u.host_str() == Some("github.com")
            && u.path().starts_with(&format!("/{REPO}/releases/download/"))
    })
}

async fn latest(client: &reqwest::Client) -> Result<Option<UpdateInfo>> {
    let rel: Release = client
        .get(format!(
            "https://api.github.com/repos/{REPO}/releases/latest"
        ))
        .header("Accept", "application/vnd.github+json")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    let (Some(new), Some(cur)) = (parse(&rel.tag_name), parse(env!("CARGO_PKG_VERSION"))) else {
        return Ok(None);
    };
    if new <= cur {
        return Ok(None);
    }
    let asset = rel
        .assets
        .into_iter()
        .find(|a| a.name.starts_with("Legacy-Mod-Manager-Setup") && a.name.ends_with(".exe"))
        .ok_or_else(|| msg("La mise à jour ne contient pas d'installeur."))?;
    let sha256 = asset
        .digest
        .as_deref()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or_else(|| msg("Mise à jour refusée : empreinte absente."))?
        .to_lowercase();
    if !is_release_url(&asset.browser_download_url) {
        return Err(msg("Mise à jour refusée : adresse non autorisée."));
    }
    Ok(Some(UpdateInfo {
        version: rel.tag_name.trim_start_matches('v').to_string(),
        notes: rel.body.unwrap_or_default(),
        url: asset.browser_download_url,
        sha256,
    }))
}

#[tauri::command]
pub async fn check_update(state: State<'_, AppState>) -> Result<Option<UpdateInfo>> {
    latest(&state.client).await
}

/// Télécharge l'installeur, vérifie son empreinte SHA-256, le lance puis ferme l'appli.
#[tauri::command]
pub async fn install_update(app: AppHandle, state: State<'_, AppState>) -> Result<()> {
    // On redemande la version à GitHub plutôt que de faire confiance à l'interface.
    let info = latest(&state.client)
        .await?
        .ok_or_else(|| msg("Tu as déjà la dernière version."))?;
    let dir = std::env::temp_dir().join("LegacyModManagerUpdate");
    tokio::fs::create_dir_all(&dir).await?;
    let dest = dir.join("Legacy-Mod-Manager-Setup.exe");

    let resp = state
        .client
        .get(&info.url)
        .send()
        .await?
        .error_for_status()?;
    let mut file = tokio::fs::File::create(&dest).await?;
    let mut hash = Sha256::new();
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk?;
        hash.update(&chunk);
        file.write_all(&chunk).await?;
    }
    file.flush().await?;
    drop(file);
    if hex::encode(hash.finalize()) != info.sha256 {
        let _ = tokio::fs::remove_file(&dest).await;
        return Err(msg(
            "Téléchargement corrompu : l'empreinte ne correspond pas.",
        ));
    }

    std::process::Command::new(&dest)
        .args(["/SILENT", "/SUPPRESSMSGBOXES", "/CLOSEAPPLICATIONS"])
        .spawn()?;
    app.exit(0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_urls() {
        assert!(parse("v0.2.1") > parse("0.2.0"));
        assert!(parse("v0.10.0") > parse("0.9.9"));
        assert_eq!(parse("v1.2"), None);
        assert!(is_release_url(
            "https://github.com/Hamidlegardien/legacy-mod-manager/releases/download/v1/a.exe"
        ));
        assert!(!is_release_url(
            "https://github.com/autre/depot/releases/download/v1/a.exe"
        ));
        assert!(!is_release_url(
            "http://github.com/Hamidlegardien/legacy-mod-manager/releases/download/v1/a.exe"
        ));
    }
}
