//! The alerts that the preferences window shows.

use crate::localization::{localized, localized_with};
use hotkey_kit::KeyCombo;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSAlert, NSAlertFirstButtonReturn, NSAlertStyle, NSControlStateValueOn};
use objc2_foundation::NSString;

pub fn shortcut_in_use(combo: KeyCombo, mtm: MainThreadMarker) {
    run(
        &localized_with("%@ is already in use", &combo.display_string(mtm)),
        &localized(
            "Another Shade action uses this shortcut. Choose a different one, or clear the other action's shortcut first.",
        ),
        mtm,
    );
}

pub fn shortcut_in_use_by_system(combo: KeyCombo, mtm: MainThreadMarker) {
    run(
        &localized_with("%@ is already in use", &combo.display_string(mtm)),
        &localized(
            "macOS uses this shortcut. To use it in Shade, first change it under Keyboard › Keyboard Shortcuts in System Settings.",
        ),
        mtm,
    );
}

pub fn confirm_restoring_defaults(mtm: MainThreadMarker) -> bool {
    let alert = confirmation(
        &localized("Restore the default shortcuts?"),
        &localized("This replaces all of your custom shortcuts."),
        &localized("Restore Defaults"),
        mtm,
    );
    alert.runModal() == NSAlertFirstButtonReturn
}

pub struct BackgroundAnswer {
    pub is_confirmed: bool,
    /// Whether the user doesn't want to be asked again.
    pub is_suppressed: bool,
}

pub fn confirm_running_in_background(mtm: MainThreadMarker) -> BackgroundAnswer {
    let alert = confirmation(
        &localized("Run Shade without a menu?"),
        &localized(
            "Shade will keep working in the background. To get back to this window, open Shade again from the Applications folder.",
        ),
        &localized("OK"),
        mtm,
    );
    alert.setShowsSuppressionButton(true);
    let is_confirmed = alert.runModal() == NSAlertFirstButtonReturn;
    let is_suppressed = alert.suppressionButton().is_some_and(|button| button.state() == NSControlStateValueOn);
    BackgroundAnswer { is_confirmed, is_suppressed }
}

fn confirmation(title: &str, message: &str, confirm: &str, mtm: MainThreadMarker) -> Retained<NSAlert> {
    let alert = NSAlert::new(mtm);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(message));
    alert.addButtonWithTitle(&NSString::from_str(confirm));
    alert.addButtonWithTitle(&NSString::from_str(&localized("Cancel")));
    alert
}

fn run(title: &str, message: &str, mtm: MainThreadMarker) {
    let alert = NSAlert::new(mtm);
    alert.setAlertStyle(NSAlertStyle::Warning);
    alert.setMessageText(&NSString::from_str(title));
    alert.setInformativeText(&NSString::from_str(message));
    alert.addButtonWithTitle(&NSString::from_str(&localized("OK")));
    alert.runModal();
}
