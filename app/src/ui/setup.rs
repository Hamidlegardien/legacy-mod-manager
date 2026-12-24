//! Assistant de premier lancement : dossier de jeu, mode, clé CurseForge.

use super::settings::{path_field, subfolders_combo};
use super::widgets::{self as w, button, Kind};
use super::{theme, Core};
use eframe::egui::{self, RichText};
use legacy_mod_manager_lib::config::{Mode, Settings};
use legacy_mod_manager_lib::loaders::InstalledVersion;
use legacy_mod_manager_lib::services as svc;

pub struct Setup {
    step: u8,
    draft: Settings,
    found: Option<Vec<InstalledVersion>>,
}

impl Setup {
    pub fn new(c: &Core) -> Self {
        let mut draft = c.settings.clone();
        if draft.minecraft_dir.is_empty() {
            draft.minecraft_dir = svc::settings::detect_minecraft_dir().unwrap_or_default();
        }
        Self {
            step: 0,
            draft,
            found: None,
        }
    }

    /// Renvoie vrai quand l'assistant est terminé.
    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) -> bool {
        let p = c.p;
        let mut finished = false;
        egui::CentralPanel::no_frame().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(40.0);
                ui.vertical_centered(|ui| {
                    ui.set_max_width(640.0);
                    w::panel(ui, &p, |ui| {
                        ui.label(w::muted(&p, format!("Étape {} sur 3", self.step + 1)));
                        match self.step {
                            0 => self.step_folder(ui, c),
                            1 => self.step_mode(ui, c),
                            _ => finished = self.step_key(ui, c),
                        }
                    });
                });
            });
        });
        finished
    }

    fn step_folder(&mut self, ui: &mut egui::Ui, c: &mut Core) {
        let p = c.p;
        ui.label(RichText::new("Bienvenue dans Legacy Mod Manager").font(theme::title(26.0)));
        ui.label("Cette appli télécharge les mods pour toi et les range au bon endroit pour Legacy Launcher. Commençons par retrouver ton dossier de jeu.");
        path_field(
            ui,
            c,
            "Dossier de jeu de Legacy Launcher",
            &mut self.draft.minecraft_dir,
            false,
        );
        if button(ui, &p, Kind::Normal, Some("search"), "Vérifier ce dossier").clicked() {
            let dir = std::path::PathBuf::from(self.draft.minecraft_dir.trim());
            self.found = Some(legacy_mod_manager_lib::loaders::list_installed(&dir));
        }
        match &self.found {
            Some(vs) if !vs.is_empty() => {
                ui.label(format!("{} version(s) trouvée(s) :", vs.len()));
                ui.horizontal_wrapped(|ui| {
                    for v in vs {
                        let l = v
                            .loader
                            .map(|l| format!(" ({})", w::loader_name(l.id())))
                            .unwrap_or_default();
                        w::badge(ui, &p, &format!("{}{l}", v.id), None, false);
                    }
                });
            }
            Some(_) => {
                w::warn_box(ui, &p, |ui| {
                    ui.label("Aucune version trouvée dans ce dossier. Vérifie le chemin (dans Legacy Launcher, l'icône dossier du menu principal ouvre le bon).");
                });
            }
            None => {}
        }
        ui.label(w::muted(
            &p,
            "Option « Sous-dossiers » dans Legacy Launcher",
        ));
        subfolders_combo(ui, &mut self.draft.subfolders);
        w::right(ui, |ui| {
            if button(ui, &p, Kind::Primary, None, "Continuer").clicked() {
                self.draft.minecraft_dir = self.draft.minecraft_dir.trim().into();
                self.step = 1;
            }
        });
    }

    fn step_mode(&mut self, ui: &mut egui::Ui, c: &mut Core) {
        let p = c.p;
        ui.label(RichText::new("Comment veux-tu ranger tes mods ?").font(theme::title(26.0)));
        ui.columns(2, |cols| {
            let choices = [
                (Mode::Manual, "mods", "Manuel", "Les mods vont directement dans le dossier mods de Legacy Launcher. Simple et rapide."),
                (Mode::Modpack, "packs", "Modpack", "Tu crées des modpacks (ex. « Modpack 1 », « Modpack 2 ») et tu changes de jeu modé en un clic."),
            ];
            for (col, (mode, ico, title, text)) in cols.iter_mut().zip(choices) {
                let r = w::card(col, &p, false, title, |ui| {
                    ui.set_min_height(130.0);
                    w::icon(ui, ico, 24.0, p.accent_text);
                    ui.label(RichText::new(title).font(theme::title(17.0)));
                    ui.label(w::muted(&p, text).size(13.0));
                });
                if r.clicked() {
                    self.draft.mode = mode;
                    self.step = 2;
                }
            }
        });
        ui.label(w::muted(
            &p,
            "Tu pourras changer ce choix dans les Réglages.",
        ));
    }

    fn step_key(&mut self, ui: &mut egui::Ui, c: &mut Core) -> bool {
        let p = c.p;
        ui.label(RichText::new("CurseForge (optionnel)").font(theme::title(26.0)));
        ui.label("Modrinth marche tout de suite, sans rien faire. Pour chercher aussi sur CurseForge, il faut une clé API gratuite.");
        ui.add(
            egui::TextEdit::singleline(&mut self.draft.curseforge_key)
                .password(true)
                .hint_text("Clé API CurseForge (optionnelle)")
                .desired_width(f32::INFINITY),
        );
        if button(ui, &p, Kind::Normal, Some("external"), "Obtenir une clé").clicked() {
            c.open_url("https://console.curseforge.com/");
        }
        let mut done = false;
        w::right(ui, |ui| {
            if button(ui, &p, Kind::Primary, Some("check"), "Terminer").clicked() {
                let mut s = self.draft.clone();
                s.curseforge_key = s.curseforge_key.trim().into();
                s.setup_done = true;
                match svc::settings::save_settings(s) {
                    Ok(()) => {
                        c.refresh();
                        done = true;
                    }
                    Err(e) => c.err(e.to_string()),
                }
            }
        });
        done
    }
}
