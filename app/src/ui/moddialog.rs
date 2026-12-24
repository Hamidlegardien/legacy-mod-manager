//! Fiche d'un mod : version de Minecraft → loader → version du mod, puis dépendances et installation.

use super::widgets::{self as w, button, Job, Kind, Res};
use super::{theme, Core, Dialog};
use eframe::egui::{self, RichText};
use legacy_mod_manager_lib::loaders::Loader;
use legacy_mod_manager_lib::modpacks::Target;
use legacy_mod_manager_lib::services as svc;
use legacy_mod_manager_lib::sources::{ModHit, ModVersion, ResolvedDep};

enum Status {
    Wait,
    Running,
    Ok,
    Err(String),
}

struct Installer {
    items: Vec<(ModVersion, String)>,
    status: Vec<Status>,
    idx: usize,
    job: Option<Job<Res<String>>>,
    target: Target,
}

enum Step {
    Pick,
    Deps(Job<(Res<Vec<ResolvedDep>>, Vec<String>)>),
    Ask(Vec<(bool, ResolvedDep)>),
    Install(Installer),
}

pub struct ModDialog {
    hit: ModHit,
    pack: Option<String>,
    mc: String,
    loader: Option<Loader>,
    versions: Vec<ModVersion>,
    chosen: usize,
    load: Option<Job<Res<Vec<ModVersion>>>>,
    error: Option<String>,
    loaded_for: Option<(String, Option<Loader>)>,
    step: Step,
}

fn channel(c: &str) -> &str {
    match c {
        "release" => "stable",
        "beta" => "bêta",
        other => other,
    }
}

impl ModDialog {
    pub fn new(c: &Core, hit: ModHit) -> Self {
        let f = c.filters();
        Self {
            hit,
            pack: f.pack.map(|p| p.name),
            mc: f.mc,
            loader: f.loader,
            versions: vec![],
            chosen: 0,
            load: None,
            error: None,
            loaded_for: None,
            step: Step::Pick,
        }
    }

    /// Vrai pendant une installation : la fenêtre ne se ferme pas avec Échap.
    pub fn busy(&self) -> bool {
        matches!(&self.step, Step::Install(i) if i.job.is_some())
            || matches!(self.step, Step::Deps(_))
    }

    fn reload(&mut self, c: &Core, ctx: &egui::Context) {
        let key = (self.mc.clone(), self.loader);
        if self.loaded_for.as_ref() == Some(&key) {
            return;
        }
        self.loaded_for = Some(key);
        self.versions.clear();
        self.chosen = 0;
        self.error = None;
        let Some(loader) = self.loader.filter(|_| !self.mc.trim().is_empty()) else {
            return;
        };
        let (client, source, id, mc) = (
            c.client.clone(),
            self.hit.source,
            self.hit.id.clone(),
            self.mc.trim().to_string(),
        );
        self.load = Some(Job::spawn(ctx, async move {
            w::res(svc::mods::get_mod_versions(&client, source, id, Some(mc), Some(loader)).await)
        }));
    }

