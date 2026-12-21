use std::sync::Arc;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, TextStyle, Visuals};

pub const BACKGROUND: Color32 = Color32::from_rgb(0x10, 0x11, 0x16);
pub const SIDEBAR: Color32 = Color32::from_rgb(0x0b, 0x0c, 0x10);
pub const SURFACE: Color32 = Color32::from_rgb(0x1a, 0x1c, 0x24);
pub const SURFACE_HOVER: Color32 = Color32::from_rgb(0x24, 0x27, 0x32);
pub const OUTLINE: Color32 = Color32::from_rgb(0x2a, 0x2d, 0x39);
pub const TEXT: Color32 = Color32::from_rgb(0xf1, 0xf1, 0xf4);
pub const WEAK: Color32 = Color32::from_rgb(0x9a, 0x9d, 0xab);
pub const FAINT: Color32 = Color32::from_rgb(0x6c, 0x6f, 0x7e);
pub const ACCENT: Color32 = Color32::from_rgb(0xff, 0x8a, 0x70);
pub const ON_ACCENT: Color32 = Color32::from_rgb(0x2a, 0x10, 0x0a);
pub const GOOD: Color32 = Color32::from_rgb(0x6f, 0xd3, 0x9b);
pub const DANGER: Color32 = Color32::from_rgb(0xf0, 0x5d, 0x5e);

/// Glyphs of the icon font that ships with Windows.
pub mod icon {
    pub const LIBRARY: char = '\u{E8F1}';
    pub const EXPLORE: char = '\u{E774}';
    pub const STEAM: char = '\u{E7FC}';
    pub const SETTINGS: char = '\u{E713}';
    pub const SEARCH: char = '\u{E721}';
    pub const ADD: char = '\u{E710}';
    pub const FOLDER: char = '\u{E838}';
    pub const LINK: char = '\u{E8A7}';
    pub const PLAY: char = '\u{E768}';
    pub const PAUSE: char = '\u{E769}';
    pub const CHECK: char = '\u{E73E}';
    pub const CLOSE: char = '\u{E8BB}';
    pub const MINIMIZE: char = '\u{E921}';
    pub const MAXIMIZE: char = '\u{E922}';
    pub const RESTORE: char = '\u{E923}';
    pub const DOWNLOAD: char = '\u{E896}';
    pub const RECORD: char = '\u{E7C8}';
    pub const IMAGE: char = '\u{E8B9}';
    pub const REFRESH: char = '\u{E72C}';
}

pub fn text(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn icons(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("icons".into()))
}

pub fn apply(ctx: &egui::Context) {
    let folder = std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into());
    let mut fonts = FontDefinitions::default();
    let mut load = |name: &str, files: &[&str]| {
        let bytes = files.iter().find_map(|f| std::fs::read(format!("{folder}\\Fonts\\{f}")).ok());
        if let Some(bytes) = bytes {
            fonts.font_data.insert(name.into(), Arc::new(FontData::from_owned(bytes)));
        }
        fonts.font_data.contains_key(name).then(|| name.to_owned())
    };
    let regular = load("regular", &["segoeui.ttf"]);
    let semibold = load("semibold", &["seguisb.ttf", "segoeuib.ttf"]);
    let symbols = load("symbols", &["SegoeIcons.ttf", "segmdl2.ttf"]);
    // Many Workshop titles are in Chinese, Japanese or Korean.
    let asian = [load("chinese", &["msyh.ttc", "simsun.ttc"]), load("korean", &["malgun.ttf"])];

    let fallback = fonts.families[&FontFamily::Proportional].clone();
    let chain = |first: &[&Option<String>]| -> Vec<String> {
        first.iter().filter_map(|f| (*f).clone()).chain(asian.iter().flatten().cloned()).chain(fallback.clone()).collect()
    };
    let families = [
        (FontFamily::Proportional, chain(&[&regular])),
        (FontFamily::Name("bold".into()), chain(&[&semibold, &regular])),
        (FontFamily::Name("icons".into()), chain(&[&symbols])),
    ];
    fonts.families.extend(families);
    ctx.set_fonts(fonts);

    ctx.global_style_mut(|style| {
        style.text_styles = [
            (TextStyle::Heading, bold(24.0)),
            (TextStyle::Body, text(14.0)),
            (TextStyle::Button, text(14.0)),
            (TextStyle::Small, text(12.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.scroll = egui::style::ScrollStyle::thin();
        style.interaction.tooltip_delay = 0.0;
        style.interaction.show_tooltips_only_when_still = false;
        style.interaction.selectable_labels = false;

        let mut visuals = Visuals::dark();
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = SURFACE;
        visuals.window_stroke = Stroke::new(1.0, OUTLINE);
        visuals.window_corner_radius = CornerRadius::same(16);
        visuals.menu_corner_radius = CornerRadius::same(10);
        visuals.extreme_bg_color = SURFACE;
        visuals.override_text_color = Some(TEXT);
        visuals.selection.bg_fill = ACCENT.gamma_multiply(0.35);
        visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        for widget in [&mut visuals.widgets.inactive, &mut visuals.widgets.hovered, &mut visuals.widgets.active] {
            widget.corner_radius = CornerRadius::same(8);
            widget.bg_stroke = Stroke::NONE;
        }
        visuals.widgets.inactive.weak_bg_fill = SURFACE;
        visuals.widgets.hovered.weak_bg_fill = SURFACE_HOVER;
        style.visuals = visuals;
    });
}
