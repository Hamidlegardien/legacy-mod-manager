//! Commandes Tauri appelées par l'interface.

pub mod local;
pub mod modpacks;
pub mod mods;
pub mod settings;
pub mod update;
pub mod window;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub struct AppState {
    pub client: reqwest::Client,
}

#[derive(Serialize, Clone)]
pub struct Progress {
    pub id: String,
    pub filename: String,
    pub done: u64,
    pub total: u64,
}

/// Renvoie un rappel qui émet « download-progress », au plus une fois par pourcent.
pub fn progress_emitter(app: &AppHandle, id: &str, filename: &str) -> impl FnMut(u64, u64) {
    let (app, id, filename) = (app.clone(), id.to_string(), filename.to_string());
    let mut last = u64::MAX;
    move |done, total| {
        let pct = (done * 100)
            .checked_div(total)
            .unwrap_or(done / (256 * 1024));
        if pct != last {
            last = pct;
            let _ = app.emit(
                "download-progress",
                Progress {
                    id: id.clone(),
                    filename: filename.clone(),
                    done,
                    total,
                },
            );
        }
    }
}
