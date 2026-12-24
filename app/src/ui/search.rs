//! « Rechercher des mods » : cible (modpack ou version + loader), barre de recherche, résultats.

use super::widgets::{self as w, button, Job, Kind, Res};
use super::{moddialog, Core, Dialog, View};
use eframe::egui::{self, RichText};
use legacy_mod_manager_lib::config::Mode;
use legacy_mod_manager_lib::services as svc;
use legacy_mod_manager_lib::sources::{ModHit, SearchQuery, SourceId};

const PAGE: u32 = 20;

/// (ajout à la liste existante ?, un résultat par source).
type SearchResult = (bool, Vec<Res<Vec<ModHit>>>);

#[derive(Clone, Copy, PartialEq)]
enum Src {
    All,
    Modrinth,
    Curseforge,
}

pub struct Search {
    query: String,
    src: Src,
    hits: Vec<ModHit>,
    offset: u32,
    job: Option<Job<SearchResult>>,
    searched: bool,
    last_page: usize,
}

impl Default for Search {
    fn default() -> Self {
        Self {
            query: String::new(),
            src: Src::All,
            hits: vec![],
            offset: 0,
            job: None,
            searched: false,
            last_page: 0,
        }
    }
}

impl Search {
    /// Pour le mode capture : lance une recherche.
    #[cfg(debug_assertions)]
    pub fn demo(&mut self, c: &mut Core, ctx: &egui::Context, q: &str) {
        self.query = q.into();
        self.run(c, ctx, false);
    }

    #[cfg(debug_assertions)]
    pub fn first_hit(&self) -> Option<ModHit> {
        self.hits.first().cloned()
    }

    fn run(&mut self, c: &mut Core, ctx: &egui::Context, append: bool) {
        let f = c.filters();
        if c.settings.mode == Mode::Modpack && f.pack.is_none() {
            return c.err("Choisis ou crée d'abord un modpack.");
        }
        if self.src == Src::Curseforge && !c.has_cf_key() {
            return c.info("CurseForge est désactivé : ajoute ta clé API dans Réglages (le README explique comment l'obtenir).");
        }
        let sources = match self.src {
            Src::All if c.has_cf_key() => vec![SourceId::Modrinth, SourceId::Curseforge],
            Src::All | Src::Modrinth => vec![SourceId::Modrinth],
            Src::Curseforge => vec![SourceId::Curseforge],
        };
        self.offset = if append { self.offset + PAGE } else { 0 };
        let (client, query, offset) =
            (c.client.clone(), self.query.trim().to_string(), self.offset);
        let mc = (!f.mc.is_empty()).then_some(f.mc);
        self.job = Some(Job::spawn(ctx, async move {
            let mut out = vec![];
            for s in sources {
                let q = SearchQuery {
                    query: query.clone(),
                    mc_version: mc.clone(),
                    loader: None,
                    offset,
                };
                out.push(w::res(svc::mods::search_mods(&client, s, q).await));
            }
            (append, out)
        }));
    }

