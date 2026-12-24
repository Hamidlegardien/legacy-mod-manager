//! Interface native (egui) : état partagé, navigation, notifications, fenêtres de dialogue, mises à jour.

mod manual;
mod moddialog;
mod mymods;
mod packs;
mod search;
mod settings;
mod setup;
pub mod theme;
pub mod widgets;

use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Stroke};
use legacy_mod_manager_lib::config::{app_dir, read_json, write_json, Mode, Settings};
use legacy_mod_manager_lib::loaders::{InstalledVersion, Loader};
use legacy_mod_manager_lib::modpacks::apply::ActiveState;
use legacy_mod_manager_lib::modpacks::{Modpack, Target};
use legacy_mod_manager_lib::services::{self as svc, update::UpdateInfo, Progress};
use serde::{Deserialize, Serialize};
use theme::{Palette, ThemePref};
use widgets::{button, icon, muted, Job, Kind, Res};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    Search,
    Mods,
    Packs,
    Manual,
    Settings,
}

/// Préférences de l'interface (thème, cible choisie), gardées dans `ui.json`.
#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Prefs {
    pub theme: ThemePref,
    pub auto_update: bool,
    pub mc: String,
    pub loader: Option<Loader>,
    pub pack: Option<String>,
}

impl Default for Prefs {
    fn default() -> Self {
        Self {
            theme: ThemePref::System,
            auto_update: true,
            mc: String::new(),
            loader: None,
            pack: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ToastKind {
    Ok,
    Err,
    Info,
}

pub struct Toast {
    kind: ToastKind,
    text: String,
    until: f64,
}

/// Version de Minecraft + loader visés, et modpack éventuel.
pub struct Filters {
    pub mc: String,
    pub loader: Option<Loader>,
    pub pack: Option<Modpack>,
}

/// Fenêtres de dialogue (une seule à la fois).
pub enum Dialog {
    Mod(Box<moddialog::ModDialog>),
    Confirm {
        title: String,
        text: String,
        ok: String,
        danger: bool,
        action: Confirm,
    },
    Prompt {
        title: String,
        label: String,
        value: String,
        action: PromptAction,
    },
    NewPack(Box<packs::NewPack>),
    Play(Box<packs::Play>),
    Export(String),
    LoaderHelp(Loader, String),
    Manual {
        name: String,
        file: String,
        url: String,
    },
}

pub enum Confirm {
    DeletePack(String),
    Restore,
    DeleteMod(Target, String),
    Import(String),
    AddJars,
}

pub enum PromptAction {
    Rename(String),
    Duplicate(String),
}

/// État commun lu et modifié par toutes les vues.
pub struct Core {
    pub client: reqwest::Client,
    pub progress: Progress,
    pub settings: Settings,
    pub installed: Vec<InstalledVersion>,
    pub packs: Vec<Modpack>,
    pub active: Option<ActiveState>,
    pub prefs: Prefs,
    pub p: Palette,
    pub toasts: Vec<Toast>,
    pub dialog: Option<Dialog>,
    pub goto: Option<View>,
    /// Vrai quand la liste « Mes mods » doit être relue.
    pub mods_dirty: bool,
    now: f64,
}

impl Core {
    pub fn refresh(&mut self) {
        self.settings = svc::settings::get_settings();
        self.installed = svc::settings::list_installed_versions().unwrap_or_default();
        self.packs = svc::modpacks::list_modpacks().unwrap_or_default();
        self.active = svc::modpacks::get_active_modpack().unwrap_or(None);
        if !self
            .packs
            .iter()
            .any(|p| Some(&p.name) == self.prefs.pack.as_ref())
        {
            self.prefs.pack = self.packs.first().map(|p| p.name.clone());
        }
        self.mods_dirty = true;
    }

    pub fn toast(&mut self, kind: ToastKind, text: impl Into<String>) {
        let secs = if kind == ToastKind::Info { 8.0 } else { 6.0 };
        self.toasts.push(Toast {
            kind,
            text: text.into(),
            until: self.now + secs,
        });
    }
    pub fn ok(&mut self, t: impl Into<String>) {
        self.toast(ToastKind::Ok, t)
    }
    pub fn err(&mut self, t: impl Into<String>) {
        self.toast(ToastKind::Err, t)
    }
    pub fn info(&mut self, t: impl Into<String>) {
        self.toast(ToastKind::Info, t)
    }

    pub fn save_prefs(&self) {
        if let Ok(dir) = app_dir() {
            let _ = write_json(&dir.join("ui.json"), &self.prefs);
        }
    }

    pub fn selected_pack(&self) -> Option<&Modpack> {
        self.packs
            .iter()
            .find(|p| Some(&p.name) == self.prefs.pack.as_ref())
    }

    pub fn filters(&self) -> Filters {
        match (self.settings.mode == Mode::Modpack)
            .then(|| self.selected_pack())
            .flatten()
        {
            Some(pack) => Filters {
                mc: pack.mc_version.clone(),
                loader: Some(pack.loader),
                pack: Some(pack.clone()),
            },
            None => Filters {
                mc: self.prefs.mc.clone(),
                loader: self.prefs.loader,
                pack: None,
            },
        }
    }

    pub fn target(&self) -> Target {
        match self.filters().pack {
            Some(p) => Target {
                kind: "modpack".into(),
                modpack: Some(p.name),
            },
            None => Target {
                kind: "mods".into(),
                modpack: None,
            },
        }
    }

    pub fn open_url(&mut self, url: &str) {
        if let Err(e) = svc::settings::open_external(url) {
            self.err(e.to_string());
        }
    }

    pub fn open_folder(&mut self, which: &str, pack: Option<&str>) {
        if let Err(e) = svc::settings::open_folder(which, pack) {
            self.err(e.to_string());
        }
    }

    pub fn launch_launcher(&mut self) {
        if let Err(e) = svc::settings::launch_launcher() {
            self.err(e.to_string());
        }
    }

    pub fn confirm(
        &mut self,
        title: &str,
        text: impl Into<String>,
        ok: &str,
        danger: bool,
        action: Confirm,
    ) {
        self.dialog = Some(Dialog::Confirm {
            title: title.into(),
            text: text.into(),
            ok: ok.into(),
            danger,
            action,
        });
    }

    pub fn has_cf_key(&self) -> bool {
        !self.settings.curseforge_key.trim().is_empty()
    }
}

pub struct App {
    core: Core,
    view: View,
    applied_dark: Option<bool>,
    search: search::Search,
    mymods: mymods::MyMods,
    manual: manual::Manual,
    settings: Option<settings::Form>,
    setup: Option<setup::Setup>,
    update: Option<UpdateInfo>,
    update_check: Option<Job<Res<Option<UpdateInfo>>>>,
    update_install: Option<Job<Res<()>>>,
    hide_update: bool,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        egui_extras::install_image_loaders(&cc.egui_ctx);
        theme::install_fonts(&cc.egui_ctx);
        let saved: Option<Prefs> = app_dir()
            .ok()
            .and_then(|d| read_json(&d.join("ui.json")).ok().flatten());
        // Premier lancement de la version native : on reprend le thème choisi dans l'ancienne version.
        let first_run = saved.is_none();
        let prefs = saved.unwrap_or_else(|| Prefs {
            theme: theme::legacy_theme(),
            ..Prefs::default()
        });
        let ctx = cc.egui_ctx.clone();
        let mut core = Core {
            client: legacy_mod_manager_lib::sources::build_client(),
            progress: Progress::new(move || ctx.request_repaint()),
            settings: Settings::default(),
            installed: vec![],
            packs: vec![],
            active: None,
            prefs,
            p: theme::DARK,
            toasts: vec![],
            dialog: None,
            goto: None,
            mods_dirty: true,
            now: 0.0,
        };
        core.refresh();
        if first_run {
            core.save_prefs(); // la reprise ne se fait qu'une fois
        }
        let setup = (!core.settings.setup_done).then(|| setup::Setup::new(&core));
        let update_check = core.prefs.auto_update.then(|| {
            let client = core.client.clone();
            Job::spawn(&cc.egui_ctx, async move {
                widgets::res(svc::update::check_update(&client).await)
            })
        });
        Self {
            core,
            view: View::Search,
            applied_dark: None,
            search: search::Search::default(),
            mymods: mymods::MyMods::default(),
            manual: manual::Manual::default(),
            settings: None,
            setup,
            update: None,
            update_check,
            update_install: None,
            hide_update: false,
        }
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        let dark = match self.core.prefs.theme {
            ThemePref::Dark => true,
            ThemePref::Light => false,
            ThemePref::System => ctx.system_theme().is_none_or(|t| t == egui::Theme::Dark),
        };
        if self.applied_dark != Some(dark) {
            self.core.p = if dark { theme::DARK } else { theme::LIGHT };
            theme::apply(ctx, &self.core.p);
            self.applied_dark = Some(dark);
        }
    }

    fn nav(&mut self, ui: &mut egui::Ui) {
        let p = self.core.p;
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.add(widgets::logo());
            ui.spacing_mut().item_spacing.x = 5.0;
            ui.label(RichText::new("Legacy").font(theme::title(19.0)));
            ui.label(
                RichText::new("Mods")
                    .font(theme::title(19.0))
                    .color(p.accent_text),
            );
        });
        ui.add_space(14.0);
        let items = [
            (View::Search, "search", "Rechercher"),
            (View::Mods, "mods", "Mes mods"),
            (View::Packs, "packs", "Modpacks"),
            (View::Manual, "add", "Ajouter manuellement"),
            (View::Settings, "settings", "Réglages"),
        ];
        for (v, ico, label) in items {
            let sel = self.view == v;
            let fg = if sel { p.text } else { p.text2 };
            let b = egui::Button::image_and_text(
                widgets::icon_image(ico, 18.0, if sel { p.accent_text } else { p.text2 }),
                RichText::new(label).color(fg).strong(),
            )
            .fill(if sel {
                p.accent_soft
            } else {
                Color32::TRANSPARENT
            })
            .stroke(if sel {
                Stroke::new(1.0, p.accent_text.gamma_multiply(0.5))
            } else {
                Stroke::NONE
            })
            .corner_radius(CornerRadius::same(14))
            .wrap_mode(egui::TextWrapMode::Extend)
            .min_size(egui::vec2(ui.available_width(), 40.0));
            if ui.add(b).clicked() {
                self.go(v);
            }
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.add_space(4.0);
            if !self.core.settings.launcher_path.trim().is_empty() {
                let b = egui::Button::image_and_text(
                    widgets::icon_image("rocket", 16.0, p.text),
                    RichText::new("Ouvrir Legacy Launcher").strong(),
                )
                .fill(p.glass)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(theme::R_PILL))
                .wrap_mode(egui::TextWrapMode::Extend)
                .min_size(egui::vec2(ui.available_width(), 38.0));
                if ui.add(b).clicked() {
                    self.core.launch_launcher();
                }
            }
            let mode = if self.core.settings.mode == Mode::Modpack {
                "Mode modpack"
            } else {
                "Mode manuel"
            };
            ui.label(muted(&p, mode).size(12.0));
        });
    }

    fn go(&mut self, v: View) {
        if v == View::Settings {
            self.settings = Some(settings::Form::new(&self.core.settings));
        }
        if v == View::Mods {
            self.core.mods_dirty = true;
        }
        self.view = v;
    }

    fn toasts(&mut self, ctx: &egui::Context) {
        let now = self.core.now;
        self.core.toasts.retain(|t| t.until > now);
        let p = self.core.p;
        let show_update = self.update.is_some() && !self.hide_update;
        if self.core.toasts.is_empty() && !show_update {
            return;
        }
        egui::Area::new(egui::Id::unique("toasts"))
            .anchor(egui::Align2::RIGHT_BOTTOM, egui::vec2(-18.0, -18.0))
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                ui.set_max_width(380.0);
                for t in &self.core.toasts {
                    let (ico, c) = match t.kind {
                        ToastKind::Ok => ("ok", p.ok),
                        ToastKind::Err => ("warn", p.err),
                        ToastKind::Info => ("info", p.accent_text),
                    };
                    toast_frame(&p, c).show(ui, |ui| {
                        ui.horizontal_top(|ui| {
                            icon(ui, ico, 20.0, c);
                            ui.add(egui::Label::new(RichText::new(&t.text).color(p.text)).wrap());
                        });
                    });
                }
                if let (Some(info), true) = (&self.update, show_update) {
                    let installing = self.update_install.is_some();
                    let mut later = false;
                    let mut go = false;
                    toast_frame(&p, p.accent_text).show(ui, |ui| {
                        ui.horizontal(|ui| {
                            icon(ui, "download", 20.0, p.accent_text);
                            ui.label(format!("Version {} disponible.", info.version));
                        });
                        ui.horizontal(|ui| {
                            ui.add_enabled_ui(!installing, |ui| {
                                later = button(ui, &p, Kind::Ghost, None, "Plus tard").clicked();
                                go = button(
                                    ui,
                                    &p,
                                    Kind::Primary,
                                    None,
                                    if installing {
                                        "Téléchargement…"
                                    } else {
                                        "Mettre à jour"
                                    },
                                )
                                .clicked();
                            });
                        });
                    });
                    if later {
                        self.hide_update = true;
                    }
                    if go {
                        let client = self.core.client.clone();
                        self.update_install = Some(Job::spawn(ctx, async move {
                            widgets::res(svc::update::install_update(&client).await)
                        }));
                    }
                }
            });
        if let Some(next) = self.core.toasts.iter().map(|t| t.until).reduce(f64::min) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64((next - now).max(0.1)));
        }
    }

    fn poll_update(&mut self, ctx: &egui::Context) {
        // Hors ligne ou limite GitHub : pas de bruit au démarrage.
        if let Some(Ok(u)) = widgets::take(&mut self.update_check) {
            self.update = u;
        }
        if let Some(r) = widgets::take(&mut self.update_install) {
            match r {
                // L'installeur prend le relais : on ferme proprement pour libérer les fichiers.
                Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                Err(e) => self.core.err(e),
            }
        }
    }

    /// Exécute l'action d'une confirmation acceptée.
    fn run_confirm(&mut self, ctx: &egui::Context, action: Confirm) {
        let c = &mut self.core;
        match action {
            Confirm::DeletePack(name) => match svc::modpacks::delete_modpack(name) {
                Ok(()) => c.refresh(),
                Err(e) => c.err(e.to_string()),
            },
            Confirm::Restore => packs::restore(c, ctx),
            Confirm::DeleteMod(t, file) => match svc::mods::delete_mod(t, file) {
                Ok(()) => c.mods_dirty = true,
                Err(e) => c.err(e.to_string()),
            },
            Confirm::Import(path) => packs::import(c, ctx, path),
            Confirm::AddJars => self.manual.add(&mut self.core, ctx, true),
        }
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.core.dialog.take() else {
            return;
        };
        let p = self.core.p;
        let frame = egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(theme::R_PANEL))
            .inner_margin(Margin::same(22));
        let mut keep = true;
        let mut confirmed = false;
        let wide = matches!(
            dialog,
            Dialog::Mod(_) | Dialog::NewPack(_) | Dialog::Play(_)
        );
        let resp = egui::Modal::new(egui::Id::unique("dialog"))
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                let width = if wide { 600.0 } else { 440.0 };
                ui.set_width(width);
                ui.set_max_width(width);
                match &mut dialog {
                    Dialog::Mod(d) => keep = d.ui(ui, &mut self.core),
                    Dialog::NewPack(d) => keep = d.ui(ui, &mut self.core),
                    Dialog::Play(d) => keep = d.ui(ui, &mut self.core),
                    Dialog::Export(name) => keep = packs::export_ui(ui, &mut self.core, name),
                    Dialog::LoaderHelp(l, mc) => keep = loader_help_ui(ui, &mut self.core, *l, mc),
                    Dialog::Manual { name, file, url } => {
                        keep = manual_dl_ui(ui, &mut self.core, name, file, url, &mut self.view)
                    }
                    Dialog::Prompt {
                        title,
                        label,
                        value,
                        action,
                    } => {
                        ui.label(RichText::new(title.as_str()).font(theme::title(20.0)));
                        ui.label(muted(&p, label.as_str()));
                        let r = widgets::text_field(ui, value, "");
                        r.request_focus();
                        let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                        ui.horizontal(|ui| {
                            widgets::right(ui, |ui| {
                                if button(ui, &p, Kind::Primary, None, "Valider").clicked() || enter
                                {
                                    let v = value.trim().to_string();
                                    let res = match action {
                                        PromptAction::Rename(old) => {
                                            svc::modpacks::rename_modpack(old.clone(), v)
                                        }
                                        PromptAction::Duplicate(src) => {
                                            svc::modpacks::duplicate_modpack(src.clone(), v)
                                        }
                                    };
                                    match res {
                                        Ok(()) => {
                                            self.core.refresh();
                                            keep = false;
                                        }
                                        Err(e) => self.core.err(e.to_string()),
                                    }
                                }
                                if button(ui, &p, Kind::Ghost, None, "Annuler").clicked() {
                                    keep = false;
                                }
                            });
                        });
                    }
                    Dialog::Confirm {
                        title,
                        text,
                        ok,
                        danger,
                        ..
                    } => {
                        ui.label(RichText::new(title.as_str()).font(theme::title(20.0)));
                        ui.label(text.as_str());
                        ui.add_space(6.0);
                        widgets::right(ui, |ui| {
                            let kind = if *danger { Kind::Danger } else { Kind::Primary };
                            if button(ui, &p, kind, None, ok).clicked() {
                                keep = false;
                                confirmed = true;
                            }
                            if button(ui, &p, Kind::Ghost, None, "Annuler").clicked() {
                                keep = false;
                            }
                        });
                    }
                }
            });
        let escape = resp.should_close() && !matches!(&dialog, Dialog::Mod(d) if d.busy());
        if confirmed {
            if let Dialog::Confirm { action, .. } = dialog {
                self.run_confirm(ctx, action);
            }
            return;
        }
        if keep && !escape && self.core.dialog.is_none() {
            self.core.dialog = Some(dialog);
        }
    }
}

