//! The window actions and where each one puts a window.

mod app_exclusions;
pub mod layout_engine;
mod undo_history;
mod window_action;

pub use app_exclusions::AppExclusions;
pub use undo_history::UndoHistory;
pub use window_action::{Section, WindowAction};
