//! The keyboard shortcuts macOS itself uses, as set in System Settings › Keyboard.

use crate::carbon;
use crate::key::{self, code};
use crate::{KeyCombo, Modifiers};
use objc2_core_foundation::{CFArray, CFBoolean, CFDictionary, CFNumber, CFRetained, CFString, CFType};
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::atomic::{AtomicPtr, Ordering};

/// One of the system's shortcuts, as `CopySymbolicHotKeys` describes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SymbolicHotKey {
    pub is_enabled: bool,
    pub key_code: i64,
    /// A Carbon modifier mask.
    pub modifiers: i64,
}

/// Whether an enabled system shortcut already uses `combo`.
pub fn contains(combo: KeyCombo) -> bool {
    let mut list: *const CFArray = ptr::null();
    // SAFETY: `list` is a valid place to store the result.
    if unsafe { carbon::CopySymbolicHotKeys(&mut list) } != carbon::noErr {
        return false;
    }
    // SAFETY: On success the function stores an array that the caller owns, or nothing.
    let Some(list) = NonNull::new(list.cast_mut()).map(|list| unsafe { CFRetained::from_raw(list) }) else {
        return false;
    };
    // SAFETY: Arrays from the system hold CoreFoundation objects.
    let entries = unsafe { list.cast_unchecked::<CFType>() };
    let hot_keys: Option<Vec<Option<SymbolicHotKey>>> =
        entries.iter().map(|entry| SymbolicHotKey::read(&entry)).collect();
    // As in Swift, where a list with anything but dictionaries in it wasn't looked at.
    hot_keys.is_some_and(|hot_keys| hot_keys.into_iter().flatten().any(|hot_key| hot_key.matches(combo)))
}

impl SymbolicHotKey {
    /// Reads an entry of the system's list. The outer `None` means that it isn't a
    /// dictionary, the inner one that it lacks a value or has one of the wrong type.
    fn read(entry: &CFType) -> Option<Option<Self>> {
        let entry = entry.downcast_ref::<CFDictionary>()?;
        // SAFETY: The system's dictionaries have strings as keys and objects as values.
        let entry = unsafe { entry.cast_unchecked::<CFString, CFType>() };
        let number = |name: &'static str| entry.get(&carbon::key(name))?.downcast_ref::<CFNumber>()?.as_i64();
        let is_enabled = entry.get(&carbon::key(carbon::kHISymbolicHotKeyEnabled));
        Some((|| {
            Some(Self {
                is_enabled: is_enabled?.downcast_ref::<CFBoolean>()?.as_bool(),
                key_code: number(carbon::kHISymbolicHotKeyCode)?,
                modifiers: number(carbon::kHISymbolicHotKeyModifiers)?,
            })
        })())
    }

    /// Whether this shortcut is enabled and uses `combo`.
    pub fn matches(&self, combo: KeyCombo) -> bool {
        if !self.is_enabled || self.key_code != i64::from(combo.key_code) {
            return false;
        }
        // Arrows and function keys always carry the Fn flag. On any other key it means that
        // Fn must be held, which no `KeyCombo` can match.
        let requires_fn = self.modifiers & FN_MASK != 0 && !implies_fn(combo.key_code);
        !requires_fn && Modifiers::from_carbon(self.modifiers) == combo.modifiers
    }
}

const FN_MASK: i64 = 1 << 17;

fn implies_fn(key_code: u16) -> bool {
    const KEYS: [u16; 10] = [
        code::LEFT_ARROW,
        code::RIGHT_ARROW,
        code::UP_ARROW,
        code::DOWN_ARROW,
        code::HOME,
        code::END,
        code::PAGE_UP,
        code::PAGE_DOWN,
        code::FORWARD_DELETE,
        code::HELP,
    ];
    key::is_function_key(key_code) || KEYS.contains(&key_code)
}

// Pausing

static PAUSE_TOKEN: AtomicPtr<c_void> = AtomicPtr::new(ptr::null_mut());

/// Turns system shortcuts off so that a shortcut recorder can receive them.
/// Only has an effect while this app is active. Balance with [`resume`].
pub fn pause() {
    if PAUSE_TOKEN.load(Ordering::Relaxed).is_null() {
        // SAFETY: May be called at any time; the token is passed back in `resume`.
        PAUSE_TOKEN
            .store(unsafe { carbon::PushSymbolicHotKeyMode(carbon::kHIHotKeyModeAllDisabled) }, Ordering::Relaxed);
    }
}

pub fn resume() {
    let token = PAUSE_TOKEN.swap(ptr::null_mut(), Ordering::Relaxed);
    if !token.is_null() {
        // SAFETY: The token came from `PushSymbolicHotKeyMode` and is used once.
        unsafe { carbon::PopSymbolicHotKeyMode(token) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    const CONTROL_KEY: i64 = 4096;
    const CMD_KEY: i64 = 256;

    fn entry(key_code: u16, modifiers: i64, is_enabled: bool) -> SymbolicHotKey {
        SymbolicHotKey { is_enabled, key_code: i64::from(key_code), modifiers }
    }

    #[test]
    fn system_shortcuts_match_only_when_enabled_and_equal() {
        let left = KeyCombo::parse("ctrl+left").unwrap();
        assert!(entry(code::LEFT_ARROW, CONTROL_KEY | 1 << 17, true).matches(left));
        assert!(!entry(code::LEFT_ARROW, CONTROL_KEY | 1 << 17, false).matches(left));
        assert!(!entry(code::LEFT_ARROW, CMD_KEY, true).matches(left));
        let letter = KeyCombo::parse("ctrl+f").unwrap();
        assert!(entry(code::ANSI_F, CONTROL_KEY, true).matches(letter));
        assert!(!entry(code::ANSI_F, CONTROL_KEY | 1 << 17, true).matches(letter));
    }

    #[test]
    fn system_shortcuts_match_as_in_swift() {
        let fixture: Value = serde_json::from_str(include_str!("../tests/fixtures/keys.json")).unwrap();
        for key in fixture["keys"].as_array().unwrap() {
            let key_code = key["code"].as_u64().unwrap() as u16;
            assert_eq!(implies_fn(key_code), key["impliesFn"].as_bool().unwrap(), "{key_code}");
        }
        let cases = fixture["system"].as_array().unwrap();
        assert_eq!(cases.len(), 168);
        for case in cases {
            let hot_key = SymbolicHotKey {
                is_enabled: case["enabled"].as_bool().unwrap(),
                key_code: case["code"].as_i64().unwrap(),
                modifiers: case["mask"].as_i64().unwrap(),
            };
            let combo = KeyCombo::parse(case["combo"].as_str().unwrap()).unwrap();
            assert_eq!(hot_key.matches(combo), case["matches"].as_bool().unwrap(), "{case}");
        }
    }
}
