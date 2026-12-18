//! Other apps' windows: finding, moving and resizing them across displays.

pub mod accessibility;
mod ax_window;
mod screen_geometry;
mod screens;
pub mod window_mover;

pub use ax_window::AXWindow;
pub use geometry::{Point, Rect, Size};
pub use screen_geometry::{ScreenGeometry, ScreenInfo};
pub use window_mover::MovableWindow;
