use crate::{Rect, ScreenGeometry, ScreenInfo};
use objc2_app_kit::NSScreen;
use objc2_foundation::{MainThreadMarker, NSRect};

fn rect(rect: NSRect) -> Rect {
    Rect::new(rect.origin.x, rect.origin.y, rect.size.width, rect.size.height)
}

impl From<&NSScreen> for ScreenInfo {
    fn from(screen: &NSScreen) -> Self {
        Self { frame: rect(screen.frame()), visible_frame: rect(screen.visibleFrame()) }
    }
}

impl ScreenGeometry {
    /// The displays connected right now.
    pub fn current(mtm: MainThreadMarker) -> Self {
        Self::new(NSScreen::screens(mtm).iter().map(|screen| ScreenInfo::from(&*screen)))
    }
}
