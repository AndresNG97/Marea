use egui::{Context, Ui};
use marea_core::wallpaper::Origin;
use marea_sources::{
    wallpaper_engine::{Project, ProjectKind},
    workshop,
};
use marea_windows::system;

use super::feed::Feed;
use crate::{
    app::Shared,
    images::ImageSource,
    theme::icon,
    widgets::{self, Card, Tone},
};

#[derive(Clone, PartialEq)]
enum View {
    Installed,
    Workshop,
}

pub struct Steam {
    view: View,
    text: String,
    searched: String,
    feed: Feed,
}

impl Steam {
    pub fn new(context: &Context) -> Self {
        Self { view: View::Installed, text: String::new(), searched: String::new(), feed: Feed::new(context) }
    }

    pub fn show(&mut self, ui: &mut Ui, shared: &mut Shared) {
        ui.horizontal(|ui| {
            let detail = match self.view {
                View::Installed => "Haz clic en uno para traerlo a tu biblioteca",
                View::Workshop => "Se abren en Steam: suscríbete y aparecerán en «Instalados»",
            };
            widgets::title(ui, "Wallpaper Engine", detail);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(18.0);
                match self.view {
                    View::Installed => {
                        if widgets::button(ui, Some(icon::REFRESH), "Actualizar", Tone::Quiet).clicked() {
                            shared.refresh_projects();
                        }
                    }
                    View::Workshop => {
                        if widgets::search_field(ui, &mut self.text, "Buscar en el Workshop", 260.0) {
                            self.search();
                        }
                    }
                }
            });
        });
        ui.add_space(6.0);
        let options = [(View::Installed, "Instalados".to_owned()), (View::Workshop, "Buscar en el Workshop".to_owned())];
        if widgets::segmented(ui, &mut self.view, &options) {
            shared.refresh_projects();
        }
        ui.add_space(10.0);
        match self.view {
            View::Installed => installed(ui, shared),
            View::Workshop => self.workshop(ui, shared),
        }
    }

    fn search(&mut self) {
        self.searched = self.text.trim().to_owned();
        let text = self.searched.clone();
        self.feed.restart(move || workshop::search(&text, None));
    }

    fn workshop(&mut self, ui: &mut Ui, shared: &mut Shared) {
        if self.feed.is_untouched() {
            self.search();
        }
        let text = self.searched.clone();
        let clicked =
            self.feed.show(ui, shared, "Workshop de Steam", |cursor| move || workshop::search(&text, cursor.as_deref()));
        if let Some(item) = clicked {
            system::open(workshop::steam_link(&item));
        }
    }
}

fn installed(ui: &mut Ui, shared: &mut Shared) {
    if shared.projects.is_empty() {
        let (text, detail) = match shared.steam {
            Some(_) => ("No tienes fondos instalados", "Busca uno en el Workshop y suscríbete desde Steam."),
            None => ("No encuentro Wallpaper Engine", "Instálalo desde Steam o usa los fondos de «Explorar»."),
        };
        return widgets::empty(ui, icon::STEAM, text, detail);
    }
    let projects = shared.projects.clone();
    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        widgets::grid(ui, projects.len(), |ui, index, rect| {
            let project = &projects[index];
            let added = is_added(shared, project);
            let detail = match (added, project.kind, project.has_clock) {
                (true, ..) => "Ya está en tu biblioteca",
                (_, ProjectKind::Video, _) => "Vídeo · se copia tal cual",
                (_, _, true) => "Se convierte a vídeo · tiene reloj",
                _ => "Se convierte a vídeo",
            };
            let card = Card {
                image: project.preview.clone().and_then(|p| shared.images.get(ImageSource::File(p))),
                title: &project.title,
                detail,
                badge: Some(match project.kind {
                    ProjectKind::Video => "Vídeo",
                    ProjectKind::Scene => "Escena",
                    ProjectKind::Web => "Web",
                }),
                active: project.in_use.then_some("Tu fondo actual"),
            };
            let response = widgets::card(ui, rect, &project.id, card);
            let hint = match (project.kind, project.has_clock) {
                (ProjectKind::Video, _) => "Se copia a tu biblioteca",
                (_, true) => {
                    "Wallpaper Engine lo dibuja una vez y se graba en bucle.\nEl reloj quedaría parado: si lo muestra, ocúltalo antes en Wallpaper Engine."
                }
                _ => "Wallpaper Engine lo dibuja una vez y se graba en bucle",
            };
            if response.on_hover_text(hint).clicked() {
                shared.add_project(project);
            }
        });
    });
}

fn is_added(shared: &Shared, project: &Project) -> bool {
    shared.wallpapers.iter().any(|w| matches!(&w.origin, Origin::WallpaperEngine { project: id } if *id == project.id))
}
