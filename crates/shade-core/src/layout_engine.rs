//! Computes where a window should go. Pure geometry: no AppKit, no side effects.
//!
//! All rectangles use Cocoa's bottom-left origin, so a larger `y` is further up.

use crate::WindowAction;
use geometry::Rect;

/// How far each "Make Larger" / "Make Smaller" step changes a window's size.
const SIZE_STEP: f64 = 30.0;

/// The frame `action` gives a window, or `None` for actions that don't compute one.
///
/// `window` is the window's current frame, and `screen` the visible frame of the screen
/// the window should end up on.
pub fn frame(action: WindowAction, window: Rect, screen: Rect) -> Option<Rect> {
    use WindowAction::*;
    Some(match action {
        Center => centered(window, screen),
        Fullscreen => screen,
        LeftHalf => cycled_width(Side::Min, Rows::Full, window, screen),
        RightHalf => cycled_width(Side::Max, Rows::Full, window, screen),
        TopHalf => cycled_height(Side::Max, window, screen),
        BottomHalf => cycled_height(Side::Min, window, screen),
        UpperLeft => cycled_width(Side::Min, Rows::Top, window, screen),
        LowerLeft => cycled_width(Side::Min, Rows::Bottom, window, screen),
        UpperRight => cycled_width(Side::Max, Rows::Top, window, screen),
        LowerRight => cycled_width(Side::Max, Rows::Bottom, window, screen),
        NextDisplay | PreviousDisplay if fits(window, screen) => centered(window, screen),
        NextDisplay | PreviousDisplay => screen,
        NextThird => third(window, 1, screen),
        PreviousThird => third(window, -1, screen),
        Larger => resized(window, SIZE_STEP, screen),
        Smaller => resized(window, -SIZE_STEP, screen),
        Undo | Redo => return None,
    })
}

// Centering

fn fits(window: Rect, screen: Rect) -> bool {
    window.width() <= screen.width() && window.height() <= screen.height()
}

fn centered(window: Rect, screen: Rect) -> Rect {
    Rect::new(
        (screen.width() / 2.0).floor() - (window.width() / 2.0).floor() + screen.min_x(),
        (screen.height() / 2.0).floor() - (window.height() / 2.0).floor() + screen.min_y(),
        window.width(),
        window.height(),
    )
}

/// Whether `window` occupies `slot`: inside it and centered to within a point.
/// Windows that can't fill a slot exactly (terminals, for example) still count.
fn occupies(window: Rect, slot: Rect) -> bool {
    slot.contains(window)
        && (window.mid_x() - slot.mid_x()).abs() <= 1.0
        && (window.mid_y() - slot.mid_y()).abs() <= 1.0
}

// Halves and corners

/// The side of the screen a slot is against: left or bottom, or else right or top.
#[derive(Clone, Copy, PartialEq)]
enum Side {
    Min,
    Max,
}

#[derive(Clone, Copy, PartialEq)]
enum Rows {
    Full,
    Top,
    Bottom,
}

/// Half the screen's width against a side, cycling ½ → ⅔ → ⅓ on repeated use.
fn cycled_width(side: Side, rows: Rows, window: Rect, screen: Rect) -> Rect {
    let mut band = screen;
    if rows != Rows::Full {
        band.size.height = (screen.height() / 2.0).floor();
    }
    if rows == Rows::Top {
        band.origin.y = screen.max_y() - band.height();
    }
    // The right half starts where the left half ends; wider and narrower
    // slots are flush with the edge instead.
    let slot = |width: f64| Rect::new(band.min_x(), band.min_y(), width, band.height());
    let mut half = slot((screen.width() / 2.0).floor());
    let mut wide = slot((screen.width() * 2.0 / 3.0).floor());
    let mut narrow = slot((screen.width() / 3.0).floor());
    if side == Side::Max {
        half.origin.x += half.width();
        wide.origin.x = screen.max_x() - wide.width();
        narrow.origin.x = screen.max_x() - narrow.width();
    }
    next_in_cycle(half, wide, narrow, window)
}

