//! Other apps' windows: finding, moving and resizing them across displays.

pub mod accessibility;
mod screen_geometry;
pub mod window_mover;

pub use geometry::{Point, Rect, Size};
pub use screen_geometry::{ScreenGeometry, ScreenInfo};
pub use window_mover::MovableWindow;
