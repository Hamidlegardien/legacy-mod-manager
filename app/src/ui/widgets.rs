//! Composants réutilisables : icônes Lucide, boutons, pastilles, cartes, cartes de loader, tâches en fond.

use super::theme::{self, Palette, R_CARD, R_PILL};
use eframe::egui::{self, Color32, CornerRadius, Margin, RichText, Sense, Stroke, Vec2};
use legacy_mod_manager_lib::loaders::Loader;
use std::future::Future;
use std::sync::mpsc;

// ---------- Tâches en fond ----------

/// Résultat d'une tâche lancée sur le runtime tokio ; l'interface le lit sans bloquer.
pub struct Job<T>(mpsc::Receiver<T>);

impl<T: Send + 'static> Job<T> {
    pub fn spawn(ctx: &egui::Context, fut: impl Future<Output = T> + Send + 'static) -> Self {
        let (tx, rx) = mpsc::channel();
        let ctx = ctx.clone();
        tokio::spawn(async move {
            let _ = tx.send(fut.await);
            ctx.request_repaint();
        });
        Job(rx)
    }

    pub fn poll(&self) -> Option<T> {
        self.0.try_recv().ok()
    }
}

/// Lit un `Option<Job<T>>` : rend le résultat une seule fois et vide l'emplacement.
pub fn take<T: Send + 'static>(slot: &mut Option<Job<T>>) -> Option<T> {
    let r = slot.as_ref()?.poll();
    if r.is_some() {
        *slot = None;
    }
    r
}

pub type Res<T> = Result<T, String>;

pub fn res<T>(r: legacy_mod_manager_lib::error::Result<T>) -> Res<T> {
    r.map_err(|e| e.to_string())
}

// ---------- Icônes ----------

macro_rules! icons {
    ($($name:literal),* $(,)?) => {
        fn icon_bytes(name: &str) -> &'static [u8] {
            match name {
                $($name => include_bytes!(concat!("../../assets/icons/", $name, ".svg")),)*
                _ => include_bytes!("../../assets/icons/info.svg"),
            }
        }
    };
}
icons!(
    "search", "mods", "packs", "add", "settings", "play", "close", "download", "ok", "warn",
    "info", "trash", "folder", "external", "sun", "moon", "system", "sparkles", "inbox", "rocket",
    "plus", "check", "forge", "neoforge", "fabric", "quilt", "refresh",
);

pub fn icon_image(name: &'static str, size: f32, color: Color32) -> egui::Image<'static> {
    egui::Image::new(egui::ImageSource::Bytes {
        uri: format!("bytes://icon/{name}.svg").into(),
        bytes: egui::load::Bytes::Static(icon_bytes(name)),
    })
    .fit_to_exact_size(Vec2::splat(size))
    .tint(color)
}

pub fn icon(ui: &mut egui::Ui, name: &'static str, size: f32, color: Color32) {
    ui.add(icon_image(name, size, color));
}

pub fn logo() -> egui::Image<'static> {
    egui::Image::new(egui::include_image!("../../assets/logo.svg"))
        .fit_to_exact_size(Vec2::splat(26.0))
}

// ---------- Boutons ----------

#[derive(Clone, Copy, PartialEq)]
pub enum Kind {
    Primary,
    Normal,
    Ghost,
    Danger,
}

pub fn button(
    ui: &mut egui::Ui,
    p: &Palette,
    kind: Kind,
    ico: Option<&'static str>,
    text: &str,
) -> egui::Response {
    let (fill, fg, stroke) = match kind {
        Kind::Primary => (p.accent, p.on_accent, Stroke::NONE),
        Kind::Normal => (p.glass, p.text, Stroke::new(1.0, p.border)),
        Kind::Ghost => (Color32::TRANSPARENT, p.text2, Stroke::NONE),
        Kind::Danger => (
            Color32::TRANSPARENT,
            p.err,
            Stroke::new(1.0, p.err.gamma_multiply(0.6)),
        ),
    };
    let label = RichText::new(text).color(fg).strong();
    let b = match ico {
        Some(i) => egui::Button::image_and_text(icon_image(i, 16.0, fg), label),
        None => egui::Button::new(label),
    };
    ui.add(
        b.fill(fill)
            .stroke(stroke)
            .corner_radius(CornerRadius::same(R_PILL)),
    )
}

