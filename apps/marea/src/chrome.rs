//! Window frame: our own title bar and resize edges.

use egui::{Align2, Color32, Context, CursorIcon, Rect, ResizeDirection, Sense, Ui, UiBuilder, ViewportCommand, pos2, vec2};

use crate::theme::{self, icon};

pub const TITLE_HEIGHT: f32 = 40.0;
const BUTTON_WIDTH: f32 = 46.0;
const EDGE: f32 = 5.0;

fn is_maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Buttons on the right, and the rest of the strip moves the window.
pub fn title_bar(ui: &mut Ui, strip: Rect) {
    let ctx = ui.ctx().clone();
    ui.scope_builder(UiBuilder::new().max_rect(strip), |ui| {
        let handle = Rect::from_min_max(strip.min, pos2(strip.right() - BUTTON_WIDTH * 3.0, strip.bottom()));
        let drag = ui.interact(handle, ui.scope_id().with("drag"), Sense::click_and_drag());
        if drag.double_clicked() {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized(&ctx)));
        } else if drag.drag_started() {
            ctx.send_viewport_cmd(ViewportCommand::StartDrag);
        }
        let middle = if is_maximized(&ctx) { icon::RESTORE } else { icon::MAXIMIZE };
        for (index, glyph) in [icon::MINIMIZE, middle, icon::CLOSE].into_iter().enumerate() {
            let left = strip.right() - BUTTON_WIDTH * (3 - index) as f32;
            let rect = Rect::from_min_size(pos2(left, strip.top()), vec2(BUTTON_WIDTH, TITLE_HEIGHT));
            let response = ui.interact(rect, ui.scope_id().with(("window", index)), Sense::click());
            if response.hovered() {
                let fill = if index == 2 { Color32::from_rgb(0xc4, 0x2b, 0x1c) } else { theme::SURFACE_HOVER };
                ui.painter().rect_filled(rect, 0.0, fill);
            }
            let ink = if response.hovered() { theme::TEXT } else { theme::WEAK };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, theme::icons(10.0), ink);
            if response.clicked() {
                ctx.send_viewport_cmd(match index {
                    0 => ViewportCommand::Minimized(true),
                    1 => ViewportCommand::Maximized(!is_maximized(&ctx)),
                    _ => ViewportCommand::Close,
                });
            }
        }
    });
}

pub fn resize_edges(ctx: &Context) {
    if is_maximized(ctx) {
        return;
    }
    let area = ctx.content_rect();
    let Some(pointer) = ctx.input(|i| i.pointer.hover_pos()) else { return };
    let (left, right) = (pointer.x - area.left() < EDGE, area.right() - pointer.x < EDGE);
    let (top, bottom) = (pointer.y - area.top() < EDGE, area.bottom() - pointer.y < EDGE);
    let (direction, cursor) = match (left, right, top, bottom) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNorthWest),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNorthEast),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeSouthWest),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeSouthEast),
        (true, ..) => (ResizeDirection::West, CursorIcon::ResizeWest),
        (_, true, ..) => (ResizeDirection::East, CursorIcon::ResizeEast),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeNorth),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeSouth),
        _ => return,
    };
    ctx.set_cursor_icon(cursor);
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
    }
}