    fn poll(&mut self, c: &mut Core) {
        let Some((append, lists)) = w::take(&mut self.job) else {
            return;
        };
        let mut ok = vec![];
        for r in lists {
            match r {
                Ok(l) => ok.push(l),
                Err(e) => c.err(e),
            }
        }
        // Résultats des deux sources entrelacés.
        let mut merged = vec![];
        for i in 0..ok.iter().map(Vec::len).max().unwrap_or(0) {
            for l in &ok {
                if let Some(h) = l.get(i) {
                    merged.push(h.clone());
                }
            }
        }
        self.last_page = merged.len();
        if append {
            self.hits.extend(merged);
        } else {
            self.hits = merged;
        }
        self.searched = true;
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, c: &mut Core) {
        self.poll(c);
        let p = c.p;
        let ctx = ui.ctx().clone();
        w::h1(ui, "Rechercher des mods");
        if target_panel(ui, c, self.hits.iter().map(|h| &h.loaders).collect()) && self.searched {
            self.run(c, &ctx, false);
        }
        ui.add_space(4.0);

        // Barre de recherche.
        let mut go = false;
        egui::Frame::new()
            .fill(p.glass)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(egui::CornerRadius::same(super::theme::R_PILL))
            .inner_margin(egui::Margin::symmetric(16, 8))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    w::icon(ui, "search", 20.0, p.text2);
                    let right = 330.0;
                    let r = ui.add_sized(
                        [ui.available_width() - right, 36.0],
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Rechercher un mod (ex. Sodium, JEI, Create…)")
                            .frame(egui::Frame::NONE)
                            .align(egui::Align2::LEFT_CENTER),
                    );
                    if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        go = true;
                    }
                    egui::ComboBox::from_id_salt("source")
                        .width(170.0)
                        .selected_text(match self.src {
                            Src::All => "Toutes les sources",
                            Src::Modrinth => "Modrinth",
                            Src::Curseforge => "CurseForge",
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.src, Src::All, "Toutes les sources");
                            ui.selectable_value(&mut self.src, Src::Modrinth, "Modrinth");
                            ui.selectable_value(&mut self.src, Src::Curseforge, "CurseForge");
                        });
                    if button(ui, &p, Kind::Primary, None, "Rechercher").clicked() {
                        go = true;
                    }
                });
            });
        if go {
            self.run(c, &ctx, false);
        }
        if !c.has_cf_key() {
            ui.horizontal(|ui| {
                ui.label(w::muted(&p, "CurseForge est désactivé (clé API absente)."));
                if ui.link("Ajouter une clé").clicked() {
                    c.goto = Some(View::Settings);
                }
            });
        }
        ui.add_space(6.0);

        if self.job.is_some() && self.hits.is_empty() {
            for _ in 0..4 {
                w::skeleton(ui, &p, 96.0);
            }
            return;
        }
        if self.hits.is_empty() {
            if self.searched {
                w::empty_state(
                    ui,
                    &p,
                    "inbox",
                    "Aucun résultat",
                    "Essaie un autre nom, ou change la source.",
                );
            } else {
                w::empty_state(
                    ui,
                    &p,
                    "search",
                    "Cherche ton premier mod",
                    "Tape un nom (Sodium, JEI, Create…) puis appuie sur Entrée.",
                );
            }
            return;
        }
        let loader = c.filters().loader.map(|l| l.id());
        let compatible = |h: &ModHit| {
            loader.is_none_or(|l| h.loaders.is_empty() || h.loaders.iter().any(|x| x == l))
        };
        let mut order: Vec<&ModHit> = self.hits.iter().collect();
        order.sort_by_key(|h| !compatible(h));
        let mut open: Option<ModHit> = None;
        for hit in order {
            let ok = compatible(hit);
            let resp = ui
                .scope(|ui| {
                    if !ok {
                        ui.set_opacity(0.5);
                    }
                    hit_card(ui, c, hit, loader, ok)
                })
                .inner;
            if ok && resp.clicked() {
                open = Some(hit.clone());
            }
        }
        if let Some(h) = open {
            open_mod(c, h);
        }
        ui.vertical_centered(|ui| {
            if self.job.is_some() {
                ui.label(w::muted(&p, "Recherche…"));
            } else if self.last_page > 0 {
                if button(ui, &p, Kind::Normal, None, "Charger plus").clicked() {
                    self.run(c, &ctx, true);
                }
            } else {
                ui.label(w::muted(&p, "Fin des résultats."));
            }
        });
    }
}

pub fn open_mod(c: &mut Core, hit: ModHit) {
    if c.settings.mode == Mode::Modpack && c.filters().pack.is_none() {
        return c.err("Choisis ou crée d'abord un modpack.");
    }
    c.dialog = Some(Dialog::Mod(Box::new(moddialog::ModDialog::new(c, hit))));
}

fn hit_card(
    ui: &mut egui::Ui,
    c: &Core,
    hit: &ModHit,
    loader: Option<&str>,
    ok: bool,
) -> egui::Response {
    let p = c.p;
    w::card(ui, &p, false, &hit.name, |ui| {
        ui.horizontal_top(|ui| {
            match &hit.icon_url {
                Some(url) => {
                    ui.add(
                        egui::Image::new(url.as_str())
                            .fit_to_exact_size(egui::vec2(60.0, 60.0))
                            .corner_radius(14),
                    );
                }
                None => {
                    let (r, _) =
                        ui.allocate_exact_size(egui::vec2(60.0, 60.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 14, p.glass_hover);
                }
            }
            ui.vertical(|ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(&hit.name).font(super::theme::title(16.0)));
                    w::source_badge(ui, &p, hit.source.as_str());
                    if !hit.author.is_empty() {
                        ui.label(w::muted(&p, format!("par {}", hit.author)));
                    }
                });
                ui.add(egui::Label::new(w::muted(&p, &hit.description)).wrap());
                ui.horizontal_wrapped(|ui| {
                    for l in &hit.loaders {
                        w::loader_badge(ui, &p, l, Some(l.as_str()) == loader);
                    }
                    ui.label(w::muted(
                        &p,
                        format!("{} téléchargements", w::fmt_num(hit.downloads)),
                    ));
                });
                if let (false, Some(l)) = (ok, loader) {
                    let avail: Vec<&str> = hit.loaders.iter().map(|x| w::loader_name(x)).collect();
                    ui.label(
                        RichText::new(format!(
                            "Ce mod n'existe pas pour {} (disponible : {}).",
                            w::loader_name(l),
                            avail.join(", ")
                        ))
                        .color(p.warn),
                    );
                }
            });
        });
    })
}

