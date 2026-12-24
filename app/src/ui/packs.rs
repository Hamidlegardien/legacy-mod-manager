//! « Modpacks » : grille des modpacks, « Jouer avec ce modpack », création, import / export, restauration.

use super::widgets::{self as w, button, Job, Kind, Res};
use super::{theme, Confirm, Core, Dialog, PromptAction, View};
use eframe::egui::{self, CornerRadius, Margin, RichText, Stroke};
use legacy_mod_manager_lib::config::Mode;
use legacy_mod_manager_lib::loaders::Loader;
use legacy_mod_manager_lib::modpacks::apply::{ActiveState, PlayTarget};
use legacy_mod_manager_lib::modpacks::Modpack;
use legacy_mod_manager_lib::services::{self as svc, modpacks::ImportResult};

pub fn ui(ui: &mut egui::Ui, c: &mut Core) {
    let p = c.p;
    let ctx = ui.ctx().clone();
    ui.horizontal(|ui| {
        w::h1(ui, "Modpacks");
        w::right(ui, |ui| {
            if button(ui, &p, Kind::Primary, Some("plus"), "Nouveau modpack").clicked() {
                c.dialog = Some(Dialog::NewPack(Box::new(NewPack::new(c))));
            }
            if button(ui, &p, Kind::Normal, Some("download"), "Importer").clicked() {
                if let Some(f) = rfd::FileDialog::new()
                    .add_filter("Modpack", &["zip", "json", "mrpack"])
                    .pick_file()
                {
                    import(c, &ctx, f.to_string_lossy().into_owned());
                }
            }
        });
    });

    if c.settings.mode != Mode::Modpack {
        let mut switch = false;
        w::warn_box(ui, &p, |ui| {
            ui.label("Tu es en mode manuel : les mods vont directement dans le dossier mods. Passe en mode modpack pour installer des mods dans un modpack.");
            switch = button(ui, &p, Kind::Normal, None, "Passer en mode modpack").clicked();
        });
        if switch {
            let mut s = c.settings.clone();
            s.mode = Mode::Modpack;
            match svc::settings::save_settings(s) {
                Ok(()) => c.refresh(),
                Err(e) => c.err(e.to_string()),
            }
        }
    }
    if let Some(a) = c.active.clone() {
        let mut restore = false;
        egui::Frame::new()
            .fill(p.accent_soft)
            .stroke(Stroke::new(1.5, p.accent_text))
            .corner_radius(CornerRadius::same(theme::R_PANEL))
            .inner_margin(Margin::same(18))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(format!("Modpack actif : {}", a.modpack)).strong());
                ui.label(w::muted(&p, "Ses mods sont actuellement copiés dans le dossier du jeu. Tes mods d'origine sont sauvegardés."));
                restore = button(ui, &p, Kind::Normal, Some("refresh"), "Restaurer mes mods d'origine").clicked();
            });
        if restore {
            c.confirm(
                "Restaurer mes mods d'origine",
                "Les mods du modpack seront retirés du dossier du jeu et tes mods d'avant seront remis en place.",
                "Restaurer",
                false,
                Confirm::Restore,
            );
        }
    }
    if c.packs.is_empty() {
        w::empty_state(ui, &p, "packs", "Aucun modpack pour le moment", "Un modpack, c'est une liste de mods prête à jouer. Crée le tien avec « Nouveau modpack » ou importe-en un.");
        return;
    }
    let cols = if ui.available_width() > 720.0 { 2 } else { 1 };
    let packs = c.packs.clone();
    // Colonnes alignées en haut (la grille d'egui centre ses rangées verticalement).
    for row in packs.chunks(cols) {
        ui.columns(cols, |columns| {
            for (col, pk) in columns.iter_mut().zip(row) {
                pack_card(col, c, pk);
            }
        });
        ui.add_space(4.0);
    }
}

