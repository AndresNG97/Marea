use std::sync::Arc;

use anyhow::Result;
use egui::{Context, Ui, vec2};
use marea_core::ports::{Catalog, CatalogFilter, CatalogItem, CatalogPage, DownloadOption};
use marea_sources::motion_backgrounds::MotionBackgrounds;
use marea_windows::system;

use super::feed::Feed;
use crate::{
    app::{Background, Shared, dialog_frame},
    images::ImageSource,
    jobs::Work,
    theme::{self, icon},
    widgets::{self, Tone},
};

pub struct Explore {
    catalog: Arc<dyn Catalog>,
    filter: CatalogFilter,
    text: String,
    feed: Feed,
    selected: Option<Selected>,
    downloads: Background<(String, Result<Vec<DownloadOption>>)>,
}

struct Selected {
    item: CatalogItem,
    options: Option<Result<Vec<DownloadOption>>>,
}

impl Explore {
    pub fn new(context: &Context) -> Self {
        Self {
            catalog: Arc::new(MotionBackgrounds),
            filter: CatalogFilter::Latest,
            text: String::new(),
            feed: Feed::new(context),
            selected: None,
            downloads: Background::new(context),
        }
    }

    fn loader(&self, cursor: Option<String>) -> impl FnOnce() -> Result<CatalogPage> + Send + use<> {
        let (catalog, filter) = (self.catalog.clone(), self.filter.clone());
        move || catalog.search(&filter, cursor.as_deref())
    }

    fn choose(&mut self, filter: CatalogFilter) {
        self.filter = filter;
        let load = self.loader(None);
        self.feed.restart(load);
    }

    pub fn show(&mut self, ui: &mut Ui, shared: &mut Shared) {
        if self.feed.is_untouched() {
            self.choose(CatalogFilter::Latest);
        }
        ui.horizontal(|ui| {
            widgets::title(ui, "Explorar", &format!("Fondos gratuitos de {}", self.catalog.name()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(18.0);
                if widgets::search_field(ui, &mut self.text, "Buscar, mejor en inglés", 260.0) {
                    let text = self.text.trim().to_owned();
                    self.choose(if text.is_empty() { CatalogFilter::Latest } else { CatalogFilter::Text(text) });
                }
            });
        });
        ui.add_space(6.0);
        let mut chosen = None;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            if widgets::chip(ui, "Novedades", self.filter == CatalogFilter::Latest).clicked() {
                chosen = Some(CatalogFilter::Latest);
            }
            for (label, topic) in self.catalog.topics() {
                let filter = CatalogFilter::Topic((*topic).into());
                if widgets::chip(ui, label, self.filter == filter).clicked() {
                    chosen = Some(filter);
                }
            }
        });
        if let Some(filter) = chosen {
            self.text.clear();
            self.choose(filter);
        }
        ui.add_space(10.0);

        let (catalog, filter) = (self.catalog.clone(), self.filter.clone());
        let detail = self.catalog.name();
        let clicked = self.feed.show(ui, shared, detail, |cursor| move || catalog.search(&filter, cursor.as_deref()));
        if let Some(item) = clicked {
            let (catalog, wanted) = (self.catalog.clone(), item.clone());
            self.downloads.run(move || (wanted.page_url.clone(), catalog.downloads(&wanted)));
            self.selected = Some(Selected { item, options: None });
        }
        self.detail(ui.ctx(), shared);
    }

    fn detail(&mut self, context: &Context, shared: &mut Shared) {
        for (page_url, options) in self.downloads.finished() {
            if let Some(selected) = self.selected.as_mut().filter(|s| s.item.page_url == page_url) {
                selected.options = Some(options);
            }
        }
        let Some(Selected { item, options }) = &self.selected else { return };
        let mut chosen = None;
        let modal = egui::Modal::new(egui::Id::unique("detail")).frame(dialog_frame()).show(context, |ui| {
            let width = 560.0;
            ui.set_width(width);
            let (rect, _) = ui.allocate_exact_size(vec2(width, width * 9.0 / 16.0), egui::Sense::hover());
            if let Some(image) = shared.images.get(ImageSource::Web(item.preview_url.clone())) {
                widgets::paint_cover(ui, &image, rect, 12);
            }
            ui.add_space(6.0);
            ui.label(egui::RichText::new(&item.title).font(theme::bold(18.0)));
            ui.horizontal(|ui| {
                match options {
                    None => {
                        ui.add(egui::Spinner::new().color(theme::ACCENT));
                        ui.label(egui::RichText::new("Buscando descargas…").color(theme::WEAK));
                    }
                    Some(Err(error)) => {
                        ui.label(egui::RichText::new(format!("{error:#}")).color(theme::DANGER));
                    }
                    Some(Ok(options)) => {
                        for (index, option) in options.iter().enumerate() {
                            let tone = if index == 0 { Tone::Primary } else { Tone::Quiet };
                            if widgets::button(ui, Some(icon::DOWNLOAD), &option.label, tone).clicked() {
                                chosen = Some(option.clone());
                            }
                        }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if widgets::icon_button(ui, icon::LINK, "Ver la página original").clicked() {
                        system::open(&item.page_url);
                    }
                });
            });
        });
        let close = modal.should_close();
        if let Some(option) = chosen {
            shared.jobs.add(Work::Download { catalog: self.catalog.clone(), item: item.clone(), option });
            self.selected = None;
        } else if close {
            self.selected = None;
        }
    }
}
