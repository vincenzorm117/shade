//! The parts of Carbon that global shortcuts still depend on, declared by hand as there
//! are no bindings for them.

#![allow(non_snake_case, non_upper_case_globals)]

use objc2_core_foundation::{CFArray, CFRetained, CFString};
use std::ffi::{c_ulong, c_void};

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

// Hotkeys

pub type EventTargetRef = *mut c_void;
pub type EventHandlerRef = *mut c_void;
pub type EventHandlerCallRef = *mut c_void;
pub type EventRef = *mut c_void;
pub type EventHotKeyRef = *mut c_void;
pub type EventHandler = extern "C" fn(EventHandlerCallRef, EventRef, *mut c_void) -> OSStatus;

pub const eventNotHandledErr: OSStatus = -9874;

/// `'keyb'`
pub const kEventClassKeyboard: u32 = u32::from_be_bytes(*b"keyb");
pub const kEventHotKeyPressed: u32 = 5;
/// `'----'`
pub const kEventParamDirectObject: u32 = u32::from_be_bytes(*b"----");
/// `'hkid'`
pub const typeEventHotKeyID: u32 = u32::from_be_bytes(*b"hkid");
pub const kEventHotKeyNoOptions: u32 = 0;

#[repr(C, packed(2))]
#[derive(Clone, Copy, Default)]
pub struct EventHotKeyID {
    pub signature: u32,
    pub id: u32,
}

#[repr(C, packed(2))]
#[derive(Clone, Copy)]
pub struct EventTypeSpec {
    pub eventClass: u32,
    pub eventKind: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    pub fn GetEventDispatcherTarget() -> EventTargetRef;

    pub fn InstallEventHandler(
        target: EventTargetRef,
        handler: EventHandler,
        type_count: c_ulong,
        types: *const EventTypeSpec,
        user_data: *mut c_void,
        handler_ref: *mut EventHandlerRef,
    ) -> OSStatus;

    pub fn GetEventParameter(
        event: EventRef,
        name: u32,
        kind: u32,
        actual_kind: *mut u32,
        buffer_size: c_ulong,
        actual_size: *mut c_ulong,
        data: *mut c_void,
    ) -> OSStatus;

    pub fn RegisterEventHotKey(
        key_code: u32,
        modifiers: u32,
        id: EventHotKeyID,
        target: EventTargetRef,
        options: u32,
        hot_key: *mut EventHotKeyRef,
    ) -> OSStatus;

    pub fn UnregisterEventHotKey(hot_key: EventHotKeyRef) -> OSStatus;
}

// Keyboard layouts

pub const kUCKeyActionDisplay: u16 = 3;
pub const kUCKeyTranslateNoDeadKeysMask: u32 = 1 << 0;

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    pub static kTISPropertyUnicodeKeyLayoutData: *const CFString;

    /// Returns an input source that the caller owns.
    pub fn TISCopyCurrentKeyboardLayoutInputSource() -> *mut c_void;
    /// Returns an input source that the caller owns.
    pub fn TISCopyCurrentASCIICapableKeyboardLayoutInputSource() -> *mut c_void;
    /// Returns a property that the input source keeps owning.
    pub fn TISGetInputSourceProperty(source: *mut c_void, key: *const CFString) -> *mut c_void;
    pub fn LMGetKbdType() -> u8;
}

#[link(name = "CoreServices", kind = "framework")]
unsafe extern "C" {
    pub fn UCKeyTranslate(
        layout: *const c_void,
        key_code: u16,
        action: u16,
        modifier_state: u32,
        keyboard_type: u32,
        options: u32,
        dead_key_state: *mut u32,
        maximum_length: c_ulong,
        actual_length: *mut c_ulong,
        characters: *mut u16,
    ) -> OSStatus;
}
