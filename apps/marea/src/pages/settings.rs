use egui::Ui;
use marea_core::{
    pause::CoverRule,
    settings::{FPS_LIMITS, Fit},
};
use marea_windows::{engine_link, system};

use crate::{
    app::Shared,
    theme::{self, icon},
    widgets::{self, Tone},
};

pub fn show(ui: &mut Ui, shared: &mut Shared) {
    widgets::title(ui, "Ajustes", "Los cambios se aplican al momento");
    ui.add_space(10.0);
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.set_max_width(780.0);
        let before = shared.settings.clone();

        group(ui, "General", |ui| {
            row(ui, "Empezar con Windows", "Pone el fondo al encender. Esta ventana no se abre.", |ui| {
                let mut on = shared.autostart;
                if widgets::toggle(ui, &mut on).changed() {
                    shared.set_autostart(on);
                }
            });
            row(ui, "Encaje en la pantalla", "Cuando el fondo y la pantalla no tienen la misma forma.", |ui| {
                widgets::segmented(
                    ui,
                    &mut shared.settings.fit,
                    &[(Fit::Cover, "Rellenar".into()), (Fit::Contain, "Entero".into()), (Fit::Stretch, "Estirar".into())],
                );
            });
        });

        group(ui, "Ahorro", |ui| {
            let detail = fps_detail(shared);
            row(ui, "FPS máximos", &detail, |ui| {
                let options = FPS_LIMITS.map(|limit| (limit, limit.map_or("Original".into(), |fps| fps.to_string())));
                widgets::segmented(ui, &mut shared.settings.max_fps, &options);
            });
            row(ui, "Descansar", "Mientras descansa no usa la gráfica y suelta la memoria.", |ui| {
                widgets::segmented(
                    ui,
                    &mut shared.settings.pause.when_covered,
                    &[
                        (CoverRule::Covered, "Si no se ve".into()),
                        (CoverRule::Fullscreen, "Solo con juegos".into()),
                        (CoverRule::Never, "Nunca".into()),
                    ],
                );
            });
            row(ui, "Descansar con batería", "Solo afecta a portátiles.", |ui| {
                widgets::toggle(ui, &mut shared.settings.pause.on_battery);
            });
        });

        group(ui, "Conversión de escenas", |ui| {
            row(ui, "Duración del bucle", "Más larga se repite menos, pero ocupa y tarda más.", |ui| {
                let options = [30u32, 60, 120].map(|s| (s, format!("{s} s")));
                widgets::segmented(ui, &mut shared.settings.recording.seconds, &options);
            });
            row(ui, "Calidad", "Alta es casi idéntica al original.", |ui| {
                let options = [(75u32, "Ligera".into()), (88, "Alta".into()), (95, "Máxima".into())];
                widgets::segmented(ui, &mut shared.settings.recording.quality, &options);
            });
        });

        group(ui, "Archivos", |ui| {
            row(ui, "Carpeta de la biblioteca", &shared.library.root().display().to_string(), |ui| {
                if widgets::button(ui, Some(icon::FOLDER), "Abrir", Tone::Quiet).clicked() {
                    let _ = std::fs::create_dir_all(shared.library.root());
                    system::open(shared.library.root());
                }
            });
            row(ui, "Quitar el fondo", "Apaga el motor y vuelve el fondo normal de Windows.", |ui| {
                if widgets::button(ui, None, "Quitar", Tone::Quiet).clicked() {
                    shared.settings.default_wallpaper = None;
                    shared.settings.monitors.clear();
                    if let Err(error) = shared.settings.save(&shared.home) {
                        shared.fail(&error);
                    }
                    engine_link::send(engine_link::Command::Quit);
                }
            });
        });
        ui.add_space(30.0);

        let changed = shared.settings.fit != before.fit
            || shared.settings.max_fps != before.max_fps
            || shared.settings.pause != before.pause
            || shared.settings.recording != before.recording;
        if changed {
            shared.save_preferences();
        }
    });
}

/// Says what the limit really does to what is on the desktop, since it cannot add frames.
fn fps_detail(shared: &Shared) -> String {
    let fastest = shared
        .wallpapers
        .iter()
        .filter(|w| shared.monitors.iter().any(|m| shared.settings.wallpaper_for(&m.key) == Some(&w.id)))
        .map(|w| w.video.fps.round() as u32)
        .max();
    match (fastest, shared.settings.max_fps) {
        (None, _) => "Menos FPS, menos consumo y menos fluidez.".into(),
        (Some(video), Some(limit)) if limit < video => format!("Tu fondo tiene {video} FPS y ahora se muestra a {limit}."),
        (Some(video), _) => format!("Tu fondo tiene {video} FPS y se muestran todos. Más alto no lo hará más fluido."),
    }
}

fn group(ui: &mut Ui, name: &str, content: impl FnOnce(&mut Ui)) {
    ui.add_space(6.0);
    ui.label(egui::RichText::new(name).font(theme::bold(13.0)).color(theme::WEAK));
    egui::Frame::new().stroke(egui::Stroke::new(1.0, theme::OUTLINE)).corner_radius(14).inner_margin(egui::Margin::symmetric(18, 6)).show(ui, content);
    ui.add_space(8.0);
}

fn row(ui: &mut Ui, name: &str, detail: &str, control: impl FnOnce(&mut Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(54.0);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.add_space(8.0);
            ui.label(name);
            ui.label(egui::RichText::new(detail).font(theme::text(12.0)).color(theme::FAINT));
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
    });
}
