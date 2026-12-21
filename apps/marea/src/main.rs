//! The library window. It can be closed at any time: the engine keeps the wallpaper alive on its own.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod chrome;
mod images;
mod jobs;
mod pages;
#[cfg(test)]
mod tests;
mod theme;
mod widgets;

use marea_windows::{desktop, process};
use pages::Page;

const TITLE: &str = "Marea";

fn main() -> eframe::Result {
    let Some(_only_one) = process::claim_single_instance("MareaWindowInstance") else {
        desktop::bring_to_front(TITLE);
        return Ok(());
    };
    let icon = image::load_from_memory(include_bytes!("../../../assets/marea.png")).expect("icon").into_rgba8();
    let viewport = egui::ViewportBuilder::default()
        .with_title(TITLE)
        .with_inner_size([1180.0, 760.0])
        .with_min_inner_size([820.0, 540.0])
        .with_decorations(false)
        .with_icon(egui::IconData { width: icon.width(), height: icon.height(), rgba: icon.into_raw() });
    let options = eframe::NativeOptions { viewport, centered: true, ..Default::default() };
    // `marea explore`, `marea steam`, `marea settings`: opens on that page.
    let page = std::env::args().nth(1).and_then(|name| Page::from_name(&name)).unwrap_or(Page::Library);
    eframe::run_native("Marea", options, Box::new(move |context| Ok(Box::new(app::App::new(&context.egui_ctx, page)))))
}