fn toast_frame(p: &Palette, accent: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, accent.gamma_multiply(0.6)))
        .corner_radius(CornerRadius::same(theme::R_CARD))
        .inner_margin(Margin::symmetric(16, 12))
        .shadow(egui::Shadow {
            offset: [0, 8],
            blur: 24,
            spread: 0,
            color: Color32::from_black_alpha(90),
        })
}

fn loader_help_ui(ui: &mut egui::Ui, c: &mut Core, l: Loader, mc: &str) -> bool {
    let p = c.p;
    let name = widgets::loader_name(l.id());
    ui.label(
        RichText::new(format!("Installer {name} pour Minecraft {mc}")).font(theme::title(20.0)),
    );
    ui.label(format!(
        "{name} n'est pas encore installé pour la {mc} dans Legacy Launcher. Voici comment faire :"
    ));
    let dir = if c.settings.minecraft_dir.is_empty() {
        "(voir Réglages)".to_string()
    } else {
        c.settings.minecraft_dir.clone()
    };
    for (i, s) in [
        "Ouvre le site officiel (bouton ci-dessous) et télécharge l'installeur.".to_string(),
        format!("Lance-le et choisis Minecraft {mc} (et la dernière version de {name})."),
        format!("Indique le même dossier de jeu que Legacy Launcher : {dir}."),
        "Relance Legacy Launcher : la nouvelle version apparaît dans la liste des versions."
            .to_string(),
    ]
    .iter()
    .enumerate()
    {
        ui.label(format!("{}. {s}", i + 1));
    }
    let mut keep = true;
    widgets::right(ui, |ui| {
        if button(
            ui,
            &p,
            Kind::Primary,
            Some("external"),
            &format!("Ouvrir le site de {name}"),
        )
        .clicked()
        {
            c.open_url(widgets::loader_site(l));
        }
        if button(ui, &p, Kind::Ghost, None, "Fermer").clicked() {
            keep = false;
        }
    });
    keep
}

