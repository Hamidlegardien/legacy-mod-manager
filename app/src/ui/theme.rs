//! Palette « Aurore Émeraude » (sombre) et « Glace » (clair), polices et fond de la fenêtre.

use eframe::egui::{
    self, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle,
};
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Serialize, serde::Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    Dark,
    Light,
    /// Par défaut, comme l'ancienne version : suit le thème de Windows.
    #[default]
    System,
}

/// Thème choisi dans l'ancienne version (WebView2, clé localStorage « lmm.theme »), pour le garder
/// après la mise à jour. shortcut: lit les octets bruts de LevelDB ; si la valeur est compressée
/// ou absente, on garde « Système » (le défaut de l'ancienne version).
pub fn legacy_theme() -> ThemePref {
    let Some(dir) = dirs::data_local_dir()
        .map(|d| d.join("app.legacymodmanager.desktop/EBWebView/Default/Local Storage/leveldb"))
    else {
        return ThemePref::System;
    };
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("log" | "ldb")))
        .collect();
    // Du plus récent au plus ancien : la première valeur trouvée est l'actuelle.
    files.sort_by_key(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok());
    files
        .iter()
        .rev()
        .find_map(|f| std::fs::read(f).ok().and_then(|b| parse_legacy_theme(&b)))
        .unwrap_or(ThemePref::System)
}

/// Dernière valeur écrite pour « lmm.theme » dans un fichier LevelDB.
fn parse_legacy_theme(bytes: &[u8]) -> Option<ThemePref> {
    const KEY: &[u8] = b"lmm.theme";
    let mut found = None;
    for (i, _) in bytes
        .windows(KEY.len())
        .enumerate()
        .filter(|(_, w)| *w == KEY)
    {
        // La valeur suit la clé après un ou deux octets de format.
        let after = &bytes[i + KEY.len()..bytes.len().min(i + KEY.len() + 12)];
        let has = |v: &[u8]| after.windows(v.len()).any(|w| w == v);
        found = if has(b"light") {
            Some(ThemePref::Light)
        } else if has(b"dark") {
            Some(ThemePref::Dark)
        } else if has(b"system") {
            Some(ThemePref::System)
        } else {
            found
        };
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_last_legacy_theme() {
        let log = b"..._http://tauri.localhost\x00\x01lmm.theme\x05\x01light!META...lmm.theme\x05\x01dark--";
        assert_eq!(parse_legacy_theme(log), Some(ThemePref::Dark));
        assert_eq!(
            parse_legacy_theme(b"lmm.theme\x01\x01light"),
            Some(ThemePref::Light)
        );
        assert_eq!(parse_legacy_theme(b"rien ici"), None);
    }
}

/// Couleurs de l'interface. Toutes les autres couleurs en dérivent.
#[derive(Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub bg: Color32,
    pub surface: Color32,
    pub glass: Color32,
    pub glass_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub on_accent: Color32,
    pub accent_soft: Color32,
    pub ok: Color32,
    pub warn: Color32,
    pub err: Color32,
    pub input: Color32,
    pub blobs: [Color32; 3],
    pub grid: Color32,
}

pub const DARK: Palette = Palette {
    dark: true,
    bg: Color32::from_rgb(10, 14, 26),
    surface: Color32::from_rgb(20, 27, 45),
    glass: Color32::from_rgba_premultiplied(18, 18, 18, 18),
    glass_hover: Color32::from_rgba_premultiplied(28, 28, 28, 28),
    border: Color32::from_rgba_premultiplied(30, 30, 30, 30),
    text: Color32::from_rgb(241, 245, 249),
    text2: Color32::from_rgb(167, 176, 192),
    accent: Color32::from_rgb(16, 185, 129),
    accent_text: Color32::from_rgb(110, 231, 183),
    on_accent: Color32::from_rgb(4, 19, 13),
    accent_soft: Color32::from_rgba_premultiplied(3, 30, 21, 41),
    ok: Color32::from_rgb(34, 197, 94),
    warn: Color32::from_rgb(245, 158, 11),
    err: Color32::from_rgb(244, 63, 94),
    input: Color32::from_rgb(12, 17, 31),
    blobs: [
        Color32::from_rgba_premultiplied(4, 46, 32, 56),
        Color32::from_rgba_premultiplied(6, 38, 43, 46),
        Color32::from_rgba_premultiplied(14, 14, 34, 36),
    ],
    grid: Color32::from_rgba_premultiplied(2, 12, 8, 14),
};

pub const LIGHT: Palette = Palette {
    dark: false,
    bg: Color32::from_rgb(232, 238, 246),
    surface: Color32::WHITE,
    glass: Color32::from_rgba_premultiplied(140, 140, 140, 140),
    glass_hover: Color32::from_rgba_premultiplied(184, 184, 184, 184),
    // Bordure foncée et légère : reste visible sur le fond bleuté comme sur les fenêtres blanches.
    border: Color32::from_rgba_premultiplied(3, 5, 9, 40),
    text: Color32::from_rgb(15, 23, 42),
    text2: Color32::from_rgb(71, 85, 105),
    accent: Color32::from_rgb(37, 99, 235),
    accent_text: Color32::from_rgb(29, 78, 216),
    on_accent: Color32::WHITE,
    accent_soft: Color32::from_rgba_premultiplied(4, 12, 28, 31),
    ok: Color32::from_rgb(21, 128, 61),
    warn: Color32::from_rgb(180, 83, 9),
    err: Color32::from_rgb(190, 18, 60),
    input: Color32::from_rgb(250, 252, 255),
    blobs: [
        Color32::from_rgba_premultiplied(8, 22, 52, 56),
        Color32::from_rgba_premultiplied(4, 40, 37, 56),
        Color32::from_rgba_premultiplied(19, 13, 34, 36),
    ],
    grid: Color32::from_rgba_premultiplied(5, 13, 31, 34),
};

