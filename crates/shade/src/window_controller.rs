use objc2::MainThreadMarker;
use objc2_app_kit::{NSBeep, NSRunningApplication, NSScreen, NSWorkspace};
use shade_core::{UndoHistory, WindowAction, layout_engine};
use std::cell::RefCell;
use std::collections::HashMap;
use window_kit::{AXWindow, MovableWindow, Rect, ScreenGeometry, ScreenInfo, window_mover};

#[derive(Clone)]
struct Placement {
    window: AXWindow,
    /// In Accessibility coordinates.
    frame: Rect,
}

/// Performs window actions on the frontmost app's focused window.
pub struct WindowController {
    mtm: MainThreadMarker,
    /// One history per app, by bundle ID.
    histories: RefCell<HashMap<String, UndoHistory<Placement>>>,
}

impl WindowController {
    pub fn new(mtm: MainThreadMarker) -> Self {
        Self { mtm, histories: RefCell::default() }
    }

    /// Beeps if there is nothing to do or the window can't be moved.
    pub fn perform(&self, action: WindowAction) {
        let Some(app) = NSWorkspace::sharedWorkspace().frontmostApplication() else { return NSBeep() };
        let app_id = match app.bundleIdentifier() {
            Some(id) => id.to_string(),
            None => format!("pid {}", app.processIdentifier()),
        };
        let is_done = match action {
            WindowAction::Undo => {
                let placement =
                    self.histories.borrow_mut().get_mut(&app_id).and_then(|history| history.undo().cloned());
                self.restore(placement)
            }
            WindowAction::Redo => {
                let placement =
                    self.histories.borrow_mut().get_mut(&app_id).and_then(|history| history.redo().cloned());
                self.restore(placement)
            }
            _ => self.move_window(&app, app_id, action).is_some(),
        };
        if !is_done {
            NSBeep();
        }
    }

    /// Returns `None` if there was nothing to move, or nowhere to move it.
    fn move_window(&self, app: &NSRunningApplication, app_id: String, action: WindowAction) -> Option<()> {
        let window = AXWindow::focused_in(app).filter(|window| !window.is_sheet() && !window.is_system_dialog())?;
        let frame = window.frame()?;

        let geometry = ScreenGeometry::current(self.mtm);
        let current = geometry.flipped(frame);
        let source = geometry.screen_containing(current).or_else(|| self.main_screen())?;
        let destination = match action {
            WindowAction::NextDisplay => geometry.screen_after(source, 1),
            WindowAction::PreviousDisplay => geometry.screen_after(source, -1),
            _ => Some(source),
        }?;
        let target =
            layout_engine::frame(action, current, destination.visible_frame).filter(|target| *target != current)?;

        let placement = Placement { window: window.clone(), frame: geometry.flipped(target) };
        {
            let mut histories = self.histories.borrow_mut();
            let history = histories.entry(app_id).or_default();
            if history.is_empty() {
                history.record(Placement { window: window.clone(), frame });
            }
            history.record(placement.clone());
        }

        window_mover::move_window(&window, placement.frame, geometry.flipped(destination.visible_frame));
        Some(())
    }

    fn restore(&self, placement: Option<Placement>) -> bool {
        let Some(placement) = placement.filter(|placement| placement.window.frame().is_some()) else { return false };
        let geometry = ScreenGeometry::current(self.mtm);
        // The screen the window goes back to, which needn't be the one it is on now.
        let screen = geometry.screen_containing(geometry.flipped(placement.frame)).or_else(|| self.main_screen());
        let Some(screen) = screen else { return false };
        window_mover::move_window(&placement.window, placement.frame, geometry.flipped(screen.visible_frame));
        true
    }

    fn main_screen(&self) -> Option<ScreenInfo> {
        NSScreen::mainScreen(self.mtm).map(|screen| ScreenInfo::from(&*screen))
    }
}
