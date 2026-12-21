//! The few building blocks every page is made of.

use egui::{
    Align2, Color32, CornerRadius, CursorIcon, Pos2, Rect, Response, Sense, Stroke, StrokeKind, TextureHandle, Ui, Vec2, pos2,
    vec2,
};

use crate::theme::{self, icon};

pub fn title(ui: &mut Ui, text: &str, detail: &str) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(egui::RichText::new(text).font(theme::bold(26.0)));
        ui.label(egui::RichText::new(detail).color(theme::WEAK));
    });
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Primary,
    Quiet,
    Danger,
}

pub fn button(ui: &mut Ui, glyph: Option<char>, label: &str, tone: Tone) -> Response {
    let text = ui.painter().layout_no_wrap(label.into(), theme::bold(13.5), Color32::PLACEHOLDER);
    let glyph_width = if glyph.is_some() { 24.0 } else { 0.0 };
    let (rect, response) = ui.allocate_exact_size(vec2(text.size().x + glyph_width + 30.0, 36.0), Sense::click());
    let glow = ui.ctx().animate_bool(response.id, response.hovered());
    let (fill, ink) = match tone {
        Tone::Primary => (theme::ACCENT.lerp_to_gamma(Color32::WHITE, glow * 0.18), theme::ON_ACCENT),
        Tone::Quiet => (theme::SURFACE.lerp_to_gamma(theme::SURFACE_HOVER, glow), theme::TEXT),
        Tone::Danger => (theme::DANGER.lerp_to_gamma(Color32::WHITE, glow * 0.15), Color32::WHITE),
    };
    let faded = if ui.is_enabled() { 1.0 } else { 0.4 };
    ui.painter().rect_filled(rect, 10.0, fill.gamma_multiply(faded));
    let mut x = rect.left() + 15.0;
    if let Some(glyph) = glyph {
        ui.painter().text(pos2(x, rect.center().y), Align2::LEFT_CENTER, glyph, theme::icons(15.0), ink.gamma_multiply(faded));
        x += glyph_width;
    }
    ui.painter().galley(pos2(x, rect.center().y - text.size().y / 2.0), text, ink.gamma_multiply(faded));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn icon_button(ui: &mut Ui, glyph: char, hint: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 8.0, theme::SURFACE_HOVER);
    }
    let ink = if response.hovered() { theme::TEXT } else { theme::WEAK };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, theme::icons(15.0), ink);
    response.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(hint)
}

pub fn chip(ui: &mut Ui, label: &str, selected: bool) -> Response {
    let text = ui.painter().layout_no_wrap(label.into(), theme::text(13.0), Color32::PLACEHOLDER);
    let (rect, response) = ui.allocate_exact_size(vec2(text.size().x + 26.0, 30.0), Sense::click());
    let (fill, ink) = match (selected, response.hovered()) {
        (true, _) => (theme::TEXT, theme::BACKGROUND),
        (false, true) => (theme::SURFACE_HOVER, theme::TEXT),
        (false, false) => (theme::SURFACE, theme::WEAK),
    };
    ui.painter().rect_filled(rect, 15.0, fill);
    ui.painter().galley(rect.center() - text.size() / 2.0, text, ink);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Returns true when the user presses Enter or the text settles after typing.
pub fn search_field(ui: &mut Ui, text: &mut String, hint: &str, width: f32) -> bool {
    let (rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    ui.painter().rect(rect, 10.0, theme::SURFACE, Stroke::new(1.0, theme::OUTLINE), StrokeKind::Inside);
    let middle = pos2(rect.left() + 20.0, rect.center().y);
    ui.painter().text(middle, Align2::CENTER_CENTER, icon::SEARCH, theme::icons(14.0), theme::FAINT);
    let inner = Rect::from_min_max(pos2(rect.left() + 36.0, rect.top()), rect.max - vec2(8.0, 0.0));
    let edit = egui::TextEdit::singleline(text)
        .hint_text(egui::RichText::new(hint).color(theme::FAINT))
        .frame(egui::Frame::NONE)
        .align(egui::Align2::LEFT_CENTER);
    let response = ui.put(inner, edit);
    response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))
}

pub fn toggle(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(42.0, 24.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    let t = ui.ctx().animate_bool(response.id, *on);
    ui.painter().rect_filled(rect, 12.0, theme::OUTLINE.lerp_to_gamma(theme::ACCENT, t));
    let x = egui::lerp(rect.left() + 12.0..=rect.right() - 12.0, t);
    ui.painter().circle_filled(pos2(x, rect.center().y), 8.5, Color32::WHITE);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// One choice out of a few, always all in sight.
pub fn segmented<T: PartialEq + Clone>(ui: &mut Ui, value: &mut T, options: &[(T, String)]) -> bool {
    let mut changed = false;
    egui::Frame::new().fill(theme::SURFACE).corner_radius(10).inner_margin(3).show(ui, |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        ui.horizontal(|ui| {
            // Inside right-aligned rows widgets are placed backwards.
            let backwards = ui.layout().prefer_right_to_left();
            for index in 0..options.len() {
                let (option, label) = &options[if backwards { options.len() - 1 - index } else { index }];
                let selected = option == value;
                let text = ui.painter().layout_no_wrap(label.clone(), theme::text(13.0), Color32::PLACEHOLDER);
                let (rect, response) = ui.allocate_exact_size(vec2(text.size().x + 24.0, 30.0), Sense::click());
                if selected {
                    ui.painter().rect_filled(rect, 8.0, Color32::from_rgb(0x34, 0x38, 0x47));
                }
                let ink = if selected || response.hovered() { theme::TEXT } else { theme::WEAK };
                ui.painter().galley(rect.center() - text.size() / 2.0, text, ink);
                if response.on_hover_cursor(CursorIcon::PointingHand).clicked() && !selected {
                    *value = option.clone();
                    changed = true;
                }
            }
        });
    });
    changed
}

pub struct Card<'a> {
    pub image: Option<TextureHandle>,
    pub title: &'a str,
    pub detail: &'a str,
    pub badge: Option<&'a str>,
    /// Marks what is on the desktop now.
    pub active: Option<&'a str>,
}

