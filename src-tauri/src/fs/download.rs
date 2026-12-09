use crate::error::{msg, Result};
use futures_util::StreamExt;
use sha1::Digest;
use std::path::Path;
use tokio::io::AsyncWriteExt;

/// Seuls les CDN des API officielles sont autorisés.
pub fn is_allowed_url(url: &str) -> bool {
    let Ok(u) = reqwest::Url::parse(url) else {
        return false;
    };
    let Some(host) = u.host_str() else {
        return false;
    };
    u.scheme() == "https"
        && (host == "cdn.modrinth.com" || host == "forgecdn.net" || host.ends_with(".forgecdn.net"))
}

/// Télécharge `url` vers `dest` en vérifiant les empreintes ; émet la progression.
pub async fn download(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    sha1: Option<&str>,
    sha512: Option<&str>,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<()> {
    if !is_allowed_url(url) {
        return Err(msg("Téléchargement refusé : adresse non autorisée."));
    }
    if let Some(p) = dest.parent() {
        tokio::fs::create_dir_all(p).await?;
    }
    let resp = client.get(url).send().await?.error_for_status()?;
    let total = resp.content_length().unwrap_or(0);
    let part = dest.with_extension("part");
    let mut file = tokio::fs::File::create(&part).await?;
    let (mut h1, mut h512) = (sha1::Sha1::new(), sha2::Sha512::new());
    let (mut done, mut stream) = (0u64, resp.bytes_stream());
    let res: Result<()> = async {
        while let Some(chunk) = stream.next().await {
            let chunk = chunk?;
            h1.update(&chunk);
            h512.update(&chunk);
            file.write_all(&chunk).await?;
            done += chunk.len() as u64;
            on_progress(done, total);
        }
        file.flush().await?;
        Ok(())
    }
    .await;
    drop(file);
    let check = res.and_then(|_| {
        if let Some(e) = sha1 {
            if !hex::encode(h1.finalize()).eq_ignore_ascii_case(e) {
                return Err(msg("Le fichier téléchargé est corrompu (sha1 différent)."));
            }
        }
        if let Some(e) = sha512 {
            if !hex::encode(h512.finalize()).eq_ignore_ascii_case(e) {
                return Err(msg(
                    "Le fichier téléchargé est corrompu (sha512 différent).",
                ));
            }
        }
        Ok(())
    });
    match check {
        Ok(()) => {
            tokio::fs::rename(&part, dest).await?;
            Ok(())
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&part).await;
            Err(e)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_allowlist() {
        assert!(is_allowed_url(
            "https://cdn.modrinth.com/data/x/versions/y/a.jar"
        ));
        assert!(is_allowed_url("https://edge.forgecdn.net/files/1/2/a.jar"));
        assert!(!is_allowed_url("http://cdn.modrinth.com/a.jar"));
        assert!(!is_allowed_url("https://evil.com/cdn.modrinth.com/a.jar"));
        assert!(!is_allowed_url("https://notforgecdn.net/a.jar"));
    }
}
