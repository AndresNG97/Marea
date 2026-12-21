use std::{collections::BTreeMap, path::Path};

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::{pause::PauseRules, storage};

pub const SETTINGS_FILE: &str = "settings.json";

/// What the window offers. `None` shows every frame the video has.
pub const FPS_LIMITS: [Option<u32>; 5] = [Some(15), Some(24), Some(30), Some(60), None];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Wallpaper shown on every monitor without its own assignment.
    pub default_wallpaper: Option<String>,
    /// Monitor key -> wallpaper id.
    pub monitors: BTreeMap<String, String>,
    pub fit: Fit,
    pub max_fps: Option<u32>,
    pub paused: bool,
    pub pause: PauseRules,
    pub recording: RecordingPreferences,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fit {
    #[default]
    Cover,
    Contain,
    Stretch,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordingPreferences {
    pub seconds: u32,
    /// 0..=100, constant through the whole loop.
    pub quality: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_wallpaper: None,
            monitors: BTreeMap::new(),
            fit: Fit::default(),
            max_fps: Some(60),
            paused: false,
            pause: PauseRules::default(),
            recording: RecordingPreferences::default(),
        }
    }
}

impl Default for RecordingPreferences {
    fn default() -> Self {
        Self { seconds: 60, quality: 88 }
    }
}

impl Settings {
    /// Missing or damaged settings fall back to the defaults: the wallpaper must never fail to start.
    pub fn load(root: &Path) -> Self {
        storage::read_json(&root.join(SETTINGS_FILE)).unwrap_or_default()
    }

    pub fn save(&self, root: &Path) -> Result<()> {
        storage::write_json(&root.join(SETTINGS_FILE), self)
    }

    pub fn wallpaper_for(&self, monitor: &str) -> Option<&str> {
        self.monitors.get(monitor).or(self.default_wallpaper.as_ref()).map(String::as_str)
    }

    pub fn assign_everywhere(&mut self, wallpaper: &str) {
        self.monitors.clear();
        self.default_wallpaper = Some(wallpaper.into());
        self.paused = false;
    }

    pub fn assign(&mut self, monitor: &str, wallpaper: &str) {
        self.monitors.insert(monitor.into(), wallpaper.into());
        self.paused = false;
    }

    pub fn forget(&mut self, wallpaper: &str) {
        self.monitors.retain(|_, id| id != wallpaper);
        if self.default_wallpaper.as_deref() == Some(wallpaper) {
            self.default_wallpaper = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_monitor_uses_its_own_wallpaper_before_the_default() {
        let mut settings = Settings::default();
        settings.assign_everywhere("sea");
        settings.assign("second", "cat");
        assert_eq!(settings.wallpaper_for("first"), Some("sea"));
        assert_eq!(settings.wallpaper_for("second"), Some("cat"));
        settings.forget("cat");
        assert_eq!(settings.wallpaper_for("second"), Some("sea"));
        settings.assign("second", "cat");
        settings.assign_everywhere("rain");
        assert_eq!(settings.wallpaper_for("second"), Some("rain"));
    }

    #[test]
    fn old_files_without_new_fields_still_load() {
        let settings: Settings = serde_json::from_str(r#"{"default_wallpaper":"sea"}"#).unwrap();
        assert_eq!(settings.recording, RecordingPreferences::default());
        assert_eq!(settings.max_fps, Some(60));
    }

    #[test]
    fn no_limit_survives_saving() {
        let settings = Settings { max_fps: None, ..Default::default() };
        let saved = serde_json::to_string(&settings).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&saved).unwrap(), settings);
    }
}
