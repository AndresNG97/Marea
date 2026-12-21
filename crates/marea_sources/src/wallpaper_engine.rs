//! Wallpaper Engine: finds what the user already has and records its live scenes.

use std::{
    fs,
    process::Child,
    os::windows::process::CommandExt,
    path::{Path, PathBuf},
    thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, bail};
use marea_core::ports::{Progress, RecordingRequest, SceneRecorder};
use marea_windows::{
    desktop,
    process::{self, ProcessGroup},
    recorder::{LoopSettings, record_loop},
};
use serde_json::Value;

pub const APP_ID: &str = "431960";
const STAGE_CLASS: &str = "WPEOverlappedWallpaper";
const STAGE_TITLE: &str = "marea-stage";
const OPEN_LIMIT: Duration = Duration::from_secs(30);
/// Scenes fade in and their particles need a moment to fill the screen.
const WARM_UP: Duration = Duration::from_secs(8);
const MAX_FPS: u64 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectKind {
    Video,
    Scene,
    Web,
}

#[derive(Clone, Debug)]
pub struct Project {
    pub id: String,
    pub title: String,
    pub kind: ProjectKind,
    /// `project.json`, which is what Wallpaper Engine opens.
    pub manifest: PathBuf,
    /// The video, scene or page itself.
    pub content: PathBuf,
    pub preview: Option<PathBuf>,
    /// It draws the time, which would stay frozen in a recording.
    pub has_clock: bool,
    /// Currently on the desktop, according to Wallpaper Engine.
    pub in_use: bool,
}

#[derive(Clone, Debug)]
pub struct WallpaperEngine {
    folder: PathBuf,
    project_roots: Vec<PathBuf>,
}

impl WallpaperEngine {
    pub fn find(steam: &Path) -> Option<Self> {
        let libraries = steam_libraries(steam);
        let folder = libraries
            .iter()
            .map(|l| l.join("steamapps/common/wallpaper_engine"))
            .find(|f| f.join("wallpaper64.exe").is_file())?;
        let mut project_roots: Vec<PathBuf> =
            libraries.iter().map(|l| l.join("steamapps/workshop/content").join(APP_ID)).collect();
        project_roots.push(folder.join("projects/myprojects"));
        project_roots.retain(|r| r.is_dir());
        Some(Self { folder, project_roots })
    }

    pub fn projects(&self) -> Vec<Project> {
        let in_use = self.selected_files();
        let mut projects: Vec<Project> = self
            .project_roots
            .iter()
            .filter_map(|root| fs::read_dir(root).ok())
            .flatten()
            .flatten()
            .filter_map(|entry| read_project(&entry.path(), &in_use))
            .collect();
        projects.sort_by(|a, b| b.in_use.cmp(&a.in_use).then_with(|| a.title.cmp(&b.title)));
        projects
    }

    fn executable(&self) -> PathBuf {
        self.folder.join("wallpaper64.exe")
    }

    fn config(&self) -> Value {
        read_json(&self.folder.join("config.json")).unwrap_or(Value::Null)
    }

    fn selected_files(&self) -> Vec<String> {
        user_sections(&self.config())
            .filter_map(|user| user.pointer("/general/wallpaperconfig/selectedwallpapers")?.as_object())
            .flat_map(|monitors| monitors.values())
            .filter_map(|monitor| Some(normalized(monitor.get("file")?.as_str()?)))
            .collect()
    }

    /// What the user changed in this wallpaper (hidden clock, colours...), as Wallpaper Engine expects it back.
    fn customizations(&self, project_folder: &Path) -> Option<Value> {
        let folder = normalized(&project_folder.to_string_lossy());
        let config = self.config();
        let monitors = user_sections(&config)
            .filter_map(|user| user.get("wproperties")?.as_object())
            .flatten()
            .find(|(file, _)| normalized(file).starts_with(&format!("{folder}/")))
            .map(|(_, monitors)| monitors.clone())?;
        let mut values = monitors.as_object()?.values().next()?.as_object()?.clone();
        // Internal switches of its editor, not properties of the wallpaper.
        values.retain(|key, _| !key.starts_with("wec_"));
        (!values.is_empty()).then_some(Value::Object(values))
    }

    fn fps(&self) -> u32 {
        user_sections(&self.config())
            .find_map(|user| user.pointer("/general/user/fps")?.as_u64())
            .unwrap_or(30)
            .clamp(15, MAX_FPS) as u32
    }

    /// `arguments` go exactly as written: Wallpaper Engine reads JSON unescaped, between its own marks.
    fn control(&self, arguments: &str) -> Result<Child> {
        process::quiet_command(self.executable())
            .raw_arg(format!("-control {arguments}"))
            .spawn()
            .context("No se pudo abrir Wallpaper Engine")
    }
}

impl SceneRecorder for WallpaperEngine {
    fn record(&self, request: &RecordingRequest, progress: Progress) -> Result<()> {
        let stage = Stage::open(self, request)?;
        let window = stage.window(request, progress)?;
        let settings = LoopSettings {
            width: request.width,
            height: request.height,
            fps: self.fps(),
            seconds: request.seconds,
            quality: request.quality,
        };
        record_loop(window, &request.output, &settings, progress)
    }
}

