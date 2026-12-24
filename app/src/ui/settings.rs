//! « Réglages » : mises à jour, apparence, dossiers de Legacy Launcher, mode, clé CurseForge.

use super::theme::ThemePref;
use super::widgets::{self as w, button, Job, Kind, Res};
use super::Core;
use eframe::egui::{self, RichText};
use legacy_mod_manager_lib::config::{Mode, Settings, Subfolders};
use legacy_mod_manager_lib::services::{self as svc, update::UpdateInfo};

pub const SUBFOLDERS: [(Subfolders, &str); 3] = [
    (
        Subfolders::Off,
        "Pas de séparation : un seul dossier mods pour tout.",
    ),
    (
        Subfolders::Family,
        "Un dossier par famille (ex. Forge-1.12, Fabric-1.19).",
    ),
    (
        Subfolders::Version,
        "Un dossier par version (ex. Forge 1.12.2).",
    ),
];

/// Copie modifiable des réglages (enregistrée seulement sur « Enregistrer »).
pub struct Form {
    s: Settings,
    version_pick: String,
    check: Option<Job<Res<Option<UpdateInfo>>>>,
}

impl Form {
    pub fn new(s: &Settings) -> Self {
        Self {
            s: s.clone(),
            version_pick: String::new(),
            check: None,
        }
    }
}

/// Champ chemin + bouton « Parcourir… » (dossier ou .exe).
pub fn path_field(ui: &mut egui::Ui, c: &Core, label: &str, value: &mut String, exe: bool) {
    let p = c.p;
    ui.label(w::muted(&p, label));
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(value)
                .desired_width(ui.available_width() - 120.0)
                .margin(egui::Margin::symmetric(12, 8)),
        );
        if button(ui, &p, Kind::Normal, Some("folder"), "Parcourir…").clicked() {
            let d = rfd::FileDialog::new();
            let picked = if exe {
                d.add_filter("Programme", &["exe"]).pick_file()
            } else {
                d.pick_folder()
            };
            if let Some(f) = picked {
                *value = f.to_string_lossy().into_owned();
            }
        }
    });
}

pub fn subfolders_combo(ui: &mut egui::Ui, value: &mut Subfolders) {
    let text = SUBFOLDERS
        .iter()
        .find(|(v, _)| v == value)
        .map(|(_, t)| *t)
        .unwrap_or("");
    egui::ComboBox::from_id_salt(ui.next_auto_id())
        .width(420.0)
        .selected_text(text)
        .show_ui(ui, |ui| {
            for (v, t) in SUBFOLDERS {
                ui.selectable_value(value, v, t);
            }
        });
}

