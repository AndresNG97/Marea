//! What the application needs from the outside world. Adapters live in other crates.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::wallpaper::VideoInfo;

/// Called with 0..=1; returning `false` cancels the work.
pub type Progress<'a> = &'a mut dyn FnMut(f32) -> bool;

/// Reads video files: used when a wallpaper enters the library.
pub trait VideoInspector: Send + Sync {
    /// Fails when the video cannot be played on this machine.
    fn inspect(&self, video: &Path) -> Result<VideoInfo>;
    fn save_thumbnail(&self, video: &Path, thumbnail: &Path) -> Result<()>;
}

/// Rewrites a video in a format that every machine decodes in hardware.
pub trait VideoConverter: Send + Sync {
    fn convert(&self, input: &Path, output: &Path) -> Result<()>;
}

/// Turns a live scene (anything that is not a video) into a seamless video loop.
pub trait SceneRecorder: Send + Sync {
    fn record(&self, request: &RecordingRequest, progress: Progress) -> Result<()>;
}

#[derive(Clone, Debug)]
pub struct RecordingRequest {
    pub project: PathBuf,
    pub output: PathBuf,
    pub width: u32,
    pub height: u32,
    pub seconds: u32,
    pub quality: u32,
}

/// An online catalogue of downloadable wallpapers.
pub trait Catalog: Send + Sync {
    fn name(&self) -> &'static str;
    fn topics(&self) -> &'static [(&'static str, &'static str)];
    /// `cursor` is the `next` of the previous page, or `None` for the first one.
    fn search(&self, filter: &CatalogFilter, cursor: Option<&str>) -> Result<CatalogPage>;
    fn downloads(&self, item: &CatalogItem) -> Result<Vec<DownloadOption>>;
    fn download(&self, option: &DownloadOption, output: &Path, progress: Progress) -> Result<()>;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum CatalogFilter {
    Latest,
    Topic(String),
    Text(String),
}

#[derive(Clone, Debug, Default)]
pub struct CatalogPage {
    pub items: Vec<CatalogItem>,
    pub next: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CatalogItem {
    pub title: String,
    pub page_url: String,
    pub preview_url: String,
    pub badge: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DownloadOption {
    pub label: String,
    pub url: String,
}
