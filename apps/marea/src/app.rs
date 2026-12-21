use std::{
    path::PathBuf,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

use egui::{Align2, Color32, Context, Frame, Margin, Panel, Rect, Sense, Ui, ViewportCommand, pos2, vec2};
use marea_core::{importer::Importer, library::Library, settings::Settings, wallpaper::Wallpaper};
use marea_sources::wallpaper_engine::{Project, WallpaperEngine};
use marea_windows::{
    autostart,
    desktop::{self, Monitor},
    engine_link::{self, Command, Status},
    ffmpeg::Ffmpeg,
    inspector::MediaFoundationInspector,
    paths,
    process::{ProcessMeter, Usage},
    system,
};

use crate::{
    chrome,
    images::Images,
    jobs::{Jobs, Work},
    pages::{Page, explore::Explore, library, settings, steam::Steam},
    theme::{self, icon},
    widgets::{self, Tone},
};

const MEASURE_EVERY: Duration = Duration::from_secs(1);
const ENGINE_CARD_HEIGHT: f32 = 62.0;
const NOTICE_TIME: Duration = Duration::from_secs(8);

pub struct App {
    pub shared: Shared,
    page: Page,
    explore: Explore,
    steam: Steam,
}

/// What every page can see and do.
pub struct Shared {
    pub context: Context,
    pub home: PathBuf,
    pub settings: Settings,
    pub library: Library,
    pub wallpapers: Vec<Wallpaper>,
    pub monitors: Vec<Monitor>,
    /// Where a click on a wallpaper goes: one monitor, or all of them.
    pub target: Option<String>,
    pub steam: Option<WallpaperEngine>,
    pub projects: Vec<Project>,
    pub images: Images,
    pub jobs: Jobs,
    pub autostart: bool,
    pub deleting: Option<Wallpaper>,
    engine: EngineView,
    notice: Option<Notice>,
}

#[derive(Default)]
struct EngineView {
    status: Option<Status>,
    meter: Option<ProcessMeter>,
    usage: Usage,
    measured: Option<Instant>,
}

struct Notice {
    text: String,
    failed: bool,
    /// Offers to put this one on the desktop.
    wallpaper: Option<String>,
    until: Instant,
}

impl App {
    pub fn new(context: &Context, page: Page) -> Self {
        theme::apply(context);
        let home = paths::home();
        let library = Library::new(paths::library());
        library.discard_drafts();
        let importer = Importer {
            library: library.clone(),
            inspector: Arc::new(MediaFoundationInspector),
            converter: Ffmpeg::find().map(|f| Arc::new(f) as _),
        };
        let mut shared = Shared {
            context: context.clone(),
            settings: Settings::load(&home),
            wallpapers: library.list(),
            library,
            home,
            monitors: desktop::monitors(),
            target: None,
            steam: system::steam_folder().and_then(|s| WallpaperEngine::find(&s)),
            projects: Vec::new(),
            images: Images::new(context),
            jobs: Jobs::new(importer, context),
            autostart: autostart::is_enabled(),
            deleting: None,
            engine: EngineView::default(),
            notice: None,
        };
        shared.refresh_projects();
        // After a restart of the computer or an update the engine may not be there.
        if shared.settings.default_wallpaper.is_some() || !shared.settings.monitors.is_empty() {
            shared.apply();
        }
        Self { shared, page, explore: Explore::new(context), steam: Steam::new(context) }
    }
}

impl Shared {
    pub fn refresh_projects(&mut self) {
        self.projects = self.steam.as_ref().map(WallpaperEngine::projects).unwrap_or_default();
    }

    /// Saves the settings and makes the engine follow them.
    pub fn apply(&mut self) {
        let engine = std::env::current_exe().map(|exe| exe.with_file_name(engine_link::ENGINE_EXE));
        let result = self
            .settings
            .save(&self.home)
            .and_then(|()| Ok(engine?))
            .and_then(|engine| engine_link::apply(&engine));
        if let Err(error) = result {
            self.fail(&error);
        }
        self.engine.measured = None;
    }

    /// Like `apply`, but never starts an engine that has nothing to show.
    pub fn save_preferences(&mut self) {
        match self.settings.save(&self.home) {
            Ok(()) => _ = engine_link::send(Command::Reload),
            Err(error) => self.fail(&error),
        }
    }

    pub fn show_on_desktop(&mut self, wallpaper: &str) {
        match &self.target {
            Some(monitor) => self.settings.assign(monitor, wallpaper),
            None => self.settings.assign_everywhere(wallpaper),
        }
        self.apply();
    }

    pub fn set_autostart(&mut self, on: bool) {
        let result = std::env::current_exe()
            .map_err(Into::into)
            .and_then(|exe| autostart::set(on.then(|| exe.with_file_name(engine_link::ENGINE_EXE)).as_deref()));
        if let Err(error) = result {
            self.fail(&error);
        }
        self.autostart = autostart::is_enabled();
    }

    pub fn add_project(&mut self, project: &Project) {
        let Some(engine) = self.steam.clone() else { return };
        // The sharpest monitor decides; the others scale it down.
        let size = self.monitors.iter().map(|m| m.area.full).max_by_key(|r| r.area()).map_or((1920, 1080), |r| (r.width() as u32, r.height() as u32));
        self.jobs.add(Work::Project { engine, project: project.clone(), size, preferences: self.settings.recording });
    }

    #[cfg(test)]
    pub fn notice_text(&self) -> Option<&str> {
        self.notice.as_ref().map(|n| n.text.as_str())
    }

    pub fn fail(&mut self, error: &anyhow::Error) {
        self.notice = Some(Notice { text: format!("{error:#}"), failed: true, wallpaper: None, until: Instant::now() + NOTICE_TIME * 2 });
    }

    pub fn delete(&mut self, wallpaper: &Wallpaper) {
        self.settings.forget(&wallpaper.id);
        self.apply();
        // The engine lets go of the file as soon as it reads the new settings.
        let result = (0..20).find_map(|attempt| match self.library.remove(&wallpaper.id) {
            Ok(()) => Some(Ok(())),
            Err(error) if attempt == 19 => Some(Err(error)),
            Err(_) => {
                thread::sleep(Duration::from_millis(50));
                None
            }
        });
        if let Some(Err(error)) = result {
            self.fail(&error);
        }
        self.wallpapers = self.library.list();
    }

    fn update(&mut self) {
        self.images.collect();
        match self.jobs.advance() {
            Some(Ok(wallpaper)) => {
                self.wallpapers = self.library.list();
                self.notice = Some(Notice {
                    text: format!("«{}» ya está en tu biblioteca", wallpaper.title),
                    failed: false,
                    wallpaper: Some(wallpaper.id),
                    until: Instant::now() + NOTICE_TIME,
                });
            }
            Some(Err(error)) => self.fail(&error),
            None => {}
        }
        if self.engine.measured.is_none_or(|m| m.elapsed() >= MEASURE_EVERY) {
            self.measure();
        }
        for file in self.context.input(|i| i.raw.dropped_files.clone()) {
            self.jobs.add(Work::Copy { path: file.path().to_path_buf() });
        }
        let pace = if self.jobs.current().is_some() { Duration::from_millis(100) } else { MEASURE_EVERY };
        self.context.request_repaint_after(pace);
    }

    fn measure(&mut self) {
        let engine = &mut self.engine;
        engine.measured = Some(Instant::now());
        engine.status = engine_link::status();
        let id = engine_link::process_id();
        if engine.meter.as_ref().map(|m| m.id) != id {
            engine.meter = id.and_then(ProcessMeter::new);
        }
        engine.usage = engine.meter.as_mut().map(ProcessMeter::sample).unwrap_or_default();
        // The tray menu may have paused or resumed.
        self.settings.paused = Settings::load(&self.home).paused;
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
    }
}

impl App {
    pub fn draw(&mut self, ui: &mut Ui) {
        let context = ui.ctx().clone();
        self.shared.update();
        if context.input(|i| i.viewport().close_requested()) && self.shared.jobs.current().is_some() {
            context.send_viewport_cmd(ViewportCommand::CancelClose);
            self.shared.fail(&anyhow::anyhow!("Hay un fondo a medias: espera a que termine o cancélalo antes de cerrar"));
        }

        let sidebar = Frame::new().fill(theme::SIDEBAR).inner_margin(Margin::same(14));
        Panel::left("sidebar").exact_size(212.0).resizable(false).show_separator_line(false).frame(sidebar).show(ui, |ui| self.sidebar(ui));

        let content = Frame::new().fill(theme::BACKGROUND).inner_margin(Margin { left: 28, right: 10, top: 40, bottom: 0 });
        egui::CentralPanel::default().frame(content).show(ui, |ui| match self.page {
            Page::Library => library::show(ui, &mut self.shared, &mut self.page),
            Page::Explore => self.explore.show(ui, &mut self.shared),
            Page::Steam => self.steam.show(ui, &mut self.shared),
            Page::Settings => settings::show(ui, &mut self.shared),
        });

        let window = context.content_rect();
        chrome::title_bar(ui, Rect::from_min_size(window.min, vec2(window.width(), chrome::TITLE_HEIGHT)));
        chrome::resize_edges(&context);
        self.job_bar(&context);
        self.notice(&context);
        self.confirm_delete(&context);
    }
}

impl App {
    fn sidebar(&mut self, ui: &mut Ui) {
        ui.add_space(4.0);
        ui.label(egui::RichText::new("Marea").font(theme::bold(20.0)));
        ui.add_space(18.0);
        ui.spacing_mut().item_spacing.y = 4.0;
        for (page, glyph, label) in [
            (Page::Library, icon::LIBRARY, "Biblioteca"),
            (Page::Explore, icon::EXPLORE, "Explorar"),
            (Page::Steam, icon::STEAM, "Wallpaper Engine"),
            (Page::Settings, icon::SETTINGS, "Ajustes"),
        ] {
            let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::click());
            let selected = self.page == page;
            if selected || response.hovered() {
                ui.painter().rect_filled(rect, 10.0, if selected { theme::SURFACE_HOVER } else { theme::SURFACE });
            }
            let ink = if selected { theme::TEXT } else { theme::WEAK };
            let glyph_ink = if selected { theme::ACCENT } else { theme::WEAK };
            ui.painter().text(pos2(rect.left() + 22.0, rect.center().y), Align2::CENTER_CENTER, glyph, theme::icons(16.0), glyph_ink);
            ui.painter().text(pos2(rect.left() + 42.0, rect.center().y), Align2::LEFT_CENTER, label, theme::text(14.0), ink);
            if response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                self.page = page;
            }
        }
        let free = ui.available_rect_before_wrap();
        let card = Rect::from_min_max(pos2(free.left(), free.bottom() - ENGINE_CARD_HEIGHT), free.max);
        ui.scope_builder(egui::UiBuilder::new().max_rect(card), |ui| self.engine_card(ui));
    }

    fn engine_card(&mut self, ui: &mut Ui) {
        let shared = &mut self.shared;
        let (color, text) = match shared.engine.status {
            Some(Status::Playing) => (theme::GOOD, "En marcha"),
            Some(Status::Resting) => (theme::GOOD, "Descansando"),
            Some(Status::PausedByUser) => (theme::ACCENT, "En pausa"),
            Some(Status::Failed) => (theme::DANGER, "No se puede mostrar"),
            Some(Status::Idle) | None => (theme::FAINT, "Sin fondo"),
        };
        let hint = match shared.engine.status {
            Some(Status::Resting) => "Hay ventanas tapando el escritorio, así que no gasta nada",
            Some(Status::Playing) => "Consumo real del motor ahora mismo",
            _ => "Elige un fondo en la biblioteca",
        };
        let usage = shared.engine.usage;
        let card = Frame::new().fill(theme::SURFACE).corner_radius(12).inner_margin(12).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_height(ENGINE_CARD_HEIGHT - 24.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(vec2(8.0, 16.0), Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4.0, color);
                        ui.label(egui::RichText::new(text).font(theme::bold(13.0)));
                    });
                    let detail = match shared.engine.meter {
                        Some(_) => format!("{:.1} % CPU · {:.0} MB", usage.cpu, usage.memory_mb).replace('.', ","),
                        None => "Motor apagado".into(),
                    };
                    ui.label(egui::RichText::new(detail).font(theme::text(12.0)).color(theme::WEAK));
                });
                if matches!(shared.engine.status, Some(Status::Playing | Status::Resting | Status::PausedByUser)) {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (glyph, hint) = if shared.settings.paused { (icon::PLAY, "Reanudar") } else { (icon::PAUSE, "Pausar") };
                        if widgets::icon_button(ui, glyph, hint).clicked() {
                            shared.settings.paused = !shared.settings.paused;
                            shared.apply();
                        }
                    });
                }
            });
        });
        card.response.on_hover_text(hint);
    }

    fn job_bar(&mut self, context: &Context) {
        let jobs = &self.shared.jobs;
        let Some(job) = jobs.current() else { return };
        floating(context, "job", -20.0, |ui| {
            ui.set_width(420.0);
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(370.0);
                    let queue = if jobs.waiting() > 0 { format!("  ·  {} en espera", jobs.waiting()) } else { String::new() };
                    let title = match job.is_cancelled() {
                        true => "Cancelando…".into(),
                        false => format!("{} «{}»{queue}", job.verb, job.title),
                    };
                    ui.add(egui::Label::new(egui::RichText::new(title).font(theme::bold(13.5))).truncate());
                    let detail = match job.progress() {
                        Some(value) => format!("{:.0} %", value * 100.0),
                        None => format!("Preparando… {} s", job.started.elapsed().as_secs()),
                    };
                    let (bar, _) = ui.allocate_exact_size(vec2(ui.available_width(), 5.0), Sense::hover());
                    ui.painter().rect_filled(bar, 2.5, theme::OUTLINE);
                    let done = Rect::from_min_size(bar.min, vec2(bar.width() * job.progress().unwrap_or(0.0), bar.height()));
                    ui.painter().rect_filled(done, 2.5, theme::ACCENT);
                    ui.label(egui::RichText::new(detail).font(theme::text(12.0)).color(theme::WEAK));
                });
                if widgets::icon_button(ui, icon::CLOSE, "Cancelar").clicked() {
                    job.cancel();
                }
            });
        });
    }

    fn notice(&mut self, context: &Context) {
        let Some(notice) = self.shared.notice.take_if(|n| n.until > Instant::now()) else {
            self.shared.notice = None;
            return;
        };
        let mut closed = false;
        let mut chosen = None;
        let height = if self.shared.jobs.current().is_some() { -112.0 } else { -20.0 };
        floating(context, "notice", height, |ui| {
            ui.horizontal(|ui| {
                // As tall as its buttons from the start, so the text is centred with them.
                ui.set_min_height(36.0);
                let (glyph, ink) = if notice.failed { (icon::CLOSE, theme::DANGER) } else { (icon::CHECK, theme::GOOD) };
                ui.label(egui::RichText::new(glyph).font(theme::icons(15.0)).color(ink));
                ui.scope(|ui| {
                    ui.set_max_width(460.0);
                    ui.add(egui::Label::new(&notice.text).wrap());
                });
                if let Some(id) = &notice.wallpaper
                    && widgets::button(ui, None, "Poner de fondo", Tone::Primary).clicked()
                {
                    chosen = Some(id.clone());
                    closed = true;
                }
                closed |= widgets::icon_button(ui, icon::CLOSE, "Cerrar").clicked();
            });
        });
        if !closed {
            self.shared.notice = Some(notice);
        }
        if let Some(id) = chosen {
            self.shared.show_on_desktop(&id);
        }
    }

    fn confirm_delete(&mut self, context: &Context) {
        let Some(wallpaper) = self.shared.deleting.clone() else { return };
        let mut decision = None;
        let modal = egui::Modal::new(egui::Id::unique("delete")).frame(dialog_frame()).show(context, |ui| {
            ui.set_width(360.0);
            ui.label(egui::RichText::new(format!("¿Borrar «{}»?", wallpaper.title)).font(theme::bold(17.0)));
            ui.label(egui::RichText::new("Se elimina el vídeo de tu biblioteca. No se puede deshacer.").color(theme::WEAK));
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                if widgets::button(ui, None, "Borrar", Tone::Danger).clicked() {
                    decision = Some(true);
                }
                if widgets::button(ui, None, "Cancelar", Tone::Quiet).clicked() {
                    decision = Some(false);
                }
            });
        });
        if decision.is_some() || modal.should_close() {
            self.shared.deleting = None;
        }
        if decision == Some(true) {
            self.shared.delete(&wallpaper);
        }
    }
}