fn manual_dl_ui(
    ui: &mut egui::Ui,
    c: &mut Core,
    name: &str,
    file: &str,
    url: &str,
    view: &mut View,
) -> bool {
    let p = c.p;
    ui.label(RichText::new("Téléchargement manuel requis").font(theme::title(20.0)));
    ui.label(format!("L'auteur de « {name} » interdit le téléchargement par des outils tiers. Il faut récupérer le fichier toi-même :"));
    ui.label("1. Ouvre la page du mod (bouton ci-dessous) et télécharge le fichier.");
    ui.label(format!("2. Le fichier s'appelle {file}."));
    ui.label("3. Reviens ici, onglet « Ajouter manuellement », et glisse le fichier dans la zone prévue.");
    let mut keep = true;
    widgets::right(ui, |ui| {
        if button(
            ui,
            &p,
            Kind::Primary,
            Some("external"),
            "Ouvrir la page du mod",
        )
        .clicked()
        {
            c.open_url(url);
        }
        if button(
            ui,
            &p,
            Kind::Normal,
            None,
            "Aller à « Ajouter manuellement »",
        )
        .clicked()
        {
            *view = View::Manual;
            keep = false;
        }
    });
    keep
}

impl eframe::App for App {
    /// Appelée même quand la fenêtre est cachée : la fin d'une mise à jour n'attend pas un affichage.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_update(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.core.now = ctx.input(|i| i.time);
        self.apply_theme(&ctx);
        let p = self.core.p;
        theme::paint_background(ui.painter(), ui.max_rect(), &p);

