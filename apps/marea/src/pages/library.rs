use egui::Ui;
use marea_core::wallpaper::{Origin, Wallpaper};
use marea_windows::system;

use super::Page;
use crate::{
    app::Shared,
    images::ImageSource,
    jobs::Work,
    theme::{self, icon},
    widgets::{self, Card, Tone},
};

const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mov", "m4v", "webm", "mkv", "avi", "wmv", "gif"];

pub fn show(ui: &mut Ui, shared: &mut Shared, page: &mut Page) {
    ui.horizontal(|ui| {
        widgets::title(ui, "Biblioteca", "Haz clic en un fondo para ponerlo. Clic derecho para más opciones.");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add_space(18.0);
            if widgets::button(ui, Some(icon::ADD), "Añadir vídeo", Tone::Primary).clicked()
                && let Some(paths) = rfd::FileDialog::new().add_filter("Vídeo", VIDEO_EXTENSIONS).pick_files()
            {
                for path in paths {
                    shared.jobs.add(Work::Copy { path });
                }
            }
        });
    });
    ui.add_space(8.0);

    if shared.monitors.len() > 1 {
        let mut options = vec![(None, "Todas las pantallas".to_owned())];
        options.extend(shared.monitors.iter().enumerate().map(|(i, m)| {
            (Some(m.key.clone()), format!("Pantalla {} · {}×{}", i + 1, m.area.full.width(), m.area.full.height()))
        }));
        let mut target = shared.target.clone();
        widgets::segmented(ui, &mut target, &options);
        shared.target = target;
        ui.add_space(8.0);
    }

    if shared.wallpapers.is_empty() {
        return welcome(ui, shared, page);
    }
    if !shared.autostart && (shared.settings.default_wallpaper.is_some() || !shared.settings.monitors.is_empty()) {
        egui::Frame::new().fill(theme::SURFACE).corner_radius(12).inner_margin(egui::Margin::symmetric(16, 10)).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(36.0);
                ui.label("¿Quieres que tu fondo se ponga solo al encender el ordenador?");
                if widgets::button(ui, None, "Sí, activar", Tone::Quiet).clicked() {
                    shared.set_autostart(true);
                }
            });
        });
        ui.add_space(8.0);
    }

    let wallpapers = shared.wallpapers.clone();
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        widgets::grid(ui, wallpapers.len(), |ui, index, rect| {
            let wallpaper = &wallpapers[index];
            let detail = format!(
                "{} · {} · {}",
                wallpaper.video.resolution_label(),
                wallpaper.video.fps_label(),
                origin_label(&wallpaper.origin)
            );
            let active = active_label(shared, &wallpaper.id);
            let card = Card {
                image: shared.images.get(ImageSource::File(shared.library.thumbnail_path(&wallpaper.id))),
                title: &wallpaper.title,
                detail: &detail,
                badge: None,
                active: active.as_deref(),
            };
            let response = widgets::card(ui, rect, &wallpaper.id, card);
            if response.clicked() {
                shared.show_on_desktop(&wallpaper.id);
            }
            response.context_menu(|ui| menu(ui, shared, wallpaper));
        });
    });
}

fn menu(ui: &mut Ui, shared: &mut Shared, wallpaper: &Wallpaper) {
    ui.set_min_width(190.0);
    if ui.button("Poner en todas las pantallas").clicked() {
        shared.settings.assign_everywhere(&wallpaper.id);
        shared.apply();
    }
    for (index, key) in shared.monitors.iter().map(|m| m.key.clone()).enumerate().collect::<Vec<_>>() {
        if ui.button(format!("Poner en la pantalla {}", index + 1)).clicked() {
            shared.settings.assign(&key, &wallpaper.id);
            shared.apply();
        }
    }
    ui.separator();
    if ui.button("Abrir su carpeta").clicked() {
        system::open(shared.library.folder(&wallpaper.id));
    }
    if let Origin::Online { page_url, .. } = &wallpaper.origin
        && ui.button("Ver la página original").clicked()
    {
        system::open(page_url);
    }
    if ui.button(egui::RichText::new("Borrar…").color(theme::DANGER)).clicked() {
        shared.deleting = Some(wallpaper.clone());
    }
}

/// First steps: the wallpaper the user already loves is one click away.
fn welcome(ui: &mut Ui, shared: &mut Shared, page: &mut Page) {
    let favourite = shared.projects.iter().find(|p| p.in_use).cloned();
    match favourite {
        Some(project) => {
            widgets::empty(
                ui,
                icon::RECORD,
                &format!("Tu fondo «{}» está listo para traerlo", project.title),
                "Se convierte una sola vez en un vídeo en bucle, y desde entonces apenas consume.",
            );
            ui.vertical_centered(|ui| {
                ui.add_enabled_ui(shared.jobs.current().is_none(), |ui| {
                    if widgets::button(ui, Some(icon::RECORD), "Traer mi fondo", Tone::Primary).clicked() {
                        shared.add_project(&project);
                    }
                });
            });
        }
        None => {
            widgets::empty(ui, icon::IMAGE, "Todavía no hay fondos", "Descarga uno o arrastra aquí cualquier vídeo.");
            ui.vertical_centered(|ui| {
                if widgets::button(ui, Some(icon::EXPLORE), "Explorar fondos", Tone::Primary).clicked() {
                    *page = Page::Explore;
                }
            });
        }
    }
}

fn active_label(shared: &Shared, id: &str) -> Option<String> {
    let shown: Vec<usize> = shared
        .monitors
        .iter()
        .enumerate()
        .filter(|(_, m)| shared.settings.wallpaper_for(&m.key) == Some(id))
        .map(|(i, _)| i + 1)
        .collect();
    match shown.as_slice() {
        [] => None,
        all if all.len() == shared.monitors.len() => Some("En uso".into()),
        some => Some(format!("Pantalla {}", some.iter().map(usize::to_string).collect::<Vec<_>>().join(", "))),
    }
}

fn origin_label(origin: &Origin) -> &str {
    match origin {
        Origin::LocalFile => "Archivo propio",
        Origin::WallpaperEngine { .. } => "Wallpaper Engine",
        Origin::Online { provider, .. } => provider,
    }
}