pub fn big_primary(
    ui: &mut egui::Ui,
    p: &Palette,
    ico: &'static str,
    text: &str,
) -> egui::Response {
    let label = RichText::new(text).color(p.on_accent).strong().size(16.0);
    ui.add_sized(
        [ui.available_width(), 44.0],
        egui::Button::image_and_text(icon_image(ico, 18.0, p.on_accent), label)
            .fill(p.accent)
            .corner_radius(CornerRadius::same(R_PILL)),
    )
}

// ---------- Pastilles et cartes ----------

pub fn badge(ui: &mut egui::Ui, p: &Palette, text: &str, dot: Option<Color32>, strong: bool) {
    let stroke = if strong {
        dot.unwrap_or(p.accent_text)
    } else {
        p.border
    };
    egui::Frame::new()
        .fill(p.glass)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(R_PILL))
        .inner_margin(Margin::symmetric(10, 3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            ui.horizontal(|ui| {
                if let Some(c) = dot {
                    let (r, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, c);
                }
                ui.label(RichText::new(text).size(12.0).strong().color(if strong {
                    p.text
                } else {
                    p.text2
                }));
            });
        });
}

pub fn loader_badge(ui: &mut egui::Ui, p: &Palette, id: &str, matched: bool) {
    badge(
        ui,
        p,
        loader_name(id),
        Some(theme::loader_color(id)),
        matched,
    );
}

pub fn source_badge(ui: &mut egui::Ui, p: &Palette, id: &str) {
    badge(
        ui,
        p,
        if id == "curseforge" {
            "CurseForge"
        } else {
            "Modrinth"
        },
        Some(theme::source_color(id)),
        false,
    );
}

/// Panneau en verre (grand rayon).
pub fn panel<R>(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.glass)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(theme::R_PANEL))
        .inner_margin(Margin::same(20))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

/// Carte cliquable (résultats de recherche, cartes de choix). `label` est son nom pour l'accessibilité.
pub fn card<R>(
    ui: &mut egui::Ui,
    p: &Palette,
    selected: bool,
    label: &str,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::Response {
    let frame = egui::Frame::new()
        .fill(if selected { p.accent_soft } else { p.glass })
        .stroke(Stroke::new(
            if selected { 2.0 } else { 1.0 },
            if selected { p.accent_text } else { p.border },
        ))
        .corner_radius(CornerRadius::same(R_CARD))
        .inner_margin(Margin::same(16));
    let r = frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        // Pas de texte justifié, même dans une colonne « justified ».
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), add)
            .inner
    });
    let resp = r.response.interact(Sense::click());
    // Visible par les lecteurs d'écran et pilotable au clavier comme un bouton.
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    if resp.has_focus() {
        ui.painter().rect_stroke(
            resp.rect,
            R_CARD,
            Stroke::new(2.0, p.accent_text),
            egui::StrokeKind::Outside,
        );
    }
    if resp.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        ui.painter().rect_stroke(
            resp.rect,
            R_CARD,
            Stroke::new(1.0, p.accent_text.gamma_multiply(0.7)),
            egui::StrokeKind::Inside,
        );
    }
    resp
}

/// Rangée alignée à droite, de la hauteur d'un bouton (pour les boutons d'action).
pub fn right<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let h = ui.spacing().interact_size.y;
    ui.allocate_ui_with_layout(
        egui::vec2(ui.available_width(), h),
        egui::Layout::right_to_left(egui::Align::Center),
        add,
    )
    .inner
}

pub fn muted(p: &Palette, t: impl Into<String>) -> RichText {
    RichText::new(t).color(p.text2)
}

pub fn h1(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).font(theme::title(28.0)));
    ui.add_space(6.0);
}

pub fn h3(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).font(theme::title(17.0)));
}

pub fn warn_box(ui: &mut egui::Ui, p: &Palette, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(p.warn.gamma_multiply(0.12))
        .stroke(Stroke::new(1.0, p.warn.gamma_multiply(0.6)))
        .corner_radius(CornerRadius::same(14))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                icon(ui, "warn", 18.0, p.warn);
                add(ui);
            });
        });
}

pub fn empty_state(ui: &mut egui::Ui, p: &Palette, ico: &'static str, title: &str, text: &str) {
    ui.add_space(40.0);
    ui.vertical_centered(|ui| {
        egui::Frame::new()
            .fill(p.glass)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(18))
            .inner_margin(Margin::same(16))
            .show(ui, |ui| icon(ui, ico, 30.0, p.accent_text));
        ui.add_space(6.0);
        ui.label(RichText::new(title).font(theme::title(18.0)));
        ui.label(muted(p, text));
    });
}

