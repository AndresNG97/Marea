use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::Result;
use marea_core::{library::Library, settings::Settings};
use marea_windows::{
    desktop::{self, Monitor},
    engine_link::Status,
    gpu::Gpu,
    process,
    renderer::{FrameRenderer, Surface},
    system,
};

use crate::{host::Events, playback::Playback};

const CLEAN_AFTER: Duration = Duration::from_millis(900);
const CHECK_EVERY: Duration = Duration::from_millis(500);

/// Decides what each monitor shows and which of them are worth drawing right now.
pub struct Stage {
    home: PathBuf,
    library: Library,
    settings: Settings,
    gpu: Gpu,
    renderer: FrameRenderer,
    screens: Vec<Screen>,
    playbacks: Vec<Playback>,
    next_check: Instant,
    screen_off: bool,
    locked: bool,
    resting: bool,
    failed: bool,
    /// Some monitor could not get its window yet.
    incomplete: bool,
    /// Decoders close on their own threads: memory is given back when they are done.
    clean_at: Option<Instant>,
}

struct Screen {
    monitor: Monitor,
    wallpaper: String,
    surface: Surface,
    hidden: bool,
}

impl Stage {
    pub fn new(home: PathBuf) -> Result<Self> {
        let gpu = Gpu::new()?;
        let mut stage = Self {
            library: Library::new(home.join("library")),
            settings: Settings::load(&home),
            renderer: FrameRenderer::new(&gpu)?,
            gpu,
            home,
            screens: Vec::new(),
            playbacks: Vec::new(),
            next_check: Instant::now(),
            screen_off: false,
            locked: false,
            resting: false,
            failed: false,
            incomplete: false,
            clean_at: None,
        };
        stage.arrange()?;
        Ok(stage)
    }

    pub fn step(&mut self, events: &Events) -> Result<Option<Instant>> {
        self.screen_off = events.screen_off.unwrap_or(self.screen_off);
        self.locked = events.locked.unwrap_or(self.locked);
        if events.toggle_pause {
            self.settings = Settings::load(&self.home);
            self.settings.paused = !self.settings.paused;
            self.settings.save(&self.home)?;
        }
        if events.reload {
            self.settings = Settings::load(&self.home);
        }
        let now = Instant::now();
        let check = events.recheck || now >= self.next_check;
        let lost = check && (self.incomplete || self.screens.iter().any(|s| !s.surface.is_alive()));
        if events.reload || events.rebuild || lost {
            if events.rebuild || lost {
                self.screens.clear();
            }
            self.arrange()?;
        }
        if check || events.any() {
            self.look_around();
            self.next_check = now + CHECK_EVERY;
        }
        self.play()
    }

    pub fn status(&self) -> Status {
        match () {
            _ if self.failed || self.incomplete => Status::Failed,
            _ if self.screens.is_empty() => Status::Idle,
            _ if self.settings.paused => Status::PausedByUser,
            _ if self.resting => Status::Resting,
            _ => Status::Playing,
        }
    }

    pub fn is_paused(&self) -> bool {
        self.settings.paused
    }

    /// Matches windows and videos to the settings, keeping everything that did not change.
    fn arrange(&mut self) -> Result<()> {
        self.failed = false;
        self.incomplete = false;
        let had_screens = !self.screens.is_empty();
        let mut old = std::mem::take(&mut self.screens);
        for monitor in desktop::monitors() {
            let Some(wallpaper) = self.settings.wallpaper_for(&monitor.key).map(str::to_owned) else { continue };
            let known = old.iter().position(|s| s.monitor.key == monitor.key && s.monitor.area.full == monitor.area.full);
            let surface = match known {
                Some(index) => old.swap_remove(index).surface,
                None => match Surface::new(&self.gpu, &monitor.area.full) {
                    Ok(surface) => surface,
                    // The shell may still be starting: the next check tries again.
                    Err(_) if !self.gpu.is_lost() => {
                        self.incomplete = true;
                        continue;
                    }
                    Err(error) => return Err(error),
                },
            };
            self.screens.push(Screen { monitor, wallpaper, surface, hidden: false });
        }
        if had_screens && !old.is_empty() {
            drop(old);
            desktop::repaint_desktop();
        }

        let screens = &self.screens;
        self.playbacks.retain(|p| screens.iter().any(|s| s.wallpaper == p.wallpaper));
        self.renderer.forget_views();
        for screen in &self.screens {
            if self.playbacks.iter().any(|p| p.wallpaper == screen.wallpaper) {
                continue;
            }
            match self.library.get(&screen.wallpaper) {
                Ok(found) => self.playbacks.push(Playback::new(found.id.clone(), self.library.video_path(&found))),
                Err(_) => self.failed = true,
            }
        }
        Ok(())
    }

    fn look_around(&mut self) {
        let rules = self.settings.pause;
        let everything = self.settings.paused || self.screen_off || self.locked || (rules.on_battery && system::on_battery());
        let windows = if everything || self.screens.is_empty() { Vec::new() } else { desktop::covering_windows() };
        for screen in &mut self.screens {
            screen.hidden = everything || rules.hides(&screen.monitor.area, &windows);
        }
        self.resting = self.screens.iter().all(|s| s.hidden);
    }

    fn play(&mut self) -> Result<Option<Instant>> {
        let mut wake_at: Option<Instant> = None;
        let mut released = false;
        for playback in &mut self.playbacks {
            let visible: Vec<&Surface> = self
                .screens
                .iter()
                .filter(|s| !s.hidden && s.wallpaper == playback.wallpaper)
                .map(|s| &s.surface)
                .collect();
            if visible.is_empty() || playback.broken {
                released |= playback.rest();
                continue;
            }
            match playback.play(&self.gpu, &mut self.renderer, &visible, self.settings.fit, self.settings.max_fps) {
                Ok(next) => wake_at = Some(wake_at.map_or(next, |w| w.min(next))),
                Err(error) if self.gpu.is_lost() => return Err(error),
                Err(_) => {
                    playback.broken = true;
                    self.failed = true;
                }
            }
        }
        if released {
            self.renderer.forget_views();
            self.gpu.trim();
            self.clean_at = Some(Instant::now() + CLEAN_AFTER);
        }
        if self.clean_at.is_some_and(|at| Instant::now() >= at) {
            self.clean_at = None;
            self.gpu.trim();
            process::release_memory();
        }
        // Stopped by hand and already asleep: only a message can change anything.
        let nothing_to_watch = self.screens.is_empty() && !self.incomplete || self.settings.paused;
        if nothing_to_watch && self.clean_at.is_none() && !self.playbacks.iter().any(Playback::is_warm) {
            return Ok(None);
        }
        Ok(Some(wake_at.map_or(self.next_check, |w| w.min(self.next_check))))
    }
}