/// Couleurs fixes des loaders et des sources (identiques dans les deux thèmes).
pub fn loader_color(id: &str) -> Color32 {
    match id {
        "forge" => Color32::from_rgb(249, 115, 22),
        "neoforge" => Color32::from_rgb(245, 158, 11),
        "fabric" => Color32::from_rgb(229, 211, 161),
        "quilt" => Color32::from_rgb(168, 85, 247),
        _ => Color32::GRAY,
    }
}

pub fn source_color(id: &str) -> Color32 {
    if id == "curseforge" {
        Color32::from_rgb(241, 100, 54)
    } else {
        Color32::from_rgb(27, 217, 106)
    }
}

pub const R_PANEL: u8 = 24;
pub const R_CARD: u8 = 18;
pub const R_PILL: u8 = 255;

/// Police de titre (Segoe UI Semibold si présente).
pub fn title(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("title".into()))
}

/// Segoe UI (police de Windows) pour le texte ; repli sur la police intégrée d'egui.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let dir = std::path::Path::new("C:\\Windows\\Fonts");
    let mut load = |key: &str, file: &str| -> bool {
        match std::fs::read(dir.join(file)) {
            Ok(bytes) => {
                fonts
                    .font_data
                    .insert(key.into(), Arc::new(FontData::from_owned(bytes)));
                true
            }
            Err(_) => false,
        }
    };
    let body = load("segoe", "segoeui.ttf");
    let semi = load("segoe-semibold", "seguisb.ttf");
    if body {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "segoe".into());
    }
    let mut title_fam = fonts
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    if semi {
        title_fam.insert(0, "segoe-semibold".into());
    }
    fonts
        .families
        .insert(FontFamily::Name("title".into()), title_fam);
    ctx.set_fonts(fonts);
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut style = (*ctx.global_style()).clone();
    style.text_styles = [
        (TextStyle::Small, FontId::proportional(12.0)),
        (TextStyle::Body, FontId::proportional(14.5)),
        (TextStyle::Button, FontId::proportional(14.5)),
        (TextStyle::Monospace, FontId::monospace(13.0)),
        (TextStyle::Heading, title(26.0)),
    ]
    .into();
    style.spacing.item_spacing = egui::vec2(10.0, 10.0);
    style.spacing.button_padding = egui::vec2(16.0, 8.0);
    style.spacing.interact_size.y = 34.0;
    style.spacing.scroll.bar_width = 8.0;

    let mut v = if p.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1.0, p.border);
    v.window_corner_radius = CornerRadius::same(R_PANEL);
    v.menu_corner_radius = CornerRadius::same(14);
    v.extreme_bg_color = p.input;
    v.faint_bg_color = p.glass;
    v.hyperlink_color = p.accent_text;
    v.selection.bg_fill = p.accent_soft;
    v.selection.stroke = Stroke::new(1.0, p.accent_text);
    v.override_text_color = Some(p.text);
    let r = CornerRadius::same(12);
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = r;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.noninteractive.corner_radius = r;
    v.widgets.inactive.weak_bg_fill = p.glass;
    v.widgets.inactive.bg_fill = p.glass;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, p.border);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, p.text);
    v.widgets.hovered.weak_bg_fill = p.glass_hover;
    v.widgets.hovered.bg_fill = p.glass_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, p.accent_text);
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, p.text);
    v.widgets.active.weak_bg_fill = p.accent_soft;
    v.widgets.active.bg_fill = p.accent_soft;
    v.widgets.active.bg_stroke = Stroke::new(1.0, p.accent_text);
    v.widgets.active.fg_stroke = Stroke::new(2.0, p.text);
    v.window_shadow.color = Color32::from_black_alpha(if p.dark { 140 } else { 50 });
    v.popup_shadow.color = v.window_shadow.color;
    style.visuals = v;
    ctx.set_global_style(style);
}

/// Fond : couleur unie, trois taches de couleur douces et une grille discrète (statiques, sans coût CPU).
pub fn paint_background(painter: &egui::Painter, rect: egui::Rect, p: &Palette) {
    painter.rect_filled(rect, 0.0, p.bg);
    let spots = [(0.08, 0.05, 0.55), (0.95, 0.45, 0.5), (0.45, 1.05, 0.6)];
    for ((fx, fy, fr), c) in spots.iter().zip(p.blobs) {
        let center = egui::pos2(
            rect.left() + rect.width() * fx,
            rect.top() + rect.height() * fy,
        );
        let radius = rect.width().max(rect.height()) * fr;
        // Dégradé radial approché par des disques concentriques très transparents.
        const STEPS: usize = 18;
        for i in 0..STEPS {
            let t = 1.0 - i as f32 / STEPS as f32;
            painter.circle_filled(
                center,
                radius * t,
                c.gamma_multiply(1.0 / STEPS as f32 * 1.6),
            );
        }
    }
    let step = 18.0;
    let stroke = Stroke::new(1.0, p.grid);
    let mut x = rect.left();
    while x < rect.right() {
        painter.vline(x, rect.y_range(), stroke);
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        painter.hline(rect.x_range(), y, stroke);
        y += step;
    }
}
