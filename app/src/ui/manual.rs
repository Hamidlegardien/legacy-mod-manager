//! « Ajouter manuellement » : glisser-déposer de .jar (ou d'un modpack), vérification, ajout à la destination.

use super::widgets::{self as w, button, Job, Kind, Res};
use super::{theme, Confirm, Core};
use eframe::egui::{self, CornerRadius, RichText, Stroke};
use legacy_mod_manager_lib::loaders::Loader;
use legacy_mod_manager_lib::modpacks::Target;
use legacy_mod_manager_lib::services::{self as svc, local::JarReport};

const ARCHIVES: [&str; 3] = ["zip", "json", "mrpack"];

fn ext(path: &str) -> String {
    std::path::Path::new(path)
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default()
}

#[derive(Default)]
pub struct Manual {
    reports: Vec<JarReport>,
    /// `None` = dossier mods du launcher, sinon le nom d'un modpack.
    dest: Option<Option<String>>,
    inspect: Option<Job<Res<Vec<JarReport>>>>,
    add_job: Option<Job<Res<Vec<String>>>>,
    identify: Option<Job<Res<Option<svc::local::Identified>>>>,
    queue: Vec<String>,
}

impl Manual {
    fn dest(&self, c: &Core) -> Option<String> {
        self.dest
            .clone()
            .unwrap_or_else(|| c.filters().pack.map(|p| p.name))
    }

    fn target_loader(&self, c: &Core) -> Option<Loader> {
        match self.dest(c) {
            Some(name) => c.packs.iter().find(|p| p.name == name).map(|p| p.loader),
            None => c.prefs.loader,
        }
    }

    fn warning(&self, c: &Core, r: &JarReport) -> Option<String> {
        if let Some(e) = &r.error {
            return Some(e.clone());
        }
        let (info, want) = (r.info.as_ref()?, self.target_loader(c)?);
        if info.loaders.is_empty() {
            return Some("Aucune information de loader dans ce fichier : vérifie qu'il s'agit bien d'un mod.".into());
        }
        if !info.loaders.iter().any(|l| l == want.id()) {
            let names: Vec<&str> = info.loaders.iter().map(|l| w::loader_name(l)).collect();
            return Some(format!(
                "Ce mod est fait pour {}, pas pour {}.",
                names.join(" / "),
                w::loader_name(want.id())
            ));
        }
        None
    }

    /// Fichiers déposés ou choisis : les .jar sont inspectés, les archives proposées à l'import.
    pub fn handle(&mut self, c: &mut Core, ctx: &egui::Context, paths: Vec<String>) {
        let jars: Vec<String> = paths
            .iter()
            .filter(|p| ext(p) == "jar")
            .filter(|p| !self.reports.iter().any(|r| &r.path == *p))
            .cloned()
            .collect();
        let archives: Vec<String> = paths
            .iter()
            .filter(|p| ARCHIVES.contains(&ext(p).as_str()))
            .cloned()
            .collect();
        if !paths.is_empty() && jars.is_empty() && archives.is_empty() {
            c.err("Seuls les fichiers .jar (ou un modpack .zip/.json/.mrpack) sont acceptés.");
        }
        self.queue.extend(archives);
        if !jars.is_empty() {
            self.inspect = Some(Job::spawn(ctx, async move {
                w::res(svc::local::inspect_jars(jars).await)
            }));
        }
        self.next_archive(c);
    }

    fn next_archive(&mut self, c: &mut Core) {
        if c.dialog.is_some() {
            return;
        }
        if let Some(a) = self.queue.pop() {
            let name = std::path::Path::new(&a)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            c.confirm(
                "Importer un modpack",
                format!(
                    "« {name} » est une archive de modpack. L'importer comme nouveau modpack ?"
                ),
                "Importer",
                false,
                Confirm::Import(a),
            );
        }
    }

    /// Ajoute les fichiers valides ; `confirmed` = l'utilisateur a accepté les avertissements.
    pub fn add(&mut self, c: &mut Core, ctx: &egui::Context, confirmed: bool) {
        let ok: Vec<&JarReport> = self.reports.iter().filter(|r| r.error.is_none()).collect();
        if ok.is_empty() {
            return;
        }
        let warned = ok.iter().filter(|r| self.warning(c, r).is_some()).count();
        if warned > 0 && !confirmed {
            return c.confirm(
                "Fichiers à vérifier",
                format!("{warned} fichier(s) ne semblent pas compatibles avec la cible. Les ajouter quand même ?"),
                "Ajouter",
                false,
                Confirm::AddJars,
            );
        }
        let paths: Vec<String> = ok.iter().map(|r| r.path.clone()).collect();
        let target = match self.dest(c) {
            Some(name) => Target {
                kind: "modpack".into(),
                modpack: Some(name),
            },
            None => Target {
                kind: "mods".into(),
                modpack: None,
            },
        };
        self.add_job = Some(Job::spawn(ctx, async move {
            w::res(svc::local::add_local_jars(paths, target).await)
        }));
    }

