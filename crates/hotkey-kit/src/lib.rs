//! Global shortcuts: key combos, registration, storage and a recorder control.

mod json;
pub mod key;
mod key_combo;
mod shortcut_store;

pub use json::JsonError;
pub use key_combo::{KeyCombo, Modifiers, ParseKeyComboError};
pub use shortcut_store::{LoadError, ShortcutStore};
