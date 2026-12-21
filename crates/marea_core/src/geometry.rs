use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub const fn new(left: i32, top: i32, right: i32, bottom: i32) -> Self {
        Self { left, top, right, bottom }
    }
    pub fn width(&self) -> i32 {
        (self.right - self.left).max(0)
    }
    pub fn height(&self) -> i32 {
        (self.bottom - self.top).max(0)
    }
    pub fn area(&self) -> i64 {
        self.width() as i64 * self.height() as i64
    }
    pub fn intersection(&self, other: &Rect) -> Rect {
        Rect::new(
            self.left.max(other.left),
            self.top.max(other.top),
            self.right.min(other.right),
            self.bottom.min(other.bottom),
        )
    }
    pub fn contains(&self, other: &Rect) -> bool {
        self.left <= other.left && self.top <= other.top && self.right >= other.right && self.bottom >= other.bottom
    }
}

/// Fraction of `area` (0..=1) that is left uncovered by `covers`.
pub fn visible_fraction(area: &Rect, covers: &[Rect]) -> f32 {
    if area.area() == 0 {
        return 0.0;
    }
    let clipped: Vec<Rect> = covers.iter().map(|c| c.intersection(area)).filter(|c| c.area() > 0).collect();
    let mut xs: Vec<i32> = clipped.iter().flat_map(|c| [c.left, c.right]).chain([area.left, area.right]).collect();
    let mut ys: Vec<i32> = clipped.iter().flat_map(|c| [c.top, c.bottom]).chain([area.top, area.bottom]).collect();
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    let mut visible = 0i64;
    for x in xs.windows(2) {
        for y in ys.windows(2) {
            let cell = Rect::new(x[0], y[0], x[1], y[1]);
            if !clipped.iter().any(|c| c.contains(&cell)) {
                visible += cell.area();
            }
        }
    }
    visible as f32 / area.area() as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Rect = Rect::new(0, 0, 1000, 500);

    #[test]
    fn nothing_on_top_leaves_everything_visible() {
        assert_eq!(visible_fraction(&SCREEN, &[]), 1.0);
    }

    #[test]
    fn two_snapped_halves_cover_the_screen() {
        let halves = [Rect::new(-8, -8, 500, 508), Rect::new(500, 0, 1000, 500)];
        assert_eq!(visible_fraction(&SCREEN, &halves), 0.0);
    }

    #[test]
    fn overlapping_windows_are_not_counted_twice() {
        let covers = [Rect::new(0, 0, 500, 500), Rect::new(0, 0, 500, 500)];
        assert_eq!(visible_fraction(&SCREEN, &covers), 0.5);
    }

    #[test]
    fn windows_on_another_monitor_do_not_count() {
        assert_eq!(visible_fraction(&SCREEN, &[Rect::new(1000, 0, 2000, 500)]), 1.0);
    }
}