        if let Some(setup) = &mut self.setup {
            if setup.ui(ui, &mut self.core) {
                self.setup = None;
            }
            self.toasts(&ctx);
            return;
        }

        if let Some(v) = self.core.goto.take() {
            self.go(v);
        }
        egui::Panel::left("nav")
            .exact_size(236.0)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.glass)
                    .stroke(Stroke::new(1.0, p.border))
                    .corner_radius(CornerRadius::same(theme::R_PANEL))
                    .inner_margin(Margin::same(12))
                    .outer_margin(Margin::same(14)),
            )
            .show(ui, |ui| self.nav(ui));
        egui::CentralPanel::no_frame().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    egui::Frame::new()
                        .inner_margin(Margin {
                            left: 4,
                            right: 18,
                            top: 14,
                            bottom: 40,
                        })
                        .show(ui, |ui| match self.view {
                            View::Search => self.search.ui(ui, &mut self.core),
                            View::Mods => self.mymods.ui(ui, &mut self.core),
                            View::Packs => packs::ui(ui, &mut self.core),
                            View::Manual => self.manual.ui(ui, &mut self.core),
                            View::Settings => {
                                let form = self.settings.get_or_insert_with(|| {
                                    settings::Form::new(&self.core.settings)
                                });
                                settings::ui(ui, &mut self.core, form);
                            }
                        });
                });
        });
        // Fichiers glissés dans la fenêtre : on les envoie à « Ajouter manuellement ».
        let dropped: Vec<String> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_string_lossy().into_owned())
                .collect()
        });
        if !dropped.is_empty() {
            self.view = View::Manual;
            self.manual.handle(&mut self.core, &ctx, dropped);
        }
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            egui::Area::new(egui::Id::unique("drop-hint"))
                .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -30.0))
                .order(egui::Order::Foreground)
                .show(&ctx, |ui| {
                    toast_frame(&p, p.accent).show(ui, |ui| {
                        ui.label(RichText::new("Dépose tes fichiers ici").font(theme::title(16.0)))
                    });
                });
        }
        packs::poll_jobs(&mut self.core);
        self.dialogs(&ctx);
        self.toasts(&ctx);
        #[cfg(debug_assertions)]
        self.shots_tick(&ctx);
    }
}

