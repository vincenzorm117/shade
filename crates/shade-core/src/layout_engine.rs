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
        LeftHalf => unimplemented!("ported in a later commit"),
        RightHalf => unimplemented!("ported in a later commit"),
        TopHalf => unimplemented!("ported in a later commit"),
        BottomHalf => unimplemented!("ported in a later commit"),
        UpperLeft => unimplemented!("ported in a later commit"),
        LowerLeft => unimplemented!("ported in a later commit"),
        UpperRight => unimplemented!("ported in a later commit"),
        LowerRight => unimplemented!("ported in a later commit"),
        NextDisplay | PreviousDisplay if fits(window, screen) => centered(window, screen),
        NextDisplay | PreviousDisplay => screen,
        NextThird => unimplemented!("ported in a later commit"),
        PreviousThird => unimplemented!("ported in a later commit"),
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
