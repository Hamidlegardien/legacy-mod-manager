//! Flou Windows (Mica / Acrylic) derrière la fenêtre transparente de l'appli.

use tauri::WebviewWindow;

/// Applique Mica (Windows 11), sinon Acrylic ; renvoie `"mica"`, `"acrylic"` ou `"none"`.
/// `none` : l'interface affiche alors un fond opaque aux couleurs de la palette.
/// `dark` : thème de l'appli, pour que le flou ait la bonne teinte.
#[tauri::command]
pub fn apply_window_effect(window: WebviewWindow, dark: bool) -> &'static str {
    #[cfg(windows)]
    {
        use window_vibrancy::{apply_acrylic, apply_mica, clear_acrylic, clear_mica};
        // On repart de zéro : l'appel est refait à chaque changement de thème.
        let _ = clear_mica(&window);
        let _ = clear_acrylic(&window);
        if apply_mica(&window, Some(dark)).is_ok() {
            return "mica";
        }
        let tint = if dark {
            (10, 14, 26, 150)
        } else {
            (232, 238, 246, 150)
        };
        if apply_acrylic(&window, Some(tint)).is_ok() {
            return "acrylic";
        }
    }
    let _ = (&window, dark);
    "none"
}
