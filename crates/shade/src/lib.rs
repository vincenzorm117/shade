//! Shade: move and resize windows with the keyboard.
//!
//! The app is a library with a small binary around it, so that its parts can be tested.

pub mod accessibility_prompt;
pub mod action_target;
pub mod alerts;
pub mod app_delegate;
pub mod frosted_window;
pub mod localization;
pub mod login_item;
pub mod preferences;
pub mod settings;
pub mod shortcut_controller;
pub mod status_icon;
pub mod status_menu_controller;
pub mod window_controller;

use app_delegate::AppDelegate;
use objc2::MainThreadMarker;
use objc2::runtime::ProtocolObject;
use objc2_app_kit::{NSApplication, NSApplicationActivationPolicy};

/// Runs the app. Doesn't return.
pub fn run() {
    let mtm = MainThreadMarker::new().expect("a program starts on the main thread");
    let app = NSApplication::sharedApplication(mtm);
    let delegate = AppDelegate::new(mtm);
    app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.run();
}