const CARD_GAP: f32 = 18.0;
const CARD_CAPTION: f32 = 46.0;

/// Lays out `count` cards in as many columns as fit, building only those in sight.
/// Returns true when the end of the list is near.
pub fn grid(ui: &mut Ui, count: usize, mut draw: impl FnMut(&mut Ui, usize, Rect)) -> bool {
    const IDEAL_WIDTH: f32 = 270.0;
    let available = ui.available_width() - 14.0;
    let columns = ((available + CARD_GAP) / (IDEAL_WIDTH + CARD_GAP)).round().max(1.0) as usize;
    let width = (available - CARD_GAP * (columns - 1) as f32) / columns as f32;
    let size = vec2(width, width * 9.0 / 16.0 + CARD_CAPTION);
    let rows = count.div_ceil(columns);
    let (area, _) = ui.allocate_exact_size(vec2(available, rows as f32 * (size.y + CARD_GAP)), Sense::hover());
    for index in 0..count {
        let (column, row) = ((index % columns) as f32, (index / columns) as f32);
        let corner = area.min + vec2(column * (size.x + CARD_GAP), row * (size.y + CARD_GAP));
        let rect = Rect::from_min_size(corner, size);
        if ui.is_rect_visible(rect) {
            draw(ui, index, rect);
        }
    }
    area.bottom() < ui.clip_rect().bottom() + 600.0
}

pub fn card(ui: &mut Ui, rect: Rect, id: impl std::hash::Hash + std::fmt::Debug, card: Card) -> Response {
    let response = ui.interact(rect, ui.scope_id().with(id), Sense::click());
    let hover = ui.ctx().animate_bool(response.id, response.hovered());
    let picture = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - CARD_CAPTION));
    let painter = ui.painter().clone();
    painter.rect_filled(picture, 12.0, theme::SURFACE);
    match &card.image {
        Some(image) => paint_cover(ui, image, picture, 12),
        None => {
            painter.text(picture.center(), Align2::CENTER_CENTER, icon::IMAGE, theme::icons(24.0), theme::OUTLINE);
        }
    }
    if hover > 0.0 {
        painter.rect_filled(picture, 12.0, Color32::WHITE.gamma_multiply(0.07 * hover));
    }
    let edge = if card.active.is_some() {
        Stroke::new(2.0, theme::ACCENT)
    } else {
        Stroke::new(1.0, Color32::WHITE.gamma_multiply(0.06 + 0.25 * hover))
    };
    painter.rect_stroke(picture, 12.0, edge, StrokeKind::Inside);
    if let Some(badge) = card.badge {
        tag(ui, picture.right_top() + vec2(-8.0, 8.0), Align2::RIGHT_TOP, badge, Color32::from_black_alpha(170), theme::TEXT);
    }
    if let Some(active) = card.active {
        tag(ui, picture.left_top() + vec2(8.0, 8.0), Align2::LEFT_TOP, active, theme::ACCENT, theme::ON_ACCENT);
    }
    line(ui, pos2(picture.left() + 2.0, picture.bottom() + 8.0), rect.width() - 4.0, card.title, theme::bold(13.5), theme::TEXT);
    line(ui, pos2(picture.left() + 2.0, picture.bottom() + 26.0), rect.width() - 4.0, card.detail, theme::text(12.0), theme::FAINT);
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// Fills `rect` without deforming the picture.
pub fn paint_cover(ui: &Ui, image: &TextureHandle, rect: Rect, radius: u8) {
    let size = image.resolution_vec2();
    let scale = (rect.width() / size.x).max(rect.height() / size.y);
    let used = rect.size() / (size * scale);
    let uv = Rect::from_center_size(pos2(0.5, 0.5), used);
    egui::Image::new(image).uv(uv).corner_radius(CornerRadius::same(radius)).paint_at(ui, rect);
}

fn tag(ui: &Ui, corner: Pos2, align: Align2, text: &str, fill: Color32, ink: Color32) {
    let galley = ui.painter().layout_no_wrap(text.into(), theme::bold(11.0), ink);
    let rect = align.anchor_size(corner, galley.size() + vec2(14.0, 6.0));
    ui.painter().rect_filled(rect, rect.height() / 2.0, fill);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, ink);
}

/// A single line of text, cut with an ellipsis when it does not fit.
pub fn line(ui: &Ui, at: Pos2, width: f32, text: &str, font: egui::FontId, ink: Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, ink);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width);
    let galley = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(at, galley, ink);
}

/// Centred message for pages with nothing to show.
pub fn empty(ui: &mut Ui, glyph: char, text: &str, detail: &str) {
    ui.vertical_centered(|ui| {
        ui.add_space(90.0);
        ui.label(egui::RichText::new(glyph).font(theme::icons(40.0)).color(theme::FAINT));
        ui.add_space(8.0);
        ui.label(egui::RichText::new(text).font(theme::bold(17.0)));
        ui.label(egui::RichText::new(detail).color(theme::WEAK));
        ui.add_space(10.0);
    });
}

pub fn loading(ui: &mut Ui) {
    ui.vertical_centered(|ui| {
        ui.add_space(20.0);
        ui.add(egui::Spinner::new().size(24.0).color(theme::ACCENT));
        ui.add_space(20.0);
    });
}
