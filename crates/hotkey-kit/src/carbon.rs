//! The parts of Carbon that global shortcuts still depend on, declared by hand as there
//! are no bindings for them.

#![allow(non_snake_case, non_upper_case_globals)]

use objc2_core_foundation::{CFArray, CFRetained, CFString};
use std::ffi::c_void;

pub type OSStatus = i32;

pub const noErr: OSStatus = 0;

// System shortcuts

// The names behind the `kHISymbolicHotKey…` macros.
pub const kHISymbolicHotKeyCode: &str = "kHISymbolicHotKeyCode";
pub const kHISymbolicHotKeyModifiers: &str = "kHISymbolicHotKeyModifiers";
pub const kHISymbolicHotKeyEnabled: &str = "kHISymbolicHotKeyEnabled";

pub const kHIHotKeyModeAllDisabled: u32 = 1 << 0;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    pub fn CopySymbolicHotKeys(hot_keys: *mut *const CFArray) -> OSStatus;
    pub fn PushSymbolicHotKeyMode(options: u32) -> *mut c_void;
    pub fn PopSymbolicHotKeyMode(token: *mut c_void);
}

/// The dictionary key `name` of an entry of `CopySymbolicHotKeys`.
pub fn key(name: &'static str) -> CFRetained<CFString> {
    CFString::from_static_str(name)
}