/// The scene playing in a window of its own. Everything is left as it was on drop.
struct Stage<'a> {
    engine: &'a WallpaperEngine,
    /// Present when Wallpaper Engine was closed and is open only for this.
    opened: Option<ProcessGroup>,
}

impl<'a> Stage<'a> {
    fn open(engine: &'a WallpaperEngine, request: &RecordingRequest) -> Result<Self> {
        let was_running = !process::running(&engine.executable()).is_empty();
        let child = engine.control(&format!(
            "openWallpaper -file \"{}\" -playInWindow \"{STAGE_TITLE}\" -width {} -height {} -borderless",
            request.project.to_string_lossy().replace('/', "\\"),
            request.width,
            request.height,
        ))?;
        let opened = if was_running { None } else { Some(ProcessGroup::new()?) };
        if let Some(group) = &opened {
            group.adopt(&child)?;
        }
        Ok(Self { engine, opened })
    }

    fn window(&self, request: &RecordingRequest, progress: Progress) -> Result<windows::Win32::Foundation::HWND> {
        let start = Instant::now();
        let window = loop {
            if let Some(window) = desktop::find_window(STAGE_CLASS, STAGE_TITLE) {
                break window;
            }
            if start.elapsed() > OPEN_LIMIT {
                bail!("Wallpaper Engine no llegó a abrir la escena");
            }
            wait(progress)?;
        };
        desktop::send_backstage(window, request.width, request.height);
        let _ = self.engine.control("mute");

        let opened = Instant::now();
        let folder = request.project.parent().unwrap_or(&request.project);
        if let Some(values) = self.engine.customizations(folder) {
            thread::sleep(Duration::from_millis(1500));
            self.engine.control(&format!("applyProperties -properties RAW~({values})~END -location \"{STAGE_TITLE}\""))?;
        }
        while opened.elapsed() < WARM_UP {
            wait(progress)?;
        }
        // It resizes its own window while loading.
        desktop::send_backstage(window, request.width, request.height);
        thread::sleep(Duration::from_millis(500));
        Ok(window)
    }
}

impl Drop for Stage<'_> {
    fn drop(&mut self) {
        if self.opened.is_none() {
            let _ = self.engine.control(&format!("closeWallpaper -location \"{STAGE_TITLE}\""));
            let _ = self.engine.control("unmute");
        }
    }
}

fn wait(progress: &mut dyn FnMut(f32) -> bool) -> Result<()> {
    thread::sleep(Duration::from_millis(100));
    if progress(0.0) { Ok(()) } else { bail!("Grabación cancelada") }
}

fn steam_libraries(steam: &Path) -> Vec<PathBuf> {
    let mut libraries = vec![steam.to_path_buf()];
    if let Ok(text) = fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
        for path in library_paths(&text) {
            if !libraries.iter().any(|l| normalized(&l.to_string_lossy()) == normalized(&path)) {
                libraries.push(path.into());
            }
        }
    }
    libraries
}

fn library_paths(vdf: &str) -> Vec<String> {
    vdf.lines()
        .filter_map(|line| line.trim().strip_prefix("\"path\"")?.trim().strip_prefix('"')?.strip_suffix('"'))
        .map(|path| path.replace("\\\\", "\\"))
        .collect()
}

fn read_project(folder: &Path, in_use: &[String]) -> Option<Project> {
    let manifest = folder.join("project.json");
    let json = read_json(&manifest)?;
    let text = |key: &str| json.get(key).and_then(Value::as_str);
    let kind = match text("type")?.to_lowercase().as_str() {
        "video" => ProjectKind::Video,
        "scene" => ProjectKind::Scene,
        "web" => ProjectKind::Web,
        _ => return None,
    };
    let prefix = format!("{}/", normalized(&folder.to_string_lossy()));
    Some(Project {
        id: folder.file_name()?.to_string_lossy().into_owned(),
        title: text("title").unwrap_or("Sin título").trim().to_owned(),
        kind,
        has_clock: kind == ProjectKind::Scene && tells_time(&folder.join("scene.pkg")),
        content: folder.join(text("file")?),
        preview: text("preview").map(|p| folder.join(p)).filter(|p| p.is_file()),
        in_use: in_use.iter().any(|f| f.starts_with(&prefix)),
        manifest,
    })
}

/// Scene scripts are stored as plain text inside the package.
fn tells_time(package: &Path) -> bool {
    const MARK: &[u8] = b"new Date(";
    fs::read(package).is_ok_and(|bytes| bytes.windows(MARK.len()).any(|w| w == MARK))
}

fn read_json(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// The configuration keeps one section per Windows user.
fn user_sections(config: &Value) -> impl Iterator<Item = &Value> {
    config.as_object().into_iter().flat_map(|c| c.values()).filter(|v| v.get("general").is_some())
}

fn normalized(path: &str) -> String {
    path.replace('\\', "/").to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn library_folders_are_read_from_steam() {
        let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t\t\"label\"\t\t\"\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"E:\\\\SteamLibrary\"\n\t}\n}";
        assert_eq!(library_paths(vdf), ["C:\\Program Files (x86)\\Steam", "E:\\SteamLibrary"]);
    }
}
