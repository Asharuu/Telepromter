use crate::config::ScrollDirection;

/// Pure 4-way scroll physics state, decoupled from egui for deterministic unit testing.
#[derive(Debug, Clone)]
pub struct ScrollState {
    /// Current leading coordinate (in logical pixels) of the text relative to the viewport origin
    /// along the active scroll axis (Y for vertical, X for horizontal).
    pub position: f32,
    pub is_playing: bool,
    needs_initial_reset: bool,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            position: 20.0,
            is_playing: false,
            needs_initial_reset: true,
        }
    }
}

impl ScrollState {
    /// Marks the scroller to snap to the natural starting position on the next layout pass.
    pub fn mark_reset(&mut self) {
        self.needs_initial_reset = true;
    }

    /// Immediately resets position for the given direction and viewport size.
    pub fn reset(&mut self, direction: ScrollDirection, viewport_extent: f32) {
        self.position = Self::initial_position(direction, viewport_extent);
        self.needs_initial_reset = false;
    }

    pub fn ensure_initialized(&mut self, direction: ScrollDirection, viewport_extent: f32) {
        if self.needs_initial_reset && viewport_extent > 1.0 {
            self.reset(direction, viewport_extent);
        }
    }

    /// Starting position where the beginning of the text is immediately readable.
    pub fn initial_position(direction: ScrollDirection, viewport_extent: f32) -> f32 {
        match direction {
            ScrollDirection::BottomToTop => (viewport_extent * 0.28).max(16.0),
            ScrollDirection::TopToBottom => 16.0,
            ScrollDirection::RightToLeft => 24.0,
            ScrollDirection::LeftToRight => 24.0,
        }
    }

    /// Advances the scroll position by `dt` seconds.
    /// Returns `true` if the position changed.
    pub fn step(
        &mut self,
        dt: f32,
        speed_px_per_sec: f32,
        direction: ScrollDirection,
        content_extent: f32,
        viewport_extent: f32,
        looping: bool,
    ) -> bool {
        if !self.is_playing || dt <= 0.0 || viewport_extent <= 0.0 {
            return false;
        }

        // Clamp dt to avoid huge jumps after OS sleep or window drag pauses.
        let safe_dt = dt.min(0.1);
        let delta = speed_px_per_sec.max(0.0) * safe_dt;

        match direction {
            ScrollDirection::BottomToTop | ScrollDirection::RightToLeft => {
                self.position -= delta;
                if self.position + content_extent < 0.0 {
                    if looping {
                        self.position = viewport_extent;
                    } else {
                        self.position = -content_extent;
                        self.is_playing = false;
                    }
                }
            }
            ScrollDirection::TopToBottom | ScrollDirection::LeftToRight => {
                self.position += delta;
                if self.position > viewport_extent {
                    if looping {
                        self.position = -content_extent;
                    } else {
                        self.position = viewport_extent;
                        self.is_playing = false;
                    }
                }
            }
        }

        true
    }

    /// Nudges scroll position manually (e.g., via mouse wheel).
    pub fn nudge(&mut self, delta: f32, content_extent: f32, viewport_extent: f32) {
        let min_pos = -content_extent;
        let max_pos = viewport_extent;
        self.position = (self.position + delta).clamp(min_pos, max_pos);
        self.needs_initial_reset = false;
    }
}

/// Converts multi-line script into a single-line ticker string for horizontal scrolling.
pub fn to_horizontal_text(script: &str) -> String {
    script
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("   •   ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bottom_to_top_scrolls_up_and_loops() {
        let mut s = ScrollState::default();
        s.reset(ScrollDirection::BottomToTop, 200.0);
        s.is_playing = true;
        let start = s.position;

        s.step(0.1, 100.0, ScrollDirection::BottomToTop, 300.0, 200.0, true);
        assert!(s.position < start);

        // Push past the end -> wraps to viewport_extent
        s.position = -299.0;
        s.step(0.1, 100.0, ScrollDirection::BottomToTop, 300.0, 200.0, true);
        assert_eq!(s.position, 200.0);
        assert!(s.is_playing);
    }

    #[test]
    fn top_to_bottom_stops_when_not_looping() {
        let mut s = ScrollState {
            position: 195.0,
            is_playing: true,
            ..Default::default()
        };

        s.step(0.1, 100.0, ScrollDirection::TopToBottom, 300.0, 200.0, false);
        assert_eq!(s.position, 200.0);
        assert!(!s.is_playing);
    }

    #[test]
    fn horizontal_directions_move_opposite() {
        let mut rtl = ScrollState {
            position: 100.0,
            is_playing: true,
            needs_initial_reset: false,
        };
        rtl.step(0.1, 50.0, ScrollDirection::RightToLeft, 400.0, 300.0, true);
        assert!((rtl.position - 95.0).abs() < 0.01);

        let mut ltr = ScrollState {
            position: 100.0,
            is_playing: true,
            needs_initial_reset: false,
        };
        ltr.step(0.1, 50.0, ScrollDirection::LeftToRight, 400.0, 300.0, true);
        assert!((ltr.position - 105.0).abs() < 0.01);
    }

    #[test]
    fn horizontal_text_flattens_lines_cleanly() {
        let input = "Line 1\n\n  Line 2  \nLine 3";
        assert_eq!(to_horizontal_text(input), "Line 1   •   Line 2   •   Line 3");
    }
}
