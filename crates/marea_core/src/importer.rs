//! The ways a wallpaper enters the library. All of them end the same: a video that is
//! known to play, its thumbnail and a manifest.

use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

use anyhow::{Context, Result};

use crate::{
    library::{Draft, Library},
    ports::{Catalog, DownloadOption, Progress, RecordingRequest, SceneRecorder, VideoConverter, VideoInspector},
    settings::RecordingPreferences,
    wallpaper::{Origin, Wallpaper},
};

const VIDEO: &str = "video.mp4";
const CONVERTED: &str = "converted.mp4";

#[derive(Clone)]
pub struct Importer {
    pub library: Library,
    pub inspector: Arc<dyn VideoInspector>,
    pub converter: Option<Arc<dyn VideoConverter>>,
}

/// Something alive that has to be recorded before it can enter the library.
#[derive(Clone, Debug)]
pub struct Scene {
    pub id: String,
    pub title: String,
    pub manifest: PathBuf,
}

impl Importer {
    /// Copies the file, so the wallpaper keeps working if the original goes away.
    pub fn import_file(&self, title: &str, video: &Path, origin: Origin) -> Result<Wallpaper> {
        let draft = self.library.draft(title)?;
        let name = format!("video.{}", video.extension().map_or("mp4".into(), |e| e.to_string_lossy().to_lowercase()));
        fs::copy(video, draft.path(&name)).with_context(|| format!("No se pudo copiar {}", video.display()))?;
        self.finish(draft, title, origin, &name)
    }

    pub fn record_scene(
        &self,
        recorder: &dyn SceneRecorder,
        scene: &Scene,
        size: (u32, u32),
        preferences: RecordingPreferences,
        progress: Progress,
    ) -> Result<Wallpaper> {
        let draft = self.library.draft(&scene.title)?;
        let request = RecordingRequest {
            project: scene.manifest.clone(),
            output: draft.path(VIDEO),
            width: size.0,
            height: size.1,
            seconds: preferences.seconds,
            quality: preferences.quality,
        };
        recorder.record(&request, progress)?;
        self.finish(draft, &scene.title, Origin::WallpaperEngine { project: scene.id.clone() }, VIDEO)
    }

    pub fn download(
        &self,
        catalog: &dyn Catalog,
        title: &str,
        page_url: &str,
        option: &DownloadOption,
        progress: Progress,
    ) -> Result<Wallpaper> {
        let draft = self.library.draft(title)?;
        catalog.download(option, &draft.path(VIDEO), progress)?;
        let origin = Origin::Online { provider: catalog.name().into(), page_url: page_url.into() };
        self.finish(draft, title, origin, VIDEO)
    }

    fn finish(&self, draft: Draft, title: &str, origin: Origin, name: &str) -> Result<Wallpaper> {
        let (info, name) = match (self.inspector.inspect(&draft.path(name)), &self.converter) {
            (Ok(info), _) => (info, name),
            (Err(_), Some(converter)) => {
                converter.convert(&draft.path(name), &draft.path(CONVERTED))?;
                fs::remove_file(draft.path(name))?;
                (self.inspector.inspect(&draft.path(CONVERTED))?, CONVERTED)
            }
            (Err(error), None) => return Err(error),
        };
        self.inspector.save_thumbnail(&draft.path(name), &draft.thumbnail_path())?;
        draft.commit(title, origin, info, name)
    }
}

#[cfg(test)]
mod tests {
    use anyhow::bail;

    use super::*;
    use crate::wallpaper::VideoInfo;

    /// Plays only what the converter wrote.
    struct Picky;
    impl VideoInspector for Picky {
        fn inspect(&self, video: &Path) -> Result<VideoInfo> {
            if fs::read(video)? != b"h264" {
                bail!("unknown codec");
            }
            Ok(VideoInfo { width: 1920, height: 1080, fps: 30.0, seconds: 1.0 })
        }
        fn save_thumbnail(&self, _: &Path, thumbnail: &Path) -> Result<()> {
            Ok(fs::write(thumbnail, b"jpg")?)
        }
    }
    struct ToH264;
    impl VideoConverter for ToH264 {
        fn convert(&self, _: &Path, output: &Path) -> Result<()> {
            Ok(fs::write(output, b"h264")?)
        }
    }

    #[test]
    fn unplayable_videos_are_converted_or_rejected_without_leftovers() {
        let root = std::env::temp_dir().join(format!("marea-test-import-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let source = root.join("Clip.WEBM");
        fs::write(&source, b"vp9").unwrap();
        let library = Library::new(root.join("library"));
        let mut importer = Importer { library: library.clone(), inspector: Arc::new(Picky), converter: None };

        assert!(importer.import_file("Clip", &source, Origin::LocalFile).is_err());
        assert_eq!(fs::read_dir(library.root()).unwrap().count(), 0);

        importer.converter = Some(Arc::new(ToH264));
        let saved = importer.import_file("Clip", &source, Origin::LocalFile).unwrap();
        assert_eq!(fs::read(library.video_path(&saved)).unwrap(), b"h264");
        assert_eq!(fs::read_dir(library.folder(&saved.id)).unwrap().count(), 3);
        fs::remove_dir_all(root).unwrap();
    }
}
