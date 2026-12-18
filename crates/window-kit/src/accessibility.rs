//! The Accessibility permission that controlling other apps' windows requires.

use objc2_app_kit::NSWorkspace;
use objc2_application_services::{AXIsProcessTrusted, AXIsProcessTrustedWithOptions, kAXTrustedCheckOptionPrompt};
use objc2_core_foundation::{CFBoolean, CFDictionary, CFString};
use objc2_foundation::{NSString, NSURL};

pub fn is_trusted() -> bool {
    // SAFETY: Takes no arguments and may be called at any time.
    unsafe { AXIsProcessTrusted() }
}

/// Lists this app under Privacy & Security › Accessibility, where the user can enable it.
/// macOS shows its own prompt if the app hasn't been allowed yet.
pub fn request_access() {
    // SAFETY: The constant is a valid string for as long as the framework is loaded.
    let prompt: &CFString = unsafe { kAXTrustedCheckOptionPrompt };
    let options = CFDictionary::from_slices(&[prompt], &[CFBoolean::new(true)]);
    // SAFETY: The option's value is a boolean, as the function expects.
    unsafe { AXIsProcessTrustedWithOptions(Some(options.as_opaque())) };
}

pub fn open_settings() {
    let pane = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility";
    if let Some(url) = NSURL::URLWithString(&NSString::from_str(pane)) {
        NSWorkspace::sharedWorkspace().openURL(&url);
    }
}
