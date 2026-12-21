use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wallpaper {
    pub id: String,
    pub title: String,
    pub origin: Origin,
    pub video: VideoInfo,
    /// File name of the video inside the wallpaper folder.
    pub video_file: String,
    /// Seconds since the Unix epoch.
    pub added_at: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Origin {
    LocalFile,
    WallpaperEngine { project: String },
    Online { provider: String, page_url: String },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct VideoInfo {
    pub width: u32,
    pub height: u32,
    pub fps: f32,
    pub seconds: f32,
}

impl VideoInfo {
    pub fn fps_label(&self) -> String {
        format!("{:.0} FPS", self.fps)
    }

    pub fn resolution_label(&self) -> String {
        match self.width.max(self.height) {
            3800.. => "4K".into(),
            2500..3800 => "1440p".into(),
            1900..2500 => "1080p".into(),
            _ => format!("{}p", self.height),
        }
    }
}