/// Mode capture (version de développement seulement) : `LMM_SHOTS=<dossier>` parcourt les écrans,
/// enregistre une capture PNG de chacun puis ferme l'appli. Ne modifie aucun réglage.
#[cfg(debug_assertions)]
mod shots {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;

    pub struct Shots {
        pub dir: std::path::PathBuf,
        pub step: usize,
        pub next_at: f64,
        pub saved: Arc<AtomicUsize>,
    }

    impl Shots {
        pub fn from_env() -> Option<Self> {
            let dir = std::path::PathBuf::from(std::env::var_os("LMM_SHOTS")?);
            let _ = std::fs::create_dir_all(&dir);
            Some(Self {
                dir,
                step: 0,
                next_at: 2.0,
                saved: Arc::default(),
            })
        }

        pub fn save(&self, ctx: &eframe::egui::Context, name: &str) {
            let path = self.dir.join(format!("{name}.png"));
            let saved = self.saved.clone();
            let ctx2 = ctx.clone();
            ctx.request_screenshot(move |img| {
                let [w, h] = img.resolution();
                let bytes: Vec<u8> = img.pixels().iter().flat_map(|c| c.to_array()).collect();
                if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                    let _ = buf.save(&path);
                }
                saved.fetch_add(1, Ordering::SeqCst);
                ctx2.request_repaint();
            });
        }
    }
}

