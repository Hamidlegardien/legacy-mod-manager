use serde::{Serialize, Serializer};

/// Erreur unique de l'application ; sérialisée en texte lisible pour l'interface.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("Erreur réseau : {0}")]
    Network(String),
    #[error("Erreur de fichier : {0}")]
    Io(#[from] std::io::Error),
    #[error("Données invalides : {0}")]
    Json(#[from] serde_json::Error),
    #[error("Archive invalide : {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("{0}")]
    Msg(String),
}

pub type Result<T> = std::result::Result<T, AppError>;

pub fn msg(s: impl Into<String>) -> AppError {
    AppError::Msg(s.into())
}

impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        let text = if e.is_timeout() {
            "délai dépassé, le serveur ne répond pas".to_string()
        } else if e.is_connect() {
            "connexion impossible, vérifie ta connexion Internet".to_string()
        } else if let Some(s) = e.status() {
            match s.as_u16() {
                401 | 403 => "accès refusé (clé API invalide ?)".to_string(),
                404 => "introuvable sur le serveur".to_string(),
                429 => "trop de requêtes, réessaie dans un instant".to_string(),
                _ => format!("le serveur a répondu {s}"),
            }
        } else {
            e.to_string()
        };
        AppError::Network(text)
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> std::result::Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
