use geometry::{Point, Rect};
use std::cmp::Ordering;

/// A display's frames in Cocoa coordinates (bottom-left origin).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenInfo {
    pub frame: Rect,
    /// The part of `frame` not covered by the menu bar and the Dock.
    pub visible_frame: Rect,
}

/// The arrangement of all connected displays.
///
/// Also converts between the two coordinate systems macOS uses: Cocoa puts the origin at
/// the bottom left of the primary display, Accessibility at its top left.
#[derive(Clone, Debug, PartialEq)]
pub struct ScreenGeometry {
    screens: Vec<ScreenInfo>,
}

impl ScreenGeometry {
    /// Takes the displays in any order. The primary one has its origin at zero.
    pub fn new(screens: impl IntoIterator<Item = ScreenInfo>) -> Self {
        fn rank(screen: &ScreenInfo) -> (u8, f64, f64) {
            (u8::from(screen.frame.origin != Point::ZERO), -screen.frame.min_x(), -screen.frame.min_y())
        }
        let mut screens: Vec<ScreenInfo> = screens.into_iter().collect();
        screens.sort_by(|a, b| rank(a).partial_cmp(&rank(b)).unwrap_or(Ordering::Equal));
        Self { screens }
    }

    /// Primary display first, then the rest from right to left, and top to bottom for
    /// displays that share a left edge.
    pub fn screens(&self) -> &[ScreenInfo] {
        &self.screens
    }

    /// Converts a rectangle between Cocoa and Accessibility coordinates, in either direction.
    pub fn flipped(&self, rect: Rect) -> Rect {
        let Some(primary) = self.screens.first() else { return rect };
        let mut result = rect;
        result.origin.y = primary.frame.height() - rect.max_y();
        result
    }

    /// The screen that contains `rect` (in Cocoa coordinates), or else the one showing most of it.
    pub fn screen_containing(&self, rect: Rect) -> Option<ScreenInfo> {
        if let Some(container) = self.screens.iter().find(|screen| screen.frame.contains(rect)) {
            return Some(*container);
        }
        let mut best: Option<(ScreenInfo, f64)> = None;
        for screen in &self.screens {
            let area = screen.frame.intersection(rect).map_or(0.0, |overlap| overlap.width() * overlap.height());
            if area > best.map_or(0.0, |(_, area)| area) {
                best = Some((*screen, area));
            }
        }
        best.map(|(screen, _)| screen)
    }

    /// The screen `offset` places after `screen`, wrapping around.
    /// Returns `None` if there is no other screen to go to.
    pub fn screen_after(&self, screen: ScreenInfo, offset: isize) -> Option<ScreenInfo> {
        if self.screens.len() <= 1 {
            return None;
        }
        let index = self.screens.iter().position(|candidate| *candidate == screen)?;
        let count = self.screens.len() as isize;
        Some(self.screens[(index as isize + offset).rem_euclid(count) as usize])
    }
}
