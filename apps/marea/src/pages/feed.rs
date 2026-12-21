//! An online list that keeps growing as the user scrolls.

use anyhow::Result;
use egui::{Context, Ui};
use marea_core::ports::{CatalogItem, CatalogPage};

use crate::{
    app::{Background, Shared},
    images::ImageSource,
    theme::icon,
    widgets::{self, Card, Tone},
};

pub struct Feed {
    items: Vec<CatalogItem>,
    next: Option<String>,
    loading: bool,
    error: Option<String>,
    /// Answers to older searches are ignored.
    generation: u64,
    background: Background<(u64, Result<CatalogPage>)>,
}

impl Feed {
    pub fn new(context: &Context) -> Self {
        Self { items: Vec::new(), next: None, loading: false, error: None, generation: 0, background: Background::new(context) }
    }

    pub fn is_untouched(&self) -> bool {
        self.generation == 0
    }

    pub fn restart(&mut self, load: impl FnOnce() -> Result<CatalogPage> + Send + 'static) {
        self.items.clear();
        self.next = None;
        self.generation += 1;
        self.request(load);
    }

    fn request(&mut self, load: impl FnOnce() -> Result<CatalogPage> + Send + 'static) {
        self.loading = true;
        self.error = None;
        let generation = self.generation;
        self.background.run(move || (generation, load()));
    }

    /// Draws the list; returns the item the user clicked. `more` loads the page after a cursor.
    pub fn show<L>(&mut self, ui: &mut Ui, shared: &mut Shared, detail: &str, more: impl FnOnce(Option<String>) -> L) -> Option<CatalogItem>
    where
        L: FnOnce() -> Result<CatalogPage> + Send + 'static,
    {
        for (generation, result) in self.background.finished() {
            if generation != self.generation {
                continue;
            }
            self.loading = false;
            match result {
                Ok(page) => {
                    self.next = page.next;
                    let known = self.items.len();
                    for item in page.items {
                        if !self.items.iter().any(|i| i.page_url == item.page_url) {
                            self.items.push(item);
                        }
                    }
                    if self.items.len() == known {
                        self.next = None;
                    }
                }
                Err(error) => self.error = Some(format!("{error:#}")),
            }
        }

        let mut clicked = None;
        let mut near_end = false;
        let mut retry = false;
        egui::ScrollArea::vertical().id_salt(self.generation).auto_shrink(false).show(ui, |ui| {
            near_end = widgets::grid(ui, self.items.len(), |ui, index, rect| {
                let item = &self.items[index];
                let card = Card {
                    image: shared.images.get(ImageSource::Web(item.preview_url.clone())),
                    title: &item.title,
                    detail,
                    badge: item.badge.as_deref(),
                    active: None,
                };
                if widgets::card(ui, rect, &item.page_url, card).clicked() {
                    clicked = Some(item.clone());
                }
            });
            if self.loading {
                widgets::loading(ui);
            } else if let Some(error) = &self.error {
                widgets::empty(ui, icon::REFRESH, "No se pudo cargar", error);
                ui.vertical_centered(|ui| retry = widgets::button(ui, Some(icon::REFRESH), "Reintentar", Tone::Quiet).clicked());
            } else if self.items.is_empty() {
                widgets::empty(ui, icon::SEARCH, "Nada por aquí", "Prueba con otras palabras, mejor en inglés");
            }
        });
        if retry || (near_end && !self.loading && self.error.is_none() && self.next.is_some()) {
            let load = more(self.next.clone());
            self.request(load);
        }
        clicked
    }
}