fn pack_card(ui: &mut egui::Ui, c: &mut Core, pk: &Modpack) {
    let p = c.p;
    let active = c.active.as_ref().is_some_and(|a| a.modpack == pk.name);
    egui::Frame::new()
        .fill(p.glass)
        .stroke(Stroke::new(
            if active { 2.0 } else { 1.0 },
            if active { p.accent_text } else { p.border },
        ))
        .corner_radius(CornerRadius::same(theme::R_PANEL))
        .inner_margin(Margin::same(18))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&pk.name).font(theme::title(19.0)));
                if active {
                    w::right(ui, |ui| {
                        w::badge(ui, &p, "actif", Some(p.accent_text), true)
                    });
                }
            });
            ui.horizontal_wrapped(|ui| {
                w::badge(ui, &p, &format!("Minecraft {}", pk.mc_version), None, false);
                w::loader_badge(ui, &p, pk.loader.id(), false);
                if let Some(v) = &pk.loader_version {
                    w::badge(
                        ui,
                        &p,
                        &format!("{} {v}", w::loader_name(pk.loader.id())),
                        None,
                        false,
                    );
                }
                let n = pk.mods.len();
                w::badge(
                    ui,
                    &p,
                    &format!("{n} mod{}", if n > 1 { "s" } else { "" }),
                    None,
                    false,
                );
            });
            if w::big_primary(ui, &p, "play", "Jouer avec ce modpack").clicked() {
                match svc::modpacks::get_play_target(pk.name.clone()) {
                    Ok(t) => c.dialog = Some(Dialog::Play(Box::new(Play::new(pk, t)))),
                    Err(e) => c.err(e.to_string()),
                }
            }
            ui.horizontal_wrapped(|ui| {
                if button(ui, &p, Kind::Normal, Some("plus"), "Ajouter des mods").clicked() {
                    c.prefs.pack = Some(pk.name.clone());
                    c.save_prefs();
                    c.goto = Some(View::Search);
                }
                if button(ui, &p, Kind::Normal, Some("mods"), "Voir les mods").clicked() {
                    c.prefs.pack = Some(pk.name.clone());
                    c.save_prefs();
                    c.goto = Some(View::Mods);
                }
            });
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                if button(ui, &p, Kind::Ghost, None, "Renommer").clicked() {
                    c.dialog = Some(Dialog::Prompt {
                        title: "Renommer".into(),
                        label: "Nouveau nom".into(),
                        value: pk.name.clone(),
                        action: PromptAction::Rename(pk.name.clone()),
                    });
                }
                if button(ui, &p, Kind::Ghost, None, "Dupliquer").clicked() {
                    c.dialog = Some(Dialog::Prompt {
                        title: "Dupliquer".into(),
                        label: "Nom de la copie".into(),
                        value: format!("{} (copie)", pk.name),
                        action: PromptAction::Duplicate(pk.name.clone()),
                    });
                }
                if button(ui, &p, Kind::Ghost, None, "Exporter").clicked() {
                    c.dialog = Some(Dialog::Export(pk.name.clone()));
                }
                if button(ui, &p, Kind::Danger, Some("trash"), "Supprimer").clicked() {
                    c.confirm(
                        "Supprimer le modpack",
                        format!(
                            "Supprimer « {} » et tous ses mods ? Cette action est définitive.",
                            pk.name
                        ),
                        "Supprimer",
                        true,
                        Confirm::DeletePack(pk.name.clone()),
                    );
                }
            });
        });
}

// ---------- Tâches longues partagées (import, restauration) ----------

thread_local! {
    static JOBS: std::cell::RefCell<Vec<PackJob>> = const { std::cell::RefCell::new(Vec::new()) };
}

enum PackJob {
    Import(Job<Res<ImportResult>>),
    Restore(Job<Res<Option<String>>>),
}

pub fn poll_jobs(c: &mut Core) {
    JOBS.with(|jobs| {
        jobs.borrow_mut().retain(|j| match j {
            PackJob::Import(job) => match job.poll() {
                Some(Ok(r)) => {
                    c.ok(format!("Modpack « {} » importé.", r.modpack.name));
                    for warning in r.warnings {
                        c.info(warning);
                    }
                    c.refresh();
                    false
                }
                Some(Err(e)) => {
                    c.err(e);
                    false
                }
                None => true,
            },
            PackJob::Restore(job) => match job.poll() {
                Some(r) => {
                    match r {
                        Ok(_) => c.ok("Mods d'origine restaurés."),
                        Err(e) => c.err(e),
                    }
                    c.refresh();
                    false
                }
                None => true,
            },
        })
    });
}

pub fn import(c: &mut Core, ctx: &egui::Context, path: String) {
    let (client, progress) = (c.client.clone(), c.progress.clone());
    c.info("Import du modpack en cours…");
    let job = Job::spawn(ctx, async move {
        w::res(svc::modpacks::import_modpack(&progress, &client, path).await)
    });
    JOBS.with(|j| j.borrow_mut().push(PackJob::Import(job)));
}

pub fn restore(_c: &mut Core, ctx: &egui::Context) {
    let job = Job::spawn(ctx, async move {
        w::res(svc::modpacks::restore_original_mods().await)
    });
    JOBS.with(|j| j.borrow_mut().push(PackJob::Restore(job)));
}