#[cfg(debug_assertions)]
impl App {
    fn shots_tick(&mut self, ctx: &egui::Context) {
        thread_local! {
            static SHOTS: std::cell::RefCell<Option<shots::Shots>> = std::cell::RefCell::new(shots::Shots::from_env());
        }
        SHOTS.with(|cell| {
            let mut guard = cell.borrow_mut();
            let Some(s) = guard.as_mut() else { return };
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
            if self.core.now < s.next_at {
                return;
            }
            // Chaque étape : préparer l'écran, attendre, capturer.
            let steps: &[(&str, f64)] = &[
                ("prep-search", 0.0),
                ("01-recherche", 6.0),
                ("prep-dialog", 0.0),
                ("02-fiche-mod", 4.0),
                ("prep-packs", 0.0),
                ("03-modpacks", 1.5),
                ("prep-mods", 0.0),
                ("04-mes-mods", 2.0),
                ("prep-manual", 0.0),
                ("05-ajout-manuel", 1.5),
                ("prep-settings", 0.0),
                ("06-reglages", 1.5),
                ("prep-light", 0.0),
                ("07-clair-recherche", 2.0),
                ("prep-newpack", 0.0),
                ("08-nouveau-modpack", 1.5),
                ("end", 2.0),
            ];
            let Some(&(name, wait)) = steps.get(s.step) else {
                return;
            };
            match name {
                "prep-search" => {
                    self.view = View::Search;
                    self.search.demo(&mut self.core, ctx, "sodium");
                }
                "prep-dialog" => {
                    if let Some(hit) = self.search.first_hit() {
                        search::open_mod(&mut self.core, hit);
                    }
                }
                "prep-packs" => {
                    self.core.dialog = None;
                    self.go(View::Packs);
                }
                "prep-mods" => self.go(View::Mods),
                "prep-manual" => self.go(View::Manual),
                "prep-settings" => self.go(View::Settings),
                "prep-light" => {
                    self.core.prefs.theme = ThemePref::Light; // non enregistré
                    self.go(View::Search);
                }
                "prep-newpack" => {
                    self.core.dialog =
                        Some(Dialog::NewPack(Box::new(packs::NewPack::new(&self.core))));
                }
                "end" => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                shot => s.save(ctx, shot),
            }
            s.step += 1;
            let next = steps.get(s.step).map(|x| x.1).unwrap_or(0.0);
            s.next_at = self.core.now
                + if name.starts_with("prep") {
                    next
                } else {
                    wait.max(0.8)
                };
        });
    }
}