pub fn ui(ui: &mut egui::Ui, c: &mut Core, f: &mut Form) {
    let p = c.p;
    let ctx = ui.ctx().clone();
    if let Some(r) = w::take(&mut f.check) {
        match r {
            Ok(Some(u)) => c.info(format!("Version {} disponible : redémarre l'appli pour voir la proposition de mise à jour.", u.version)),
            Ok(None) => c.ok("Tu as déjà la dernière version."),
            Err(e) => c.err(e),
        }
    }
    w::h1(ui, "Réglages");

    w::panel(ui, &p, |ui| {
        w::h3(ui, "Mises à jour");
        ui.label(w::muted(&p, "Les mises à jour viennent des Releases GitHub du projet. Rien n'est installé sans ton accord."));
        ui.label(w::muted(
            &p,
            format!("Version installée : {}", env!("CARGO_PKG_VERSION")),
        ));
        if ui
            .checkbox(&mut c.prefs.auto_update, "Vérifier au démarrage")
            .changed()
        {
            c.save_prefs();
        }
        let busy = f.check.is_some();
        if ui
            .add_enabled_ui(!busy, |ui| {
                button(
                    ui,
                    &p,
                    Kind::Normal,
                    Some("download"),
                    "Rechercher une mise à jour",
                )
            })
            .inner
            .clicked()
        {
            let client = c.client.clone();
            f.check = Some(Job::spawn(&ctx, async move {
                w::res(svc::update::check_update(&client).await)
            }));
        }
    });

    w::panel(ui, &p, |ui| {
        w::h3(ui, "Apparence");
        ui.label(w::muted(
            &p,
            "Sombre (Aurore Émeraude), clair (Glace) ou le thème de Windows.",
        ));
        ui.horizontal(|ui| {
            for (v, ico, label) in [
                (ThemePref::Dark, "moon", "Sombre"),
                (ThemePref::Light, "sun", "Clair"),
                (ThemePref::System, "system", "Système"),
            ] {
                let kind = if c.prefs.theme == v {
                    Kind::Primary
                } else {
                    Kind::Normal
                };
                if button(ui, &p, kind, Some(ico), label).clicked() {
                    c.prefs.theme = v;
                    c.save_prefs();
                }
            }
        });
    });

    w::panel(ui, &p, |ui| {
        w::h3(ui, "Legacy Launcher");
        path_field(
            ui,
            c,
            "Dossier de jeu de Legacy Launcher",
            &mut f.s.minecraft_dir,
            false,
        );
        ui.label(w::muted(&p, "Si Legacy Launcher est installé, ce dossier et les sous-dossiers sont lus automatiquement dans ses réglages. Pour forcer un autre dossier de mods, utilise le champ « Chemin du dossier mods »."));
        if button(
            ui,
            &p,
            Kind::Normal,
            Some("search"),
            "Détecter automatiquement",
        )
        .clicked()
        {
            match svc::settings::detect_minecraft_dir() {
                Some(d) => f.s.minecraft_dir = d,
                None => c.info("Aucun dossier détecté : indique-le à la main."),
            }
        }
        ui.label(w::muted(
            &p,
            "Option « Sous-dossiers » de Legacy Launcher (Paramètres → Minecraft → Game folder)",
        ));
        subfolders_combo(ui, &mut f.s.subfolders);
        path_field(
            ui,
            c,
            "Chemin du dossier mods (laisse vide pour le choix automatique)",
            &mut f.s.mods_dir_override,
            false,
        );
        if !c.installed.is_empty() {
            ui.horizontal(|ui| {
                ui.label(w::muted(
                    &p,
                    "Remplir avec le dossier mods d'une version installée :",
                ));
                egui::ComboBox::from_id_salt("ver-pick")
                    .selected_text(&f.version_pick)
                    .show_ui(ui, |ui| {
                        for v in &c.installed {
                            ui.selectable_value(&mut f.version_pick, v.id.clone(), &v.id);
                        }
                    });
                if button(ui, &p, Kind::Normal, None, "Utiliser").clicked()
                    && !f.version_pick.is_empty()
                {
                    match svc::settings::mods_dir_for_version(f.version_pick.clone()) {
                        Ok(d) => f.s.mods_dir_override = d,
                        Err(e) => c.err(e.to_string()),
                    }
                }
            });
        }
        path_field(
            ui,
            c,
            "Chemin de Legacy Launcher (.exe, optionnel)",
            &mut f.s.launcher_path,
            true,
        );
    });

    w::panel(ui, &p, |ui| {
        w::h3(ui, "Mode d'utilisation");
        ui.radio_value(
            &mut f.s.mode,
            Mode::Manual,
            "Manuel : les mods vont directement dans le dossier mods",
        );
        ui.radio_value(
            &mut f.s.mode,
            Mode::Modpack,
            "Modpack : les mods vont dans des modpacks gérés par l'appli",
        );
        ui.add_space(8.0);
        w::h3(ui, "CurseForge");
        ui.label(w::muted(&p, "Sans clé, CurseForge est désactivé (Modrinth marche sans clé). La clé reste sur ton ordinateur."));
        ui.add(
            egui::TextEdit::singleline(&mut f.s.curseforge_key)
                .password(true)
                .hint_text("Clé API CurseForge (optionnelle)")
                .desired_width(f32::INFINITY),
        );
        if button(ui, &p, Kind::Normal, Some("external"), "Obtenir une clé").clicked() {
            c.open_url("https://console.curseforge.com/");
        }
    });

    w::right(ui, |ui| {
        if button(ui, &p, Kind::Primary, Some("check"), "Enregistrer").clicked() {
            let mut s = f.s.clone();
            s.minecraft_dir = s.minecraft_dir.trim().into();
            s.mods_dir_override = s.mods_dir_override.trim().into();
            s.launcher_path = s.launcher_path.trim().into();
            s.curseforge_key = s.curseforge_key.trim().into();
            match svc::settings::save_settings(s) {
                Ok(()) => {
                    c.refresh();
                    f.s = c.settings.clone();
                    c.ok("Réglages enregistrés.");
                }
                Err(e) => c.err(e.to_string()),
            }
        }
        if button(
            ui,
            &p,
            Kind::Ghost,
            Some("folder"),
            "Ouvrir le dossier des données",
        )
        .clicked()
        {
            c.open_folder("app", None);
        }
    });
    ui.label(RichText::new("").size(1.0));
}
