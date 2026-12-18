//! Computes where a window should go. Pure geometry: no AppKit, no side effects.
//!
//! All rectangles use Cocoa's bottom-left origin, so a larger `y` is further up.

use crate::WindowAction;
use geometry::Rect;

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
        Larger => unimplemented!("ported in a later commit"),
        Smaller => unimplemented!("ported in a later commit"),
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
