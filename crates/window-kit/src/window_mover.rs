//! Moves windows, making the best of apps that don't accept arbitrary sizes.

use geometry::Rect;

/// A window that can be moved and resized. Frames use Accessibility coordinates (top-left origin).
pub trait MovableWindow {
    /// The current frame, or `None` if the window can't be read.
    fn frame(&self) -> Option<Rect>;
    /// Asks the window to take a frame. Apps may round or limit the size they accept.
    fn request_frame(&self, frame: Rect);
}

/// How much smaller each retry is, in points.
const SHRINK_STEP: f64 = 2.0;
/// Retries stop below this fraction of the target size.
const MINIMUM_SCALE: f64 = 0.85;

/// Moves `window` to `target`, the wanted frame, and keeps it inside `bounds`.
/// Both are in Accessibility coordinates.
pub fn move_window(window: &impl MovableWindow, target: Rect, bounds: Rect) {
    if window.frame().is_none() {
        return;
    }
    window.request_frame(target);
    fit(window, target);
    keep(window, bounds);
}

/// Handles windows that resize in steps, such as terminals: shrinks the request until the
/// window fits in `target`, then centers it there.
fn fit(window: &impl MovableWindow, target: Rect) {
    let Some(mut actual) = window.frame() else { return };
    if actual == target {
        return;
    }
    let mut request = target;
    while actual.width() > target.width() || actual.height() > target.height() {
        if actual.width() > target.width() {
            request.size.width -= SHRINK_STEP;
        }
        if actual.height() > target.height() {
            request.size.height -= SHRINK_STEP;
        }
        if request.width() < target.width() * MINIMUM_SCALE || request.height() < target.height() * MINIMUM_SCALE {
            break;
        }
        window.request_frame(request);
        let Some(updated) = window.frame() else { return };
        actual = updated;
    }
    request.origin.x += ((target.width() - actual.width()) / 2.0).floor();
    request.origin.y += ((target.height() - actual.height()) / 2.0).floor();
    window.request_frame(request);
}

/// Pulls a window that ended up partly outside `bounds` back in.
fn keep(window: &impl MovableWindow, bounds: Rect) {
    let Some(actual) = window.frame() else { return };
    let mut request = actual;
    if actual.min_x() < bounds.min_x() {
        request.origin.x = bounds.min_x();
    } else if actual.max_x() > bounds.max_x() {
        request.origin.x = bounds.max_x() - actual.width();
    }
    // Checking the top edge last keeps the title bar reachable if the window is too tall.
    if actual.max_y() > bounds.max_y() {
        request.origin.y = bounds.max_y() - actual.height();
    }
    if request.min_y() < bounds.min_y() {
        request.origin.y = bounds.min_y();
    }
    if request != actual {
        window.request_frame(request);
    }
}
