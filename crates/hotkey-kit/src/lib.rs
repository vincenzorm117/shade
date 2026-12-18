//! Global shortcuts: key combos, registration, storage and a recorder control.

mod carbon;
mod hot_key_center;
mod json;
pub mod key;
mod key_combo;
mod key_combo_recorder;
mod key_glyphs;
mod recording_session;
mod recording_state;
mod shortcut_store;
pub mod system_hot_keys;

pub use hot_key_center::HotKeyCenter;
pub use json::JsonError;
pub use key_combo::{KeyCombo, Modifiers, ParseKeyComboError};
pub use key_combo_recorder::{KeyComboRecorder, Labels};
pub use recording_session::RecordingSession;
pub use recording_state::{Outcome, RecorderEvent, RecordingState};
pub use shortcut_store::{LoadError, ShortcutStore};
