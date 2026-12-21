//! Previews are read and decoded in the background; pages just ask for them every frame.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, mpsc},
    thread,
};

use anyhow::Result;
use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use marea_sources::remote_image;

const WORKERS: usize = 6;
const MAX_WIDTH: u32 = 640;
/// Beyond this many, pictures that have not been on screen lately are dropped.
const KEEP: usize = 240;

#[derive(Clone, PartialEq, Eq, Hash)]
pub enum ImageSource {
    File(PathBuf),
    Web(String),
}

enum Slot {
    Loading,
    Ready(TextureHandle, u64),
    Missing,
}

pub struct Images {
    slots: HashMap<ImageSource, Slot>,
    requests: mpsc::Sender<ImageSource>,
    results: mpsc::Receiver<(ImageSource, Option<ColorImage>)>,
    context: Context,
}

impl Images {
    pub fn new(context: &Context) -> Self {
        let (requests, pending) = mpsc::channel::<ImageSource>();
        let (finished, results) = mpsc::channel();
        let pending = Arc::new(Mutex::new(pending));
        for _ in 0..WORKERS {
            let (pending, finished, context) = (pending.clone(), finished.clone(), context.clone());
            thread::spawn(move || {
                loop {
                    let next = pending.lock().unwrap().recv();
                    let Ok(source) = next else { return };
                    let image = load(&source).ok();
                    if finished.send((source, image)).is_err() {
                        return;
                    }
                    context.request_repaint();
                }
            });
        }
        Self { slots: HashMap::new(), requests, results, context: context.clone() }
    }

    pub fn collect(&mut self) {
        let frame = self.context.cumulative_frame_nr();
        for (source, image) in self.results.try_iter() {
            let slot = match image {
                Some(image) => Slot::Ready(self.context.load_texture("preview", image, TextureOptions::LINEAR), frame),
                None => Slot::Missing,
            };
            self.slots.insert(source, slot);
        }
        if self.slots.len() > KEEP {
            self.slots.retain(|_, slot| !matches!(slot, Slot::Ready(_, seen) if frame - *seen > 600));
        }
    }

    pub fn get(&mut self, source: ImageSource) -> Option<TextureHandle> {
        match self.slots.get_mut(&source) {
            Some(Slot::Ready(texture, seen)) => {
                *seen = self.context.cumulative_frame_nr();
                Some(texture.clone())
            }
            Some(_) => None,
            None => {
                let _ = self.requests.send(source.clone());
                self.slots.insert(source, Slot::Loading);
                None
            }
        }
    }
}

fn load(source: &ImageSource) -> Result<ColorImage> {
    let bytes = match source {
        ImageSource::File(path) => std::fs::read(path)?,
        ImageSource::Web(url) => remote_image::fetch(url)?,
    };
    let mut image = image::load_from_memory(&bytes)?;
    if image.width() > MAX_WIDTH {
        image = image.thumbnail(MAX_WIDTH, u32::MAX);
    }
    let image = image.into_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied([image.width() as usize, image.height() as usize], &image))
}
