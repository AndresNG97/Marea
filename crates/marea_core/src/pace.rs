//! Shows fewer frames than a video has, spread as evenly as possible.

pub struct FrameLimiter {
    /// Seconds between two frames of the video.
    video_interval: f64,
    /// Seconds between two shown frames; `None` shows them all.
    interval: Option<f64>,
    next: f64,
}

impl FrameLimiter {
    pub fn new(video_fps: f32) -> Self {
        Self { video_interval: 1.0 / video_fps.max(1.0) as f64, interval: None, next: 0.0 }
    }

    pub fn set_limit(&mut self, max_fps: Option<u32>) {
        // A limit the video does not reach must never cost a frame (29.97 against 30).
        self.interval = max_fps.map(|fps| 1.0 / fps.max(1) as f64).filter(|i| *i > self.video_interval * 1.02);
    }

    /// Asked once per frame, in order. `time` never goes back.
    pub fn shows(&mut self, time: f64) -> bool {
        let Some(interval) = self.interval else { return true };
        // Half a frame of tolerance picks the nearest one and absorbs rounding.
        if time + self.video_interval / 2.0 < self.next {
            return false;
        }
        // After a gap or a change of limit the rhythm starts again from here.
        self.next = if (time - self.next).abs() > interval { time + interval } else { self.next + interval };
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames shown in ten seconds, and the longest wait between two of them, in video frames.
    fn play(video_fps: u32, limit: Option<u32>, start: f64) -> (usize, usize) {
        let mut limiter = FrameLimiter::new(video_fps as f32);
        limiter.set_limit(limit);
        // Media Foundation gives whole ticks of 100 ns.
        let time = |i: u32| start + (i as u64 * 10_000_000 / video_fps as u64) as f64 / 1e7;
        let shown: Vec<usize> = (0..video_fps * 10).filter(|i| limiter.shows(time(*i))).map(|i| i as usize).collect();
        (shown.len(), shown.windows(2).map(|w| w[1] - w[0]).max().unwrap())
    }

    #[test]
    fn limits_above_the_video_change_nothing() {
        assert_eq!(play(30, None, 0.0), (300, 1));
        assert_eq!(play(30, Some(30), 0.0), (300, 1));
        assert_eq!(play(30, Some(60), 12345.678), (300, 1));
    }

    #[test]
    fn exact_divisions_are_perfectly_regular() {
        assert_eq!(play(60, Some(30), 0.0), (300, 2));
        assert_eq!(play(30, Some(15), 7.123), (150, 2));
    }

    #[test]
    fn uneven_limits_keep_the_average() {
        for (video, limit) in [(30, 24), (60, 24), (144, 60)] {
            let (shown, gap) = play(video, Some(limit), 0.0);
            assert!(shown.abs_diff(limit as usize * 10) <= 1, "{video}->{limit}: {shown}");
            assert!(gap as u32 <= video.div_ceil(limit), "{video}->{limit}: {gap}");
        }
    }

    #[test]
    fn the_limit_can_change_while_playing() {
        let mut limiter = FrameLimiter::new(60.0);
        assert!((0..600).all(|i| limiter.shows(i as f64 / 60.0)));
        limiter.set_limit(Some(30));
        assert_eq!((600..660).filter(|i| limiter.shows(*i as f64 / 60.0)).count(), 30);
        limiter.set_limit(None);
        assert!(limiter.shows(11.0));
    }
}
