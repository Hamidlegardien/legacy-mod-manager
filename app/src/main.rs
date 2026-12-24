// Pas de console supplémentaire sous Windows en release.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod ui;

use eframe::egui;

fn main() {
    let rt = match tokio::runtime::Runtime::new() {
        Ok(rt) => rt,
        Err(e) => {
            eprintln!("Impossible de démarrer : {e}");
            return;
        }
    };
    // Les tâches réseau et disque tournent sur ce runtime ; l'interface reste sur le fil principal.
    let _guard = rt.enter();
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Legacy Mod Manager")
        .with_inner_size([1180.0, 780.0])
        .with_min_inner_size([900.0, 600.0])
        .with_drag_and_drop(true);
    if let Ok(icon) = eframe::icon_data::from_png_bytes(include_bytes!("../icons/icon.png")) {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let result = eframe::run_native(
        "Legacy Mod Manager",
        options,
        Box::new(|cc| Ok(Box::new(ui::App::new(cc)))),
    );
    if let Err(e) = result {
        eprintln!("Erreur au lancement de l'application : {e}");
    }
    // Ne pas attendre les tâches en cours (téléchargement, vérification de mise à jour) pour quitter.
    drop(_guard);
    rt.shutdown_background();
}