    fn poll(&mut self, c: &mut Core) {
        if let Some(r) = w::take(&mut self.inspect) {
            match r {
                Ok(list) => self.reports.extend(list),
                Err(e) => c.err(e),
            }
        }
        if let Some(r) = w::take(&mut self.add_job) {
            match r {
                Ok(done) => {
                    c.ok(format!("{} mod(s) ajouté(s).", done.len()));
                    self.reports.clear();
                    c.refresh();
                }
                Err(e) => c.err(e),
            }
        }
        if let Some(r) = w::take(&mut self.identify) {
            match r {
                Ok(Some(id)) => {
                    c.ok(format!(
                        "Reconnu sur Modrinth (version {}).",
                        id.version_number
                    ));
                    c.open_url(&format!("https://modrinth.com/project/{}", id.project_id));
                }
                Ok(None) => c.info("Ce fichier n'est pas connu de Modrinth."),
                Err(e) => c.err(e),
            }
        }
        self.next_archive(c);
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) {
        self.poll(c);
        let p = c.p;
        let ctx = ui.ctx().clone();
        w::h1(ui, "Ajouter des mods manuellement");
        let hovering = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let stroke = Stroke::new(
            if hovering { 2.5 } else { 1.5 },
            if hovering {
                p.accent_text
            } else {
                p.accent.gamma_multiply(0.6)
            },
        );
        let resp = egui::Frame::new()
            .fill(if hovering { p.accent_soft } else { p.glass })
            .stroke(stroke)
            .corner_radius(CornerRadius::same(theme::R_PANEL))
            .inner_margin(egui::Margin::same(36))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.vertical_centered(|ui| {
                    w::icon(ui, "add", 34.0, p.accent_text);
                    ui.label(RichText::new("Glisse tes fichiers .jar ici").font(theme::title(18.0)));
                    ui.label(w::muted(&p, "ou clique pour les choisir. Un modpack (.zip, .json, .mrpack) peut aussi être déposé ici."));
                });
            })
            .response
            .interact(egui::Sense::click());
        if resp.hovered() {
            ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            if let Some(files) = rfd::FileDialog::new()
                .add_filter("Mods", &["jar", "zip", "mrpack", "json"])
                .pick_files()
            {
                let paths = files
                    .iter()
                    .map(|f| f.to_string_lossy().into_owned())
                    .collect();
                self.handle(c, &ctx, paths);
            }
        }

        ui.horizontal(|ui| {
            ui.label(w::muted(&p, "Destination :"));
            let current = self.dest(c);
            let label = |d: &Option<String>| match d {
                None => "Dossier mods de Legacy Launcher".to_string(),
                Some(n) => c
                    .packs
                    .iter()
                    .find(|p| &p.name == n)
                    .map(|p| {
                        format!(
                            "Modpack : {} ({}, {})",
                            p.name,
                            p.mc_version,
                            w::loader_name(p.loader.id())
                        )
                    })
                    .unwrap_or_else(|| n.clone()),
            };
            let mut pick = None;
            egui::ComboBox::from_id_salt("dest")
                .width(360.0)
                .selected_text(label(&current))
                .show_ui(ui, |ui| {
                    if ui
                        .selectable_label(current.is_none(), label(&None))
                        .clicked()
                    {
                        pick = Some(None);
                    }
                    for pk in &c.packs {
                        let d = Some(pk.name.clone());
                        if ui.selectable_label(current == d, label(&d)).clicked() {
                            pick = Some(d);
                        }
                    }
                });
            if let Some(d) = pick {
                self.dest = Some(d);
            }
        });
        if self.inspect.is_some() {
            w::skeleton(ui, &p, 60.0);
        }
        let mut remove: Option<usize> = None;
        let mut identify: Option<String> = None;
        for (i, r) in self.reports.iter().enumerate() {
            let warning = self.warning(c, r);
            egui::Frame::new()
                .fill(p.glass)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(theme::R_CARD))
                .inner_margin(egui::Margin::symmetric(16, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new(
                                    r.info
                                        .as_ref()
                                        .and_then(|i| i.name.clone())
                                        .unwrap_or_else(|| r.file_name.clone()),
                                )
                                .strong(),
                            );
                            let v = r
                                .info
                                .as_ref()
                                .and_then(|i| i.version.clone())
                                .map(|v| format!(" · v{v}"))
                                .unwrap_or_default();
                            ui.label(
                                w::muted(
                                    &p,
                                    format!("{} · {}{v}", r.file_name, w::fmt_size(r.size)),
                                )
                                .size(12.5),
                            );
                            if let Some(wn) = &warning {
                                ui.label(RichText::new(wn).color(p.warn));
                            }
                        });
                        w::right(ui, |ui| {
                            if ui
                                .add(
                                    egui::Button::image(w::icon_image("close", 16.0, p.text2))
                                        .frame(false),
                                )
                                .on_hover_text("Retirer de la liste")
                                .clicked()
                            {
                                remove = Some(i);
                            }
                            if button(ui, &p, Kind::Normal, None, "Identifier (Modrinth)").clicked()
                            {
                                identify = Some(r.path.clone());
                            }
                            for l in r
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
        if let Some(i) = remove {
            self.reports.remove(i);
        }
        if let Some(path) = identify {
            let client = c.client.clone();
            self.identify = Some(Job::spawn(&ctx, async move {
                w::res(svc::local::identify_jar(&client, path).await)
            }));
        }
        if !self.reports.is_empty() {
            w::right(ui, |ui| {
                let busy = self.add_job.is_some();
                if ui
                    .add_enabled_ui(!busy, |ui| {
                        button(
                            ui,
                            &p,
                            Kind::Primary,
                            Some("plus"),
                            "Ajouter à la destination",
                        )
                    })
                    .inner
                    .clicked()
                {
                    self.add(c, &ctx, false);
                }
            });
        }
    }
}