// ---------- Nouveau modpack ----------

pub struct NewPack {
    name: String,
    mc: String,
    loader: Option<Loader>,
    loader_version: String,
}

impl NewPack {
    pub fn new(c: &Core) -> Self {
        let mut n = c.packs.len() + 1;
        while c.packs.iter().any(|p| p.name == format!("Modpack {n}")) {
            n += 1;
        }
        Self {
            name: format!("Modpack {n}"),
            mc: String::new(),
            loader: None,
            loader_version: String::new(),
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) -> bool {
        let p = c.p;
        ui.label(RichText::new("Nouveau modpack").font(theme::title(22.0)));
        egui::ScrollArea::vertical()
            .max_height(ui.ctx().content_rect().height() - 220.0)
            .show(ui, |ui| {
                ui.label(w::muted(&p, "Nom du modpack"));
                w::text_field(ui, &mut self.name, "");
                ui.label(w::muted(&p, "Version de Minecraft (obligatoire)"));
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.mc)
                            .hint_text("ex. 1.20.1")
                            .desired_width(160.0),
                    );
                    egui::ComboBox::from_id_salt("new-mc")
                        .selected_text("Choisir")
                        .show_ui(ui, |ui| {
                            let mut seen = vec![];
                            for v in c
                                .installed
                                .iter()
                                .map(|v| v.mc_version.clone())
                                .chain(w::COMMON_MC.iter().map(|s| s.to_string()))
                            {
                                if !seen.contains(&v)
                                    && ui.selectable_label(self.mc == v, &v).clicked()
                                {
                                    self.mc = v.clone();
                                }
                                seen.push(v);
                            }
                        });
                });
                w::h3(ui, "Quel mod loader veux-tu utiliser ?");
                let mc = self.mc.trim().to_string();
                w::loader_cards(ui, &p, &mut self.loader, &mc);
                if button(
                    ui,
                    &p,
                    Kind::Normal,
                    Some("sparkles"),
                    "Je ne sais pas, choisis pour moi",
                )
                .clicked()
                {
                    let (l, why) = w::recommend(&mc, std::iter::empty());
                    self.loader = Some(l);
                    c.info(why);
                }
                w::help_loader(ui, &p);
                ui.label(w::muted(&p, "Version du loader (optionnel, ex. 47.2.0)"));
                w::text_field(ui, &mut self.loader_version, "optionnel");
            });
        let mut keep = true;
        w::right(ui, |ui| {
            if button(ui, &p, Kind::Primary, Some("check"), "Créer").clicked() {
                match self.loader {
                    None => c.err("Choisis un loader."),
                    Some(l) => {
                        let lv =
                            Some(self.loader_version.trim().to_string()).filter(|s| !s.is_empty());
                        match svc::modpacks::create_modpack(
                            self.name.clone(),
                            self.mc.clone(),
                            l,
                            lv,
                        ) {
                            Ok(pk) => {
                                c.prefs.pack = Some(pk.name.clone());
                                c.save_prefs();
                                c.ok(format!("Modpack « {} » créé.", pk.name));
                                c.refresh();
                                keep = false;
                            }
                            Err(e) => c.err(e.to_string()),
                        }
                    }
                }
            }
            if button(ui, &p, Kind::Ghost, None, "Annuler").clicked() {
                keep = false;
            }
        });
        keep
    }
}

// ---------- Jouer avec ce modpack ----------

pub struct Play {
    name: String,
    dir: String,
    target: PlayTarget,
    wanted: String,
    loader: Loader,
    mc: String,
    job: Option<Job<Res<ActiveState>>>,
    done: Option<ActiveState>,
}

