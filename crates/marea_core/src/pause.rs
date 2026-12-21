//! When the wallpaper may stop: nobody is looking at it, or the machine is busy elsewhere.

use serde::{Deserialize, Serialize};

use crate::geometry::{Rect, visible_fraction};

/// Below this visible share the wallpaper is considered hidden.
const HIDDEN_BELOW: f32 = 0.03;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PauseRules {
    pub when_covered: CoverRule,
    pub on_battery: bool,
}

impl Default for PauseRules {
    fn default() -> Self {
        Self { when_covered: CoverRule::Covered, on_battery: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CoverRule {
    Never,
    /// Only a window that fills the whole monitor, such as a game.
    Fullscreen,
    /// Any mix of windows that leaves (almost) nothing of the desktop in sight.
    Covered,
}

#[derive(Clone, Copy, Debug)]
pub struct MonitorArea {
    pub full: Rect,
    /// Without the taskbar.
    pub work: Rect,
}

impl PauseRules {
    pub fn hides(&self, monitor: &MonitorArea, windows: &[Rect]) -> bool {
        match self.when_covered {
            CoverRule::Never => false,
            CoverRule::Fullscreen => windows.iter().any(|w| w.contains(&monitor.full)),
            CoverRule::Covered => visible_fraction(&monitor.work, windows) < HIDDEN_BELOW,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: MonitorArea =
        MonitorArea { full: Rect::new(0, 0, 1920, 1080), work: Rect::new(0, 0, 1920, 1032) };
    const MAXIMIZED: Rect = Rect::new(0, 0, 1920, 1032);
    const GAME: Rect = Rect::new(0, 0, 1920, 1080);

    fn rules(when_covered: CoverRule) -> PauseRules {
        PauseRules { when_covered, on_battery: false }
    }

    #[test]
    fn maximized_window_hides_only_under_the_covered_rule() {
        assert!(rules(CoverRule::Covered).hides(&MONITOR, &[MAXIMIZED]));
        assert!(!rules(CoverRule::Fullscreen).hides(&MONITOR, &[MAXIMIZED]));
        assert!(!rules(CoverRule::Never).hides(&MONITOR, &[GAME]));
    }

    #[test]
    fn games_hide_under_both_rules() {
        assert!(rules(CoverRule::Covered).hides(&MONITOR, &[GAME]));
        assert!(rules(CoverRule::Fullscreen).hides(&MONITOR, &[GAME]));
    }

    #[test]
    fn a_normal_window_does_not_hide_it() {
        assert!(!rules(CoverRule::Covered).hides(&MONITOR, &[Rect::new(100, 100, 1400, 900)]));
    }
}
