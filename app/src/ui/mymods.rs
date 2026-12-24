//! « Mes mods » : liste du dossier mods (ou du modpack choisi), activer / désactiver, supprimer.

use super::widgets::{self as w, button, Job, Kind, Res};
use super::{search, Confirm, Core};
use eframe::egui::{self, RichText};
use legacy_mod_manager_lib::config::Mode;
use legacy_mod_manager_lib::fs::mods_dir::LocalMod;
use legacy_mod_manager_lib::services as svc;

#[derive(Default)]
pub struct MyMods {
    mods: Vec<LocalMod>,
    job: Option<Job<Res<Vec<LocalMod>>>>,
    error: Option<String>,
}

impl MyMods {
    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) {
        let p = c.p;
        let ctx = ui.ctx().clone();
        if let Some(r) = w::take(&mut self.job) {
            match r {
                Ok(m) => {
                    self.mods = m;
                    self.error = None;
                }
                Err(e) => self.error = Some(e),
            }
        }
        w::h1(ui, "Mes mods");
        if c.settings.mode == Mode::Modpack {
            search::target_panel(ui, c, vec![]);
        } else {
            let dir = if c.settings.mods_dir_override.is_empty() {
                format!("{}\\mods", c.settings.minecraft_dir)
            } else {
                c.settings.mods_dir_override.clone()
            };
            w::panel(ui, &p, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(w::muted(&p, "Dossier mods de Legacy Launcher :"));
                    ui.code(&dir);
                    if button(ui, &p, Kind::Normal, Some("folder"), "Ouvrir le dossier").clicked() {
                        c.open_folder("mods", None);
                    }
                });
            });
        }
        let pack = c.filters().pack;
        if let Some(pk) = &pack {
            w::right(ui, |ui| {
                if button(
                    ui,
                    &p,
                    Kind::Normal,
                    Some("folder"),
                    "Ouvrir le dossier du modpack",
                )
                .clicked()
                {
                    c.open_folder("modpack", Some(&pk.name));
                }
            });
        }
        if c.settings.mode == Mode::Modpack && pack.is_none() {
            return;
        }
        if c.mods_dirty && self.job.is_none() {
            c.mods_dirty = false;
            let target = c.target();
            self.job = Some(Job::spawn(&ctx, async move {
                w::res(svc::mods::list_mods(target).await)
            }));
        }
        if self.job.is_some() && self.mods.is_empty() {
            for _ in 0..3 {
                w::skeleton(ui, &p, 64.0);
            }
            return;
        }
        if let Some(e) = &self.error {
            ui.label(RichText::new(e).color(p.warn));
            return;
        }
        if self.mods.is_empty() {
            w::empty_state(
                ui,
                &p,
                "mods",
                "Aucun mod ici pour le moment",
                "Utilise l'onglet « Rechercher » pour en installer.",
            );
            return;
        }
        let target = c.target();
        let mut toggle: Option<(String, bool)> = None;
        let mut delete: Option<(String, bool)> = None;
        for m in &self.mods {
            egui::Frame::new()
                .fill(p.glass)
                .stroke(egui::Stroke::new(1.0, p.border))
                .corner_radius(egui::CornerRadius::same(super::theme::R_CARD))
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let mut on = m.enabled;
                        if ui
                            .checkbox(&mut on, "")
                            .on_hover_text(if on {
                                "Désactiver ce mod"
                            } else {
                                "Activer ce mod"
                            })
                            .changed()
                        {
                            toggle = Some((m.file_name.clone(), on));
                        }
                        ui.vertical(|ui| {
                            let name = m
                                .info
                                .as_ref()
                                .and_then(|i| i.name.clone())
                                .or_else(|| m.managed.as_ref().map(|x| x.name.clone()))
                                .unwrap_or_else(|| m.file_name.clone());
                            ui.label(RichText::new(name).strong().color(if m.enabled {
                                p.text
                            } else {
                                p.text2
                            }));
                            let version = m
                                .info
                                .as_ref()
                                .and_then(|i| i.version.clone())
                                .map(|v| format!(" · v{v}"))
                                .unwrap_or_default();
                            ui.label(
                                w::muted(
                                    &p,
                                    format!("{} · {}{version}", m.file_name, w::fmt_size(m.size)),
                                )
                                .size(12.5),
                            );
                        });
                        w::right(ui, |ui| {
                            if button(ui, &p, Kind::Danger, Some("trash"), "Supprimer").clicked() {
                                delete = Some((m.file_name.clone(), m.managed.is_some()));
                            }
                            if m.managed.is_some() {
                                w::badge(ui, &p, "installé par l'appli", Some(p.accent_text), true);
                            } else {
                                w::badge(ui, &p, "ajouté à la main", None, false);
                            }
                            for l in m
                                .info
                                .as_ref()
                                .map(|i| i.loaders.clone())
                                .unwrap_or_default()
                                .iter()
                                .rev()
                            {
                                w::loader_badge(ui, &p, l, false);
                            }
                        });
                    });
                });
        }
        if let Some((file, on)) = toggle {
            match svc::mods::toggle_mod(target.clone(), file, on) {
                Ok(_) => c.mods_dirty = true,
                Err(e) => c.err(e.to_string()),
            }
        }
        if let Some((file, managed)) = delete {
            let text = if managed {
                format!("Supprimer {file} ?")
            } else {
                format!(
                    "{file} n'a pas été installé par cette application. Le supprimer quand même ?"
                )
            };
            c.confirm(
                "Supprimer ce mod",
                text,
                "Supprimer",
                true,
                Confirm::DeleteMod(target, file),
            );
        }
    }
}
