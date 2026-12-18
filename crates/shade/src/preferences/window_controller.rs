use super::PreferencesModel;
use super::view::preferences_view;
use crate::frosted_window::{frosted_window, present};
use crate::localization::short_version;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::NSWindow;
use std::cell::OnceCell;
use std::rc::Rc;

pub struct PreferencesWindowController {
    mtm: MainThreadMarker,
    model: Rc<PreferencesModel>,
    /// Made when first shown.
    window: OnceCell<Retained<NSWindow>>,
}

impl PreferencesWindowController {
    pub fn new(mtm: MainThreadMarker, model: Rc<PreferencesModel>) -> Self {
        Self { mtm, model, window: OnceCell::new() }
    }

    pub fn show(&self) {
        self.model.refresh();
        let window = self.window.get_or_init(|| {
            let title = format!("Shade {}", short_version());
            frosted_window(self.mtm, &title, &preferences_view(self.mtm, &self.model))
        });
        present(window);
    }
}
