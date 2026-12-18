//! Global shortcuts: key combos, registration, storage and a recorder control.

pub mod key;
mod key_combo;

pub use key_combo::{KeyCombo, Modifiers, ParseKeyComboError};
