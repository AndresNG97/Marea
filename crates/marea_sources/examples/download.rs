//! Downloads a page of the online catalogue into the library without opening the window:
//! `MAREA_HOME=<folder> cargo run --release -p marea_sources --example download -- <page url>`

use std::{sync::Arc, time::Instant};

use anyhow::{Context, Result};
use marea_core::{
    importer::Importer,
    library::Library,
    ports::{Catalog, CatalogItem},
};
use marea_sources::motion_backgrounds::MotionBackgrounds;
use marea_windows::{ffmpeg::Ffmpeg, inspector::MediaFoundationInspector, paths};

fn main() -> Result<()> {
    let page_url = std::env::args().nth(1).context("which page?")?;
    let title = page_url.rsplit('/').next().unwrap_or_default().to_owned();
    let item = CatalogItem { title: title.clone(), page_url, preview_url: String::new(), badge: None };
    let option = MotionBackgrounds.downloads(&item)?.remove(0);
    let importer = Importer {
        library: Library::new(paths::library()),
        inspector: Arc::new(MediaFoundationInspector),
        converter: Ffmpeg::find().map(|f| Arc::new(f) as _),
    };
    let start = Instant::now();
    let saved = importer.download(&MotionBackgrounds, &title, &item.page_url, &option, &mut |_| true)?;
    println!("{} ({}): {:?} {:?} in {:.0?}", saved.title, option.label, saved.video_file, saved.video, start.elapsed());
    Ok(())
}
