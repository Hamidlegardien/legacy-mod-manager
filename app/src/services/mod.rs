//! Fonctions appelées par l'interface (recherche, installation, modpacks, réglages, mises à jour).

pub mod local;
pub mod modpacks;
pub mod mods;
pub mod settings;
pub mod update;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Notify = Arc<dyn Fn() + Send + Sync>;

/// Progression des téléchargements, lue par l'interface à chaque image.
#[derive(Clone, Default)]
pub struct Progress {
    map: Arc<Mutex<HashMap<String, (u64, u64)>>>,
    notify: Option<Notify>,
}

impl Progress {
    /// `notify` est appelé à chaque changement (pour redessiner l'interface).
    pub fn new(notify: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            map: Arc::default(),
            notify: Some(Arc::new(notify)),
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, (u64, u64)>> {
        self.map.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn set(&self, id: &str, done: u64, total: u64) {
        self.lock().insert(id.to_string(), (done, total));
        if let Some(n) = &self.notify {
            n();
        }
    }

    /// (octets reçus, taille totale ou 0 si inconnue).
    pub fn get(&self, id: &str) -> Option<(u64, u64)> {
        self.lock().get(id).copied()
    }

    pub fn clear(&self, id: &str) {
        self.lock().remove(id);
    }

    /// Rappel de progression pour un téléchargement, limité à un appel par pourcent.
    pub fn emitter(&self, id: &str) -> impl FnMut(u64, u64) {
        let (me, id) = (self.clone(), id.to_string());
        let mut last = u64::MAX;
        move |done, total| {
            let pct = (done * 100)
                .checked_div(total)
                .unwrap_or(done / (256 * 1024));
            if pct != last {
                last = pct;
                me.set(&id, done, total);
            }
        }
    }
}