    /// Renvoie faux quand la fenêtre doit se fermer.
    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) -> bool {
        let ctx = ui.ctx().clone();
        let p = c.p;
        if let Some(r) = w::take(&mut self.load) {
            match r {
                Ok(v) => self.versions = v,
                Err(e) => self.error = Some(e),
            }
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new(&self.hit.name).font(theme::title(22.0)));
        });
        ui.horizontal_wrapped(|ui| {
            w::source_badge(ui, &p, self.hit.source.as_str());
            if !self.hit.author.is_empty() {
                ui.label(w::muted(&p, format!("par {}", self.hit.author)));
            }
        });
        match &mut self.step {
            Step::Pick => {}
            Step::Deps(job) => {
                if let Some((deps, installed)) = job.poll() {
                    let deps = match deps {
                        Ok(d) => d,
                        Err(e) => {
                            c.err(format!("Dépendances non vérifiées : {e}"));
                            vec![]
                        }
                    };
                    let deps: Vec<ResolvedDep> = deps
                        .into_iter()
                        .filter(|d| !installed.contains(&d.project.id))
                        .collect();
                    if deps.is_empty() {
                        self.start_install(c, &ctx, vec![]);
                    } else {
                        self.step = Step::Ask(
                            deps.into_iter()
                                .map(|d| {
                                    (
                                        d.version.as_ref().is_some_and(|v| v.manual_url.is_none()),
                                        d,
                                    )
                                })
                                .collect(),
                        );
                    }
                } else {
                    ui.label(w::muted(&p, "Recherche des dépendances…"));
                    ui.spinner();
                }
                return true;
            }
            Step::Ask(deps) => {
                ui.label("Ce mod a besoin d'autres mods pour fonctionner :");
                let mut open: Option<String> = None;
                for (on, d) in deps.iter_mut() {
                    let installable = d.version.as_ref().is_some_and(|v| v.manual_url.is_none());
                    ui.horizontal(|ui| {
                        ui.add_enabled(
                            installable,
                            egui::Checkbox::new(on, RichText::new(&d.project.name).strong()),
                        );
                        let note = match &d.version {
                            None => "aucune version compatible : à ajouter à la main".to_string(),
                            Some(v) if v.manual_url.is_some() => {
                                "téléchargement manuel requis".to_string()
                            }
                            Some(v) => v.version_number.clone(),
                        };
                        ui.label(w::muted(&p, note));
                        if let Some(url) = d.version.as_ref().and_then(|v| v.manual_url.clone()) {
                            if button(ui, &p, Kind::Normal, Some("external"), "Ouvrir la page")
                                .clicked()
                            {
                                open = Some(url);
                            }
                        }
                    });
                }
                if let Some(u) = open {
                    c.open_url(&u);
                }
                let mut keep = true;
                let mut go = false;
                w::right(ui, |ui| {
                    go = button(ui, &p, Kind::Primary, Some("download"), "Installer").clicked();
                    keep = !button(ui, &p, Kind::Ghost, None, "Annuler").clicked();
                });
                if go {
                    let chosen: Vec<(ModVersion, String)> = deps
                        .iter()
                        .filter(|(on, _)| *on)
                        .filter_map(|(_, d)| d.version.clone().map(|v| (v, d.project.name.clone())))
                        .collect();
                    self.start_install(c, &ctx, chosen);
                }
                return keep;
            }
            Step::Install(inst) => return Self::install_ui(ui, c, &ctx, inst, &self.hit.name),
        }

        ui.add(egui::Label::new(&self.hit.description).wrap());
        ui.add_space(4.0);
        // Étapes 1 et 2 : fixées par le modpack, sinon modifiables.
        step(ui, &p, 1, "Version de Minecraft", |ui| match &self.pack {
            Some(name) => {
                ui.horizontal(|ui| {
                    w::badge(ui, &p, &format!("Minecraft {}", self.mc), None, false);
                    ui.label(w::muted(&p, format!("fixée par le modpack « {name} »")));
                });
            }
            None => {
                ui.add(
                    egui::TextEdit::singleline(&mut self.mc)
                        .hint_text("ex. 1.20.1")
                        .desired_width(160.0),
                );
            }
        });
        step(ui, &p, 2, "Loader", |ui| match (&self.pack, self.loader) {
            (Some(_), Some(l)) => {
                ui.horizontal(|ui| {
                    w::loader_badge(ui, &p, l.id(), true);
                    ui.label(w::muted(&p, "fixé par le modpack"));
                });
            }
            _ => {
                egui::ComboBox::from_id_salt("dlg-loader")
                    .selected_text(self.loader.map(|l| w::loader_name(l.id())).unwrap_or("—"))
                    .show_ui(ui, |ui| {
                        for l in w::LOADERS {
                            ui.selectable_value(&mut self.loader, Some(l), w::loader_name(l.id()));
                        }
                    });
            }
        });
        self.reload(c, &ctx);
        step(ui, &p, 3, "Version du mod", |ui| {
            if self.loader.is_none() || self.mc.trim().is_empty() {
                ui.label(RichText::new("Choisis une version de Minecraft et un loader pour voir les versions compatibles.").color(p.warn));
            } else if self.load.is_some() {
                w::skeleton(ui, &p, 36.0);
            } else if let Some(e) = &self.error {
                ui.label(RichText::new(e).color(p.warn));
            } else if self.versions.is_empty() {
                let l = self.loader.map(|l| w::loader_name(l.id())).unwrap_or("");
                ui.label(
                    RichText::new(format!(
                        "Aucune version de ce mod pour Minecraft {} avec {l}.",
                        self.mc.trim()
                    ))
                    .color(p.warn),
                );
            } else {
                let label = |v: &ModVersion| {
                    format!(
                        "{} — {} — MC {}",
                        v.version_number,
                        channel(&v.channel),
                        v.mc_versions
                            .iter()
                            .take(3)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                };
                egui::ComboBox::from_id_salt("dlg-version")
                    .width(420.0)
                    .selected_text(label(&self.versions[self.chosen]))
                    .show_ui(ui, |ui| {
                        for (i, v) in self.versions.iter().enumerate() {
                            ui.selectable_value(&mut self.chosen, i, label(v));
                        }
                    });
                let v = &self.versions[self.chosen];
                ui.horizontal_wrapped(|ui| {
                    ui.label(w::muted(
                        &p,
                        format!(
                            "{} · {} · {}",
                            v.file.filename,
                            w::fmt_size(v.file.size),
                            v.date.chars().take(10).collect::<String>()
                        ),
                    ));
                    w::badge(
                        ui,
                        &p,
                        channel(&v.channel),
                        Some(if v.channel == "release" { p.ok } else { p.warn }),
                        false,
                    );
                    if v.manual_url.is_some() {
                        w::badge(ui, &p, "téléchargement manuel", Some(p.warn), false);
                    }
                });
            }
        });

        let mut keep = true;
        ui.add_space(6.0);
        w::right(ui, |ui| {
            let v = self.versions.get(self.chosen).cloned();
            let manual = v.as_ref().is_some_and(|v| v.manual_url.is_some());
            let text = if manual {
                "Téléchargement manuel requis"
            } else {
                "Installer"
            };
            let ok = v.is_some() && self.loader.is_some();
            let clicked = ui
                .add_enabled_ui(ok, |ui| {
                    button(
                        ui,
                        &p,
                        Kind::Primary,
                        Some(if manual { "external" } else { "download" }),
                        text,
                    )
                })
                .inner
                .clicked();
            if clicked {
                if let Some(v) = v {
                    if let Some(url) = v.manual_url.clone() {
                        c.open_url(&url);
                        c.dialog = Some(Dialog::Manual {
                            name: self.hit.name.clone(),
                            file: v.file.filename.clone(),
                            url,
                        });
                        keep = false;
                    } else {
                        self.find_deps(c, &ctx, v);
                    }
                }
            }
            if button(ui, &p, Kind::Ghost, Some("external"), "Voir la page").clicked() {
                let url = self.hit.page_url.clone();
                c.open_url(&url);
            }
            if button(ui, &p, Kind::Ghost, None, "Fermer").clicked() {
                keep = false;
            }
        });
        keep
    }

    fn find_deps(&mut self, c: &Core, ctx: &egui::Context, v: ModVersion) {
        let (client, mc, loader, target) = (
            c.client.clone(),
            self.mc.trim().to_string(),
            self.loader,
            c.target(),
        );
        self.versions = vec![v.clone()];
        self.chosen = 0;
        self.step = Step::Deps(Job::spawn(ctx, async move {
            let deps =
                w::res(svc::mods::get_required_dependencies(&client, v, Some(mc), loader).await);
            let installed = svc::mods::list_mods(target)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter_map(|m| m.managed.map(|x| x.project_id))
                .collect();
            (deps, installed)
        }));
    }

    fn start_install(
        &mut self,
        c: &Core,
        ctx: &egui::Context,
        mut items: Vec<(ModVersion, String)>,
    ) {
        if let Some(v) = self.versions.get(self.chosen) {
            items.push((v.clone(), self.hit.name.clone()));
        }
        let status = items.iter().map(|_| Status::Wait).collect();
        let mut inst = Installer {
            items,
            status,
            idx: 0,
            job: None,
            target: c.target(),
        };
        Self::next(c, ctx, &mut inst);
        self.step = Step::Install(inst);
    }

    fn next(c: &Core, ctx: &egui::Context, inst: &mut Installer) {
        let Some((v, name)) = inst.items.get(inst.idx).cloned() else {
            return;
        };
        inst.status[inst.idx] = Status::Running;
        let (client, progress, target) =
            (c.client.clone(), c.progress.clone(), inst.target.clone());
        inst.job = Some(Job::spawn(ctx, async move {
            w::res(svc::mods::install_mod(&progress, &client, v, name, target).await)
        }));
    }

    fn install_ui(
        ui: &mut egui::Ui,
        c: &mut Core,
        ctx: &egui::Context,
        inst: &mut Installer,
        name: &str,
    ) -> bool {
        let p = c.p;
        if let Some(r) = w::take(&mut inst.job) {
            c.progress.clear(&inst.items[inst.idx].0.id);
            inst.status[inst.idx] = match r {
                Ok(_) => Status::Ok,
                Err(e) => Status::Err(e),
            };
            inst.idx += 1;
            if inst.idx < inst.items.len() {
                Self::next(c, ctx, inst);
            } else {
                c.mods_dirty = true;
                let failed = inst.status.iter().any(|s| matches!(s, Status::Err(_)));
                if failed {
                    c.err("Certains fichiers n'ont pas pu être installés.");
                } else {
                    c.ok(format!("{name} installé."));
                }
                c.refresh();
            }
        }
        w::h3(ui, "Installation");
        for (i, (v, label)) in inst.items.iter().enumerate() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).strong());
                w::right(ui, |ui| {
                    let (text, color) = match &inst.status[i] {
                        Status::Wait => ("En attente".to_string(), p.text2),
                        Status::Running => match c.progress.get(&v.id) {
                            Some((d, t)) if t > 0 => (format!("{} %", d * 100 / t), p.text2),
                            Some((d, _)) => (w::fmt_size(d), p.text2),
                            None => ("Téléchargement…".to_string(), p.text2),
                        },
                        Status::Ok => ("Installé".to_string(), p.ok),
                        Status::Err(e) => (e.clone(), p.err),
                    };
                    ui.label(RichText::new(text).color(color));
                });
            });
            let frac = match &inst.status[i] {
                Status::Ok => 1.0,
                Status::Running => c
                    .progress
                    .get(&v.id)
                    .map(|(d, t)| if t > 0 { d as f32 / t as f32 } else { 0.0 })
                    .unwrap_or(0.0),
                _ => 0.0,
            };
            w::progress(ui, &p, frac);
        }
        let done = inst.job.is_none() && inst.idx >= inst.items.len();
        let mut keep = true;
        if done {
            w::right(ui, |ui| {
                keep = !button(ui, &p, Kind::Primary, None, "Fermer").clicked();
            });
        }
        keep
    }
}

/// Étape numérotée de la fiche.
fn step(
    ui: &mut egui::Ui,
    p: &theme::Palette,
    n: u8,
    title: &str,
    body: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal_top(|ui| {
        let (r, _) = ui.allocate_exact_size(egui::vec2(28.0, 28.0), egui::Sense::hover());
        ui.painter().circle_filled(r.center(), 14.0, p.accent);
        ui.painter().text(
            r.center(),
            egui::Align2::CENTER_CENTER,
            n.to_string(),
            theme::title(14.0),
            p.on_accent,
        );
        ui.vertical(|ui| {
            ui.label(RichText::new(title).font(theme::title(15.0)));
            body(ui);
        });
    });
    ui.add_space(4.0);
}
