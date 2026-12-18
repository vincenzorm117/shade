use geometry::Rect;
use shade_core::{WindowAction, layout_engine};

/// Odd sizes and a non-zero origin expose rounding mistakes.
const SCREEN: Rect = Rect::new(100.0, 50.0, 1441.0, 877.0);
const WINDOW: Rect = Rect::new(300.0, 200.0, 500.0, 400.0);

fn apply(action: WindowAction, window: Rect) -> Rect {
    layout_engine::frame(action, window, SCREEN).unwrap()
}

#[test]
fn center_keeps_size() {
    assert_eq!(apply(WindowAction::Center, WINDOW), Rect::new(570.0, 288.0, 500.0, 400.0));
}

#[test]
fn fullscreen_fills_visible_frame() {
    assert_eq!(apply(WindowAction::Fullscreen, WINDOW), SCREEN);
}

#[test]
fn display_moves_center_or_fill() {
    for action in [WindowAction::NextDisplay, WindowAction::PreviousDisplay] {
        assert_eq!(apply(action, WINDOW), apply(WindowAction::Center, WINDOW));
        assert_eq!(apply(action, Rect::new(0.0, 0.0, 2000.0, 400.0)), SCREEN);
    }
}

#[test]
fn history_actions_have_no_frame() {
    for action in [WindowAction::Undo, WindowAction::Redo] {
        assert_eq!(layout_engine::frame(action, WINDOW, SCREEN), None);
    }
}