/// Panneau « modpack » (mode modpack) ou « version + loader » (mode manuel). Renvoie vrai si la cible a changé.
pub fn target_panel(ui: &mut egui::Ui, c: &mut Core, hits: Vec<&Vec<String>>) -> bool {
    let p = c.p;
    let mut changed = false;
    w::panel(ui, &p, |ui| {
        if c.settings.mode == Mode::Modpack {
            if c.packs.is_empty() {
                ui.label(
                    "Tu es en mode modpack : crée d'abord un modpack pour y ajouter des mods.",
                );
                if button(ui, &p, Kind::Primary, Some("plus"), "Créer un modpack").clicked() {
                    c.goto = Some(View::Packs);
                }
                return;
            }
            ui.horizontal_wrapped(|ui| {
                ui.label(w::muted(&p, "Modpack :"));
                let current = c.prefs.pack.clone().unwrap_or_default();
                egui::ComboBox::from_id_salt("pack")
                    .selected_text(&current)
                    .show_ui(ui, |ui| {
                        for pk in &c.packs {
                            if ui.selectable_label(pk.name == current, &pk.name).clicked() {
                                c.prefs.pack = Some(pk.name.clone());
                                changed = true;
                            }
                        }
                    });
                if let Some(pk) = c.selected_pack() {
                    w::badge(ui, &p, &format!("Minecraft {}", pk.mc_version), None, false);
                    w::loader_badge(ui, &p, pk.loader.id(), true);
                    ui.label(w::muted(&p, "fixés par le modpack"));
                }
            });
        } else {
            w::h3(ui, "Quel mod loader veux-tu utiliser ?");
            ui.horizontal(|ui| {
                ui.label(w::muted(&p, "Version de Minecraft :"));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut c.prefs.mc)
                        .hint_text("ex. 1.20.1")
                        .desired_width(120.0),
                );
                if r.lost_focus() {
                    changed = true;
                }
                egui::ComboBox::from_id_salt("mc-list")
                    .selected_text("Choisir")
                    .width(90.0)
                    .show_ui(ui, |ui| {
                        let mut seen = vec![];
                        for v in c
                            .installed
                            .iter()
                            .map(|v| v.mc_version.clone())
                            .chain(w::COMMON_MC.iter().map(|s| s.to_string()))
                        {
                            if !seen.contains(&v)
                                && ui.selectable_label(c.prefs.mc == v, &v).clicked()
                            {
                                c.prefs.mc = v.clone();
                                changed = true;
                            }
                            seen.push(v);
                        }
                    });
            });
            let mc = c.prefs.mc.clone();
            if w::loader_cards(ui, &p, &mut c.prefs.loader, &mc) {
                changed = true;
            }
            if button(
                ui,
                &p,
                Kind::Normal,
                Some("sparkles"),
                "Je ne sais pas, choisis pour moi",
            )
            .clicked()
            {
                let (l, why) = w::recommend(&mc, hits);
                c.prefs.loader = Some(l);
                c.info(why);
                changed = true;
            }
            w::help_loader(ui, &p);
        }
        let f = c.filters();
        if let Some(l) = f.loader {
            let installed = c
                .installed
                .iter()
                .any(|v| v.loader == Some(l) && v.mc_version == f.mc);
            if !f.mc.is_empty() && !c.installed.is_empty() && !installed {
                let mut help = false;
                w::warn_box(ui, &p, |ui| {
                    ui.label(format!(
                        "{} pour Minecraft {} ne semble pas installé dans Legacy Launcher.",
                        w::loader_name(l.id()),
                        f.mc
                    ));
                    help = button(ui, &p, Kind::Normal, None, "Comment l'installer ?").clicked();
                });
                if help {
                    c.dialog = Some(Dialog::LoaderHelp(l, f.mc.clone()));
                }
            }
        }
    });
    if changed {
        c.save_prefs();
        c.mods_dirty = true;
    }
    changed
}