/// Squelette de chargement : une carte grise qui « respire ».
pub fn skeleton(ui: &mut egui::Ui, p: &Palette, height: f32) {
    let t = ui.input(|i| i.time) as f32;
    let a = 0.55 + 0.25 * (t * 3.0).sin();
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), height), Sense::hover());
    ui.painter()
        .rect_filled(rect, R_CARD, p.glass.gamma_multiply(a * 2.0));
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_millis(50));
}

pub fn progress(ui: &mut egui::Ui, p: &Palette, frac: f32) {
    ui.add(
        egui::ProgressBar::new(frac.clamp(0.0, 1.0))
            .fill(p.accent)
            .desired_height(8.0)
            .corner_radius(CornerRadius::same(4)),
    );
}

// ---------- Loaders ----------

pub const LOADERS: [Loader; 4] = [
    Loader::Forge,
    Loader::Neoforge,
    Loader::Fabric,
    Loader::Quilt,
];

pub fn loader_name(id: &str) -> &'static str {
    match id {
        "forge" => "Forge",
        "neoforge" => "NeoForge",
        "fabric" => "Fabric",
        "quilt" => "Quilt",
        _ => "?",
    }
}

pub fn loader_blurb(l: Loader) -> &'static str {
    match l {
        Loader::Forge => "Le plus ancien, énormément de gros mods (surtout jusqu'à la 1.20.1).",
        Loader::Neoforge => {
            "Le successeur de Forge, utilisé par la plupart des gros mods récents (1.20.2+)."
        }
        Loader::Fabric => {
            "Léger et rapide, idéal pour les mods d'optimisation et les petites améliorations."
        }
        Loader::Quilt => "Compatible avec la plupart des mods Fabric.",
    }
}

pub fn loader_site(l: Loader) -> &'static str {
    match l {
        Loader::Forge => "https://files.minecraftforge.net/",
        Loader::Neoforge => "https://neoforged.net/",
        Loader::Fabric => "https://fabricmc.net/use/installer/",
        Loader::Quilt => "https://quiltmc.org/en/install/",
    }
}

pub const COMMON_MC: [&str; 14] = [
    "1.21.4", "1.21.1", "1.20.6", "1.20.4", "1.20.2", "1.20.1", "1.19.4", "1.19.2", "1.18.2",
    "1.17.1", "1.16.5", "1.14.4", "1.12.2", "1.8.9",
];

fn mc_num(v: &str) -> [u32; 3] {
    let mut out = [0; 3];
    for (i, n) in v.split('.').take(3).enumerate() {
        out[i] = n.parse().unwrap_or(0);
    }
    out
}

pub fn mc_at_least(v: &str, min: &str) -> bool {
    mc_num(v) >= mc_num(min)
}

/// Ce loader existe-t-il pour cette version de Minecraft ?
pub fn loader_exists_for(l: Loader, mc: &str) -> bool {
    if mc.is_empty() {
        return true;
    }
    match l {
        Loader::Forge => true,
        Loader::Neoforge => mc_at_least(mc, "1.20.1"),
        _ => mc_at_least(mc, "1.14"),
    }
}

/// « Je ne sais pas, choisis pour moi » : le loader le plus présent dans la recherche, sinon le plus courant.
pub fn recommend<'a>(
    mc: &str,
    hits: impl IntoIterator<Item = &'a Vec<String>>,
) -> (Loader, String) {
    let candidates: Vec<Loader> = LOADERS
        .into_iter()
        .filter(|l| loader_exists_for(*l, mc))
        .collect();
    let mut counts = [0usize; 4];
    for loaders in hits {
        for (i, l) in LOADERS.iter().enumerate() {
            if candidates.contains(l) && loaders.iter().any(|x| x == l.id()) {
                counts[i] += 1;
            }
        }
    }
    if let Some((i, &n)) = counts
        .iter()
        .enumerate()
        .max_by_key(|(_, n)| **n)
        .filter(|(_, n)| **n > 0)
    {
        let l = LOADERS[i];
        return (
            l,
            format!(
                "{} est supporté par le plus de mods dans ta recherche ({n}).",
                loader_name(l.id())
            ),
        );
    }
    let fav = if !mc.is_empty() && mc_at_least(mc, "1.20.2") {
        Loader::Neoforge
    } else {
        Loader::Forge
    };
    let l = if candidates.contains(&fav) {
        fav
    } else {
        candidates.first().copied().unwrap_or(Loader::Fabric)
    };
    let v = if mc.is_empty() { "cette version" } else { mc };
    (
        l,
        format!(
            "{} est le choix le plus courant pour Minecraft {v}.",
            loader_name(l.id())
        ),
    )
}