/// Half the screen's height against the top or bottom, cycling ½ → ⅔ → ⅓.
fn cycled_height(side: Side, window: Rect, screen: Rect) -> Rect {
    let slot = |height: f64| {
        let y = if side == Side::Max { screen.max_y() - height } else { screen.min_y() };
        Rect::new(screen.min_x(), y, screen.width(), height)
    };
    next_in_cycle(
        slot((screen.height() / 2.0).floor()),
        slot((screen.height() * 2.0 / 3.0).floor()),
        slot((screen.height() / 3.0).floor()),
        window,
    )
}

fn next_in_cycle(half: Rect, wide: Rect, narrow: Rect, window: Rect) -> Rect {
    if occupies(window, half) {
        wide
    } else if occupies(window, wide) {
        narrow
    } else {
        half
    }
}

// Thirds

/// Steps through the three columns (left to right), then the three rows (top to bottom).
fn third(window: Rect, offset: isize, screen: Rect) -> Rect {
    let width = (screen.width() / 3.0).floor();
    let height = (screen.height() / 3.0).floor();
    let columns = (0..3)
        .map(|index| Rect::new(screen.min_x() + width * f64::from(index), screen.min_y(), width, screen.height()));
    let rows = (1..=3)
        .map(|index| Rect::new(screen.min_x(), screen.max_y() - height * f64::from(index), screen.width(), height));
    let slots: Vec<Rect> = columns.chain(rows).collect();
    let Some(current) = slots.iter().position(|slot| occupies(window, *slot)) else { return slots[0] };
    slots[(current as isize + offset).rem_euclid(slots.len() as isize) as usize]
}

// Larger and smaller

/// Grows or shrinks a window around its center. Edges touching the screen stay put.
fn resized(window: Rect, delta: f64, screen: Rect) -> Rect {
    let old_x = Span { origin: window.min_x(), length: window.width() };
    let old_y = Span { origin: window.min_y(), length: window.height() };
    let screen_x = Span { origin: screen.min_x(), length: screen.width() };
    let screen_y = Span { origin: screen.min_y(), length: screen.height() };

    let (x, y) = if delta < 0.0 && old_x.fills(screen_x) && old_y.fills(screen_y) {
        // A window filling the screen would otherwise be pinned on all sides.
        (old_x.grown(delta), old_y.grown(delta))
    } else {
        let mut x = old_x.grown_within(delta, screen_x);
        let mut y = old_y.grown_within(delta, screen_y);
        x.length = x.length.min(screen_x.length);
        if y.length >= screen_y.length {
            y = Span { origin: old_y.origin, length: screen_y.length };
        }
        (x, y)
    };

    let is_too_small = x.length <= (screen.width() / 4.0).floor() || y.length <= (screen.height() / 4.0).floor();
    if is_too_small { window } else { Rect::new(x.origin, y.origin, x.length, y.length) }
}

/// One axis of a rectangle.
#[derive(Clone, Copy)]
struct Span {
    origin: f64,
    length: f64,
}

impl Span {
    /// How close an edge must be to the screen's edge to count as touching it.
    const EDGE_TOLERANCE: f64 = 5.0;

    fn end(self) -> f64 {
        self.origin + self.length
    }

    fn touches_start(self, other: Span) -> bool {
        (self.origin - other.origin).abs() <= Self::EDGE_TOLERANCE
    }

    fn touches_end(self, other: Span) -> bool {
        (self.end() - other.end()).abs() <= Self::EDGE_TOLERANCE
    }

    fn fills(self, other: Span) -> bool {
        self.touches_start(other) && self.touches_end(other)
    }

    fn grown(self, delta: f64) -> Span {
        Span { origin: self.origin - (delta / 2.0).floor(), length: self.length + delta }
    }

    /// Grows, but keeps the ends that touch `bounds` where they are.
    fn grown_within(self, delta: f64, bounds: Span) -> Span {
        if self.fills(bounds) {
            return bounds;
        }
        let mut result = self.grown(delta);
        if self.touches_end(bounds) {
            result.origin = bounds.end() - result.length;
        }
        if self.touches_start(bounds) {
            result.origin = bounds.origin;
        }
        result
    }
}
