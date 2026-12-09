use crate::config::{self, Settings, Subfolders};
use crate::error::{msg, Result};
use crate::loaders::{self, InstalledVersion};
use crate::modpacks::{self, apply};
use std::path::Path;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

#[tauri::command]
pub fn get_settings() -> Settings {
    Settings::load()
}

#[tauri::command]
pub fn save_settings(settings: Settings) -> Result<()> {
    settings.save()
}

#[tauri::command]
pub fn detect_minecraft_dir() -> Option<String> {
    config::detect_minecraft_dir().map(|p| p.to_string_lossy().into_owned())
}

#[tauri::command]
pub fn list_installed_versions() -> Result<Vec<InstalledVersion>> {
    Ok(loaders::list_installed(&Settings::load().mc_dir()?))
}

/// Dossier `mods` que Legacy Launcher utilise pour une version, selon le mode Sous-dossiers.
#[tauri::command]
pub fn mods_dir_for_version(version_id: String) -> Result<String> {
    let s = Settings::load();
    let mc = s.mc_dir()?;
    let dir = match s.subfolders {
        Subfolders::Off => mc.join("mods"),
        Subfolders::Version => mc
            .join("home")
            .join(crate::fs::safe_filename(&version_id)?)
            .join("mods"),
        Subfolders::Family => {
            let v = loaders::list_installed(&mc)
                .into_iter()
                .find(|v| v.id == version_id)
                .ok_or_else(|| msg("Version introuvable."))?;
            let fam = match v.loader {
                Some(l) => apply::family_guess(l, &v.mc_version),
                None => loaders::major_minor(&v.mc_version),
            };
            mc.join("home").join(fam).join("mods")
        }
    };
    Ok(dir.to_string_lossy().into_owned())
}

/// Vrai si un processus Java semble faire tourner Minecraft sur ce dossier.
pub fn is_minecraft_running(mc_dir: &Path) -> bool {
    let norm = |s: &str| s.to_lowercase().replace('\\', "/");
    let dir = norm(&mc_dir.to_string_lossy());
    let Ok(mut sys) = sysinfo::System::new() else {
        return false;
    };
    sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    sys.processes().values().any(|p| {
        p.name()
            .to_string_lossy()
            .to_lowercase()
            .starts_with("java")
            && p.cmd().iter().any(|a| {
                let a = norm(&a.to_string_lossy());
                a.contains(&dir) || a.contains(".minecraft")
            })
    })
}

#[tauri::command]
pub async fn minecraft_running() -> Result<bool> {
    let dir = Settings::load().mc_dir()?;
    tokio::task::spawn_blocking(move || is_minecraft_running(&dir))
        .await
        .map_err(|e| msg(e.to_string()))
}

const ALLOWED_HOSTS: [&str; 6] = [
    "modrinth.com",
    "curseforge.com",
    "console.curseforge.com",
    "minecraftforge.net",
    "neoforged.net",
    "fabricmc.net",
];

/// Ouvre une page web, uniquement sur une liste de sites connus.
#[tauri::command]
pub fn open_external(app: AppHandle, url: String) -> Result<()> {
    let u = reqwest::Url::parse(&url).map_err(|_| msg("Adresse invalide."))?;
    let host = u.host_str().unwrap_or("");
    let ok = u.scheme() == "https"
        && (ALLOWED_HOSTS
            .iter()
            .any(|h| host == *h || host.ends_with(&format!(".{h}")))
            || host == "quiltmc.org"
            || host.ends_with(".quiltmc.org"));
    if !ok {
        return Err(msg("Ce site n'est pas dans la liste des sites autorisés."));
    }
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(|e| msg(e.to_string()))
}

/// `which` : « mods », « minecraft », « app » ou « modpack » (avec `modpack`).
#[tauri::command]
pub fn open_folder(app: AppHandle, which: String, modpack: Option<String>) -> Result<()> {
    let s = Settings::load();
    let dir = match which.as_str() {
        "mods" => s.mods_dir()?,
        "minecraft" => s.mc_dir()?,
        "app" => config::app_dir()?,
        "modpack" => {
            modpacks::pack_dir(&modpack.ok_or_else(|| msg("Modpack manquant."))?)?.join("mods")
        }
        _ => return Err(msg("Dossier inconnu.")),
    };
    std::fs::create_dir_all(&dir)?;
    app.opener()
        .open_path(dir.to_string_lossy(), None::<&str>)
        .map_err(|e| msg(e.to_string()))
}

#[tauri::command]
pub fn launch_launcher() -> Result<()> {
    let s = Settings::load();
    let p = Path::new(s.launcher_path.trim());
    let is_exe = p.extension().is_some_and(|e| e.eq_ignore_ascii_case("exe"));
    if s.launcher_path.trim().is_empty() || !p.is_file() || !is_exe {
        return Err(msg(
            "Indique le chemin de Legacy Launcher (.exe) dans Réglages.",
        ));
    }
    let mut cmd = std::process::Command::new(p);
    if let Some(dir) = p.parent() {
        cmd.current_dir(dir);
    }
    cmd.spawn()?;
    Ok(())
}