/// Quatre cartes de loader colorées. Renvoie vrai si la sélection a changé.
pub fn loader_cards(
    ui: &mut egui::Ui,
    p: &Palette,
    selected: &mut Option<Loader>,
    mc: &str,
) -> bool {
    let mut changed = false;
    let cols = if ui.available_width() > 760.0 { 4 } else { 2 };
    for row in LOADERS.chunks(cols) {
        ui.columns(cols, |columns| {
            for (ui, l) in columns.iter_mut().zip(row) {
                let sel = *selected == Some(*l);
                let ok = loader_exists_for(*l, mc);
                let c = theme::loader_color(l.id());
                let resp = card(ui, p, sel, loader_name(l.id()), |ui| {
                    ui.set_min_height(118.0);
                    ui.horizontal(|ui| {
                        egui::Frame::new()
                            .fill(c.gamma_multiply(0.18))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::same(6))
                            .show(ui, |ui| icon(ui, icon_name(*l), 20.0, c));
                        ui.label(RichText::new(loader_name(l.id())).font(theme::title(16.0)));
                    });
                    ui.label(RichText::new(loader_blurb(*l)).size(13.0).color(p.text2));
                    if !ok {
                        ui.label(
                            RichText::new(format!("Pas de {} pour la {mc}.", loader_name(l.id())))
                                .size(12.0)
                                .italics()
                                .color(p.warn),
                        );
                    }
                });
                if resp.clicked() {
                    *selected = Some(*l);
                    changed = true;
                }
            }
        });
    }
    changed
}

pub fn icon_name(l: Loader) -> &'static str {
    match l {
        Loader::Forge => "forge",
        Loader::Neoforge => "neoforge",
        Loader::Fabric => "fabric",
        Loader::Quilt => "quilt",
    }
}

pub fn help_loader(ui: &mut egui::Ui, p: &Palette) {
    egui::CollapsingHeader::new(RichText::new("C'est quoi un loader ?").strong()).show(ui, |ui| {
        ui.label(muted(
            p,
            "Un loader est un petit programme à installer dans Minecraft pour qu'il sache charger des mods. Un mod ne marche qu'avec le loader pour lequel il a été fait : un mod Fabric ne marche pas avec Forge, et inversement. Choisis un seul loader par installation du jeu.",
        ));
    });
}

// ---------- Formats ----------

pub fn fmt_size(b: u64) -> String {
    match b {
        b if b < 1024 => format!("{b} o"),
        b if b < 1024 * 1024 => format!("{} ko", b / 1024),
        b => format!("{:.1} Mo", b as f64 / 1_048_576.0).replace('.', ","),
    }
}

pub fn fmt_num(n: u64) -> String {
    match n {
        n if n >= 1_000_000 => format!("{:.1} M", n as f64 / 1e6).replace('.', ","),
        n if n >= 1_000 => format!("{:.1} k", n as f64 / 1e3).replace('.', ","),
        n => n.to_string(),
    }
}

/// Champ texte sur toute la largeur.
pub fn text_field(ui: &mut egui::Ui, value: &mut String, hint: &str) -> egui::Response {
    ui.add(
        egui::TextEdit::singleline(value)
            .hint_text(hint)
            .desired_width(f32::INFINITY)
            .margin(Margin::symmetric(12, 8)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mc_versions_and_recommendation() {
        assert!(mc_at_least("1.20.2", "1.20.1"));
        assert!(!mc_at_least("1.12.2", "1.14"));
        assert!(!loader_exists_for(Loader::Neoforge, "1.19.2"));
        let hits = [
            vec!["fabric".to_string()],
            vec!["fabric".to_string(), "forge".to_string()],
        ];
        assert_eq!(recommend("1.20.1", hits.iter()).0, Loader::Fabric);
        assert_eq!(recommend("1.21.1", std::iter::empty()).0, Loader::Neoforge);
        assert_eq!(recommend("1.12.2", std::iter::empty()).0, Loader::Forge);
        assert_eq!(fmt_size(2048), "2 ko");
    }
}