impl Play {
    fn new(pk: &Modpack, t: PlayTarget) -> Self {
        let wanted = t
            .version_hint
            .clone()
            .unwrap_or_else(|| format!("{} {}", w::loader_name(pk.loader.id()), pk.mc_version));
        Self {
            name: pk.name.clone(),
            dir: t.dir.clone(),
            target: t,
            wanted,
            loader: pk.loader,
            mc: pk.mc_version.clone(),
            job: None,
            done: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) -> bool {
        let p = c.p;
        if let Some(r) = w::take(&mut self.job) {
            match r {
                Ok(st) => self.done = Some(st),
                Err(e) => c.err(e),
            }
            c.refresh();
        }
        ui.label(RichText::new(format!("Jouer avec « {} »", self.name)).font(theme::title(22.0)));
        let mut keep = true;
        if let Some(st) = &self.done {
            ui.label(
                RichText::new("C'est prêt !")
                    .font(theme::title(18.0))
                    .color(p.ok),
            );
            ui.label(format!("{} mod(s) copiés dans :", st.files.len()));
            ui.label(w::muted(&p, &st.target_dir));
            ui.label("Dans Legacy Launcher, choisis cette version puis lance le jeu :");
            ui.label(RichText::new(&self.wanted).strong());
            w::right(ui, |ui| {
                keep = !button(ui, &p, Kind::Primary, None, "Fermer").clicked();
                if !c.settings.launcher_path.trim().is_empty()
                    && button(
                        ui,
                        &p,
                        Kind::Normal,
                        Some("rocket"),
                        "Ouvrir Legacy Launcher",
                    )
                    .clicked()
                {
                    c.launch_launcher();
                }
            });
            return keep;
        }
        ui.label(if self.target.method == "A" {
            "Les Sous-dossiers de Legacy Launcher sont activés : les mods seront copiés dans le dossier séparé de cette version, sans toucher aux autres."
        } else {
            "Les Sous-dossiers sont désactivés : tes mods actuels seront mis à l'abri dans une sauvegarde, puis remplacés par ceux du modpack. Tu pourras revenir en arrière en un clic."
        });
        ui.label(w::muted(&p, "Dossier mods visé (modifiable)"));
        ui.horizontal(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.dir)
                    .desired_width(ui.available_width() - 120.0),
            );
            if button(ui, &p, Kind::Normal, Some("folder"), "Parcourir…").clicked() {
                if let Some(d) = rfd::FileDialog::new()
                    .set_directory(&self.dir)
                    .pick_folder()
                {
                    self.dir = d.to_string_lossy().into_owned();
                }
            }
        });
        if !self.target.loader_installed {
            let mut help = false;
            w::warn_box(ui, &p, |ui| {
                ui.label(format!(
                    "{} {} n'est pas installé dans Legacy Launcher.",
                    w::loader_name(self.loader.id()),
                    self.mc
                ));
                help = button(ui, &p, Kind::Normal, None, "Comment l'installer ?").clicked();
            });
            if help {
                c.dialog = Some(Dialog::LoaderHelp(self.loader, self.mc.clone()));
            }
        }
        ui.label(w::muted(&p, "Minecraft doit être fermé. Les fichiers déjà présents ne sont jamais supprimés : ils sont déplacés dans une sauvegarde."));
        let busy = self.job.is_some();
        w::right(ui, |ui| {
            let go = ui
                .add_enabled_ui(!busy, |ui| {
                    button(
                        ui,
                        &p,
                        Kind::Primary,
                        Some("play"),
                        if busy { "Copie…" } else { "Copier les mods" },
                    )
                })
                .inner;
            if go.clicked() {
                let (name, dir) = (self.name.clone(), self.dir.trim().to_string());
                self.job = Some(Job::spawn(ui.ctx(), async move {
                    w::res(svc::modpacks::play_modpack(name, dir).await)
                }));
            }
            if !busy && button(ui, &p, Kind::Ghost, None, "Annuler").clicked() {
                keep = false;
            }
        });
        keep
    }
}

// ---------- Export ----------

pub fn export_ui(ui: &mut egui::Ui, c: &mut Core, name: &str) -> bool {
    let p = c.p;
    ui.label(RichText::new(format!("Exporter « {name} »")).font(theme::title(22.0)));
    ui.label("• .zip : le modpack avec tous ses mods, prêt à partager.");
    ui.label("• .json : la liste seule (les mods seront retéléchargés à l'import).");
    let mut keep = true;
    w::right(ui, |ui| {
        for fmt in ["json", "zip"] {
            if button(
                ui,
                &p,
                if fmt == "zip" {
                    Kind::Primary
                } else {
                    Kind::Normal
                },
                Some("download"),
                &format!("Exporter en .{fmt}"),
            )
            .clicked()
            {
                if let Some(path) = rfd::FileDialog::new()
                    .set_file_name(format!("{name}.{fmt}"))
                    .add_filter(fmt.to_uppercase(), &[fmt])
                    .save_file()
                {
                    match svc::modpacks::export_modpack(
                        name.to_string(),
                        path.to_string_lossy().into_owned(),
                        fmt.into(),
                    ) {
                        Ok(()) => {
                            c.ok("Modpack exporté.");
                            keep = false;
                        }
                        Err(e) => c.err(e.to_string()),
                    }
                }
            }
        }
        if button(ui, &p, Kind::Ghost, None, "Annuler").clicked() {
            keep = false;
        }
    });
    keep
}
