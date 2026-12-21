use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use anyhow::{Context, Result, ensure};

use crate::{
    storage,
    wallpaper::{Origin, VideoInfo, Wallpaper},
};

const MANIFEST: &str = "wallpaper.json";
const THUMBNAIL: &str = "thumbnail.jpg";
const STAGING_PREFIX: &str = ".staging-";

/// One folder per wallpaper: manifest, video and thumbnail.
#[derive(Clone, Debug)]
pub struct Library {
    root: PathBuf,
}

/// A wallpaper that is still being downloaded or recorded. It joins the library
/// only when committed; dropping it leaves nothing behind.
pub struct Draft {
    library: Library,
    id: String,
    folder: PathBuf,
}

impl Library {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn list(&self) -> Vec<Wallpaper> {
        let Ok(entries) = fs::read_dir(&self.root) else { return Vec::new() };
        let mut wallpapers: Vec<Wallpaper> = entries
            .flatten()
            .filter(|e| !e.file_name().to_string_lossy().starts_with('.'))
            .filter_map(|e| storage::read_json(&e.path().join(MANIFEST)).ok())
            .collect();
        wallpapers.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| a.title.cmp(&b.title)));
        wallpapers
    }

    pub fn get(&self, id: &str) -> Result<Wallpaper> {
        storage::read_json(&self.folder(id).join(MANIFEST))
    }

    pub fn folder(&self, id: &str) -> PathBuf {
        self.root.join(id)
    }

    pub fn video_path(&self, wallpaper: &Wallpaper) -> PathBuf {
        self.folder(&wallpaper.id).join(&wallpaper.video_file)
    }

    pub fn thumbnail_path(&self, id: &str) -> PathBuf {
        self.folder(id).join(THUMBNAIL)
    }

    pub fn draft(&self, title: &str) -> Result<Draft> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis();
        let id = format!("{}-{now:x}", slug(title));
        let folder = self.root.join(format!("{STAGING_PREFIX}{id}"));
        fs::create_dir_all(&folder).with_context(|| format!("No se pudo crear {}", folder.display()))?;
        Ok(Draft { library: self.clone(), id, folder })
    }

    /// Clears what an interrupted download or recording left. Only safe when nothing is being added.
    pub fn discard_drafts(&self) {
        for entry in fs::read_dir(&self.root).into_iter().flatten().flatten() {
            if entry.file_name().to_string_lossy().starts_with(STAGING_PREFIX) {
                let _ = fs::remove_dir_all(entry.path());
            }
        }
    }

    pub fn remove(&self, id: &str) -> Result<()> {
        let folder = self.folder(id);
        ensure!(!id.is_empty() && folder.join(MANIFEST).is_file(), "Ese fondo no está en la biblioteca");
        fs::remove_dir_all(&folder).with_context(|| format!("No se pudo borrar {}", folder.display()))
    }
}

impl Draft {
    pub fn path(&self, file: &str) -> PathBuf {
        self.folder.join(file)
    }

    pub fn thumbnail_path(&self) -> PathBuf {
        self.folder.join(THUMBNAIL)
    }

    pub fn commit(self, title: &str, origin: Origin, video: VideoInfo, video_file: &str) -> Result<Wallpaper> {
        ensure!(self.path(video_file).is_file(), "Falta el vídeo del fondo");
        let wallpaper = Wallpaper {
            id: self.id.clone(),
            title: title.trim().to_owned(),
            origin,
            video,
            video_file: video_file.to_owned(),
            added_at: SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs(),
        };
        storage::write_json(&self.path(MANIFEST), &wallpaper)?;
        fs::rename(&self.folder, self.library.folder(&self.id))?;
        Ok(wallpaper)
    }
}

impl Drop for Draft {
    fn drop(&mut self) {
        // After a commit the staging folder no longer exists and this does nothing.
        let _ = fs::remove_dir_all(&self.folder);
    }
}

fn slug(title: &str) -> String {
    let mut slug = String::new();
    for c in title.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            slug.push(c);
        } else if !slug.is_empty() && !slug.ends_with('-') {
            slug.push('-');
        }
        if slug.len() >= 40 {
            break;
        }
    }
    let slug = slug.trim_end_matches('-');
    if slug.is_empty() { "wallpaper".into() } else { slug.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temporary(name: &str) -> Library {
        let root = std::env::temp_dir().join(format!("marea-test-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        Library::new(root)
    }

    #[test]
    fn a_draft_only_appears_once_committed() {
        let library = temporary("commit");
        let draft = library.draft("Rainy Street [4K]").unwrap();
        fs::write(draft.path("video.mp4"), b"x").unwrap();
        assert!(library.list().is_empty());
        let saved = draft.commit("Rainy Street", Origin::LocalFile, VideoInfo::default(), "video.mp4").unwrap();
        assert!(saved.id.starts_with("rainy-street-4k-"));
        assert_eq!(library.list(), vec![saved.clone()]);
        assert!(library.video_path(&saved).is_file());
        library.remove(&saved.id).unwrap();
        assert!(library.list().is_empty());
        fs::remove_dir_all(library.root()).unwrap();
    }

    #[test]
    fn an_abandoned_draft_leaves_nothing() {
        let library = temporary("abandon");
        drop(library.draft("日本").unwrap());
        assert_eq!(fs::read_dir(library.root()).unwrap().count(), 0);
        fs::remove_dir_all(library.root()).unwrap();
    }

    #[test]
    fn leftovers_of_a_crash_are_discarded() {
        let library = temporary("leftovers");
        std::mem::forget(library.draft("half").unwrap());
        library.discard_drafts();
        assert_eq!(fs::read_dir(library.root()).unwrap().count(), 0);
        fs::remove_dir_all(library.root()).unwrap();
    }

    #[test]
    fn remove_refuses_anything_that_is_not_a_wallpaper() {
        let library = temporary("remove");
        assert!(library.remove("").is_err());
        assert!(library.remove("..").is_err());
    }
}
