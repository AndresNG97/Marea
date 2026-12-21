use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

use anyhow::{Result, ensure};
use marea_core::{pace::FrameLimiter, settings::Fit};
use marea_windows::{
    decoder::{Frame, VideoDecoder},
    gpu::Gpu,
    renderer::{FrameRenderer, Surface},
};

/// Frames decoded ahead: enough to hide the jump back to the start of the loop.
const LOOKAHEAD: usize = 3;
/// Beyond this delay (sleep, breakpoint, busy machine) time is realigned instead of chased.
const TOO_LATE: f64 = 0.25;
/// How long a hidden wallpaper keeps its memory, in case the user is only switching windows.
const KEEP_WARM: Duration = Duration::from_secs(10);

/// One video, decoded once however many monitors show it.
pub struct Playback {
    pub wallpaper: String,
    path: PathBuf,
    source: Option<Source>,
    /// Where to continue after the decoder was released.
    position: f64,
    hidden_since: Option<Instant>,
    /// The file cannot be played; trying again every half second would only waste power.
    pub broken: bool,
}

struct Source {
    decoder: VideoDecoder,
    queue: VecDeque<Frame>,
    limiter: FrameLimiter,
    /// Added to the times of the current lap, so they never go back.
    lap_start: f64,
    lap_end: f64,
    /// Instant at which time zero would have been shown. `None` while stopped.
    epoch: Option<Instant>,
}

impl Playback {
    pub fn new(wallpaper: String, path: PathBuf) -> Self {
        Self { wallpaper, path, source: None, position: 0.0, hidden_since: None, broken: false }
    }

    /// Shows whatever is due and returns when to come back.
    pub fn play(
        &mut self,
        gpu: &Gpu,
        renderer: &mut FrameRenderer,
        surfaces: &[&Surface],
        fit: Fit,
        max_fps: Option<u32>,
    ) -> Result<Instant> {
        self.hidden_since = None;
        if self.source.is_none() {
            self.source = Some(Source::open(gpu, &self.path, self.position, max_fps)?);
        }
        let source = self.source.as_mut().unwrap();
        source.limiter.set_limit(max_fps);
        let first = source.queue.front().map_or(0.0, |f| f.time);
        let now = Instant::now();
        let elapsed = |epoch: Instant| now.saturating_duration_since(epoch).as_secs_f64();
        let epoch = match source.epoch {
            Some(epoch) if elapsed(epoch) - first < TOO_LATE => epoch,
            _ => now.checked_sub(Duration::from_secs_f64(first)).unwrap_or(now),
        };
        source.epoch = Some(epoch);

        let mut due = None;
        while source.queue.front().is_some_and(|f| f.time <= elapsed(epoch)) {
            due = source.queue.pop_front();
        }
        if let Some(frame) = due {
            let picture = (source.decoder.info.width, source.decoder.info.height);
            for surface in surfaces {
                renderer.draw(surface, &frame, picture, source.decoder.color, fit)?;
                surface.show();
            }
            self.position = (frame.time - source.lap_start).max(0.0);
        }
        source.fill()?;
        let next = source.queue.front().map_or(0.0, |f| f.time);
        Ok(epoch + Duration::from_secs_f64(next))
    }

    /// Nobody is looking. Returns true when memory was released.
    pub fn rest(&mut self) -> bool {
        if let Some(source) = &mut self.source {
            source.epoch = None;
            if self.hidden_since.get_or_insert_with(Instant::now).elapsed() > KEEP_WARM {
                self.source = None;
                return true;
            }
        }
        false
    }

    pub fn is_warm(&self) -> bool {
        self.source.is_some()
    }
}

impl Source {
    fn open(gpu: &Gpu, path: &std::path::Path, position: f64, max_fps: Option<u32>) -> Result<Self> {
        let mut decoder = VideoDecoder::open(gpu, path)?;
        if position > 0.0 {
            decoder.seek(position)?;
        }
        let mut limiter = FrameLimiter::new(decoder.info.fps);
        limiter.set_limit(max_fps);
        let queue = VecDeque::with_capacity(LOOKAHEAD);
        let mut source = Self { decoder, queue, limiter, lap_start: 0.0, lap_end: 0.0, epoch: None };
        source.fill()?;
        Ok(source)
    }

    fn fill(&mut self) -> Result<()> {
        let mut rewound = false;
        while self.queue.len() < LOOKAHEAD {
            match self.decoder.next_frame()? {
                Some(mut frame) => {
                    rewound = false;
                    frame.time += self.lap_start;
                    self.lap_end = frame.time + frame.duration;
                    // Frames over the limit are never drawn, nor is the engine woken up for them.
                    if self.limiter.shows(frame.time) {
                        self.queue.push_back(frame);
                    }
                }
                None => {
                    ensure!(!rewound, "El vídeo no tiene fotogramas");
                    rewound = true;
                    self.decoder.seek(0.0)?;
                    self.lap_start = self.lap_end;
                }
            }
        }
        Ok(())
    }
}
