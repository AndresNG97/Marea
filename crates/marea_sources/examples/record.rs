//! Records a Wallpaper Engine project into the library without opening the window:
//! `cargo run --release -p marea_sources --example record -- <project id> [seconds] [quality]`

use std::{io::Write, sync::Arc};

use anyhow::{Context, Result};
use marea_core::{importer::{Importer, Scene}, library::Library, settings::Settings};
use marea_sources::wallpaper_engine::WallpaperEngine;
use marea_windows::{desktop, ffmpeg::Ffmpeg, inspector::MediaFoundationInspector, paths, system};

fn main() -> Result<()> {
    desktop::use_real_pixels();
    let mut arguments = std::env::args().skip(1);
    let wanted = arguments.next().context("which project?")?;
    let mut settings = Settings::load(&paths::home());
    if let Some(seconds) = arguments.next() {
        settings.recording.seconds = seconds.parse()?;
    }
    if let Some(quality) = arguments.next() {
        settings.recording.quality = quality.parse()?;
    }
    let engine = WallpaperEngine::find(&system::steam_folder().context("no Steam")?).context("no Wallpaper Engine")?;
    let project = engine.projects().into_iter().find(|p| p.id == wanted).context("no such project")?;
    let screen = desktop::monitors()[0].area.full;
    let importer = Importer {
        library: Library::new(paths::library()),
        inspector: Arc::new(MediaFoundationInspector),
        converter: Ffmpeg::find().map(|f| Arc::new(f) as _),
    };
    let saved = importer.record_scene(
        &engine,
        &Scene { id: project.id, title: project.title, manifest: project.manifest },
        (screen.width() as u32, screen.height() as u32),
        settings.recording,
        &mut |done| {
            print!("\r{:3.0} %", done * 100.0);
            let _ = std::io::stdout().flush();
            true
        },
    )?;
    println!("\r{} -> {:?}", saved.id, saved.video);
    settings.assign_everywhere(&saved.id);
    settings.save(&paths::home())
}
