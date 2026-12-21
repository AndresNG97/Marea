//! Long work (downloading, recording, copying), one thing at a time and away from the window.

use std::{
    collections::VecDeque,
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, Ordering::Relaxed},
        mpsc,
    },
    thread,
    time::Instant,
};

use anyhow::Result;
use egui::Context;
use marea_core::{
    importer::{Importer, Scene},
    ports::{Catalog, CatalogItem, DownloadOption},
    settings::RecordingPreferences,
    wallpaper::{Origin, Wallpaper},
};
use marea_sources::wallpaper_engine::{Project, ProjectKind, WallpaperEngine};

pub enum Work {
    Copy { path: PathBuf },
    Project { engine: WallpaperEngine, project: Project, size: (u32, u32), preferences: RecordingPreferences },
    Download { catalog: Arc<dyn Catalog>, item: CatalogItem, option: DownloadOption },
}

impl Work {
    pub fn title(&self) -> String {
        match self {
            Self::Copy { path } => path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
            Self::Project { project, .. } => project.title.clone(),
            Self::Download { item, .. } => item.title.clone(),
        }
    }

    fn verb(&self) -> &'static str {
        match self {
            Self::Copy { .. } => "Añadiendo",
            Self::Project { project, .. } if project.kind == ProjectKind::Video => "Añadiendo",
            Self::Project { .. } => "Convirtiendo",
            Self::Download { .. } => "Descargando",
        }
    }

    fn run(self, importer: &Importer, progress: &mut dyn FnMut(f32) -> bool) -> Result<Wallpaper> {
        let title = self.title();
        match self {
            Self::Copy { path } => importer.import_file(&title, &path, Origin::LocalFile),
            Self::Project { project, .. } if project.kind == ProjectKind::Video => {
                importer.import_file(&title, &project.content, Origin::WallpaperEngine { project: project.id })
            }
            Self::Project { engine, project, size, preferences } => {
                let scene = Scene { id: project.id, title, manifest: project.manifest };
                importer.record_scene(&engine, &scene, size, preferences, progress)
            }
            Self::Download { catalog, item, option } => {
                importer.download(catalog.as_ref(), &title, &item.page_url, &option, progress)
            }
        }
    }
}

pub struct Jobs {
    importer: Importer,
    context: Context,
    waiting: VecDeque<Work>,
    current: Option<Running>,
}

pub struct Running {
    pub title: String,
    pub verb: &'static str,
    pub started: Instant,
    progress: Arc<AtomicU32>,
    cancelled: Arc<AtomicBool>,
    result: mpsc::Receiver<Result<Wallpaper>>,
}

impl Running {
    /// 0..=1, or `None` while there is nothing to measure.
    pub fn progress(&self) -> Option<f32> {
        let value = f32::from_bits(self.progress.load(Relaxed));
        (value > 0.0).then_some(value)
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Relaxed)
    }

    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed);
    }
}

impl Jobs {
    pub fn new(importer: Importer, context: &Context) -> Self {
        Self { importer, context: context.clone(), waiting: VecDeque::new(), current: None }
    }

    pub fn add(&mut self, work: Work) {
        self.waiting.push_back(work);
    }

    pub fn current(&self) -> Option<&Running> {
        self.current.as_ref()
    }

    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }

    /// Starts the next job and returns the result of the one that has just finished, if any.
    /// Cancelled jobs end in silence.
    pub fn advance(&mut self) -> Option<Result<Wallpaper>> {
        let finished = self.current.as_ref().and_then(|running| match running.result.try_recv() {
            Ok(result) => Some(result),
            Err(mpsc::TryRecvError::Disconnected) => Some(Err(anyhow::anyhow!("El trabajo se interrumpió"))),
            Err(mpsc::TryRecvError::Empty) => None,
        });
        let mut outcome = None;
        if let Some(result) = finished
            && let Some(running) = self.current.take()
        {
            outcome = Some(result).filter(|r| r.is_ok() || !running.is_cancelled());
        }
        if self.current.is_none()
            && let Some(work) = self.waiting.pop_front()
        {
            self.current = Some(self.start(work));
        }
        outcome
    }

    fn start(&self, work: Work) -> Running {
        let (sender, result) = mpsc::channel();
        let (progress, cancelled) = (Arc::new(AtomicU32::new(0)), Arc::new(AtomicBool::new(false)));
        let running =
            Running { title: work.title(), verb: work.verb(), started: Instant::now(), progress: progress.clone(), cancelled: cancelled.clone(), result };
        let (importer, context) = (self.importer.clone(), self.context.clone());
        thread::spawn(move || {
            let mut report = |value: f32| {
                progress.store(value.to_bits(), Relaxed);
                !cancelled.load(Relaxed)
            };
            let _ = sender.send(work.run(&importer, &mut report));
            context.request_repaint();
        });
        running
    }
}
