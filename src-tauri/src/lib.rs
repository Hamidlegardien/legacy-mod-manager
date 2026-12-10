mod commands;
mod config;
mod error;
mod fs;
mod loaders;
mod modpacks;
mod sources;

use commands::{local, modpacks as packs, mods, settings, update, window, AppState};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .manage(AppState {
            client: sources::build_client(),
        })
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::save_settings,
            settings::detect_minecraft_dir,
            settings::list_installed_versions,
            settings::mods_dir_for_version,
            settings::minecraft_running,
            settings::open_external,
            settings::open_folder,
            settings::launch_launcher,
            mods::search_mods,
            mods::get_mod_versions,
            mods::get_required_dependencies,
            mods::install_mod,
            mods::list_mods,
            mods::toggle_mod,
            mods::delete_mod,
            packs::list_modpacks,
            packs::create_modpack,
            packs::rename_modpack,
            packs::duplicate_modpack,
            packs::delete_modpack,
            packs::get_play_target,
            packs::play_modpack,
            packs::get_active_modpack,
            packs::restore_original_mods,
            packs::export_modpack,
            packs::import_modpack,
            local::inspect_jars,
            local::identify_jar,
            local::add_local_jars,
            window::apply_window_effect,
            update::check_update,
            update::install_update,
        ])
        .run(tauri::generate_context!());
    if let Err(e) = result {
        eprintln!("Erreur au lancement de l'application : {e}");
    }
}