pub fn dialog_frame() -> Frame {
    Frame::new().fill(theme::SURFACE).corner_radius(16).inner_margin(22).stroke(egui::Stroke::new(1.0, theme::OUTLINE))
}

fn floating(context: &Context, id: &str, offset: f32, content: impl FnOnce(&mut Ui)) {
    egui::Area::new(egui::Id::unique(id)).order(egui::Order::Foreground).anchor(Align2::CENTER_BOTTOM, vec2(106.0, offset)).show(context, |ui| {
        Frame::new()
            .fill(theme::SURFACE_HOVER)
            .corner_radius(14)
            .inner_margin(Margin::symmetric(16, 12))
            .stroke(egui::Stroke::new(1.0, theme::OUTLINE))
            .shadow(egui::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(120) })
            .show(ui, content);
    });
}

/// Runs something slow elsewhere and hands the answer back to a page.
pub struct Background<T> {
    sender: mpsc::Sender<T>,
    receiver: mpsc::Receiver<T>,
    context: Context,
}

impl<T: Send + 'static> Background<T> {
    pub fn new(context: &Context) -> Self {
        let (sender, receiver) = mpsc::channel();
        Self { sender, receiver, context: context.clone() }
    }

    pub fn run(&self, work: impl FnOnce() -> T + Send + 'static) {
        let (sender, context) = (self.sender.clone(), self.context.clone());
        thread::spawn(move || {
            let _ = sender.send(work());
            context.request_repaint();
        });
    }

    pub fn finished(&self) -> Vec<T> {
        self.receiver.try_iter().collect()
    }
}
