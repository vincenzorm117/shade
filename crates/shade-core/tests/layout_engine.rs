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

#[test]
fn repeated_use_cycles_through_sizes() {
    let r = Rect::new;
    let cycles = [
        (WindowAction::LeftHalf, [r(100., 50., 720., 877.), r(100., 50., 960., 877.), r(100., 50., 480., 877.)]),
        (WindowAction::RightHalf, [r(820., 50., 720., 877.), r(581., 50., 960., 877.), r(1061., 50., 480., 877.)]),
        (WindowAction::TopHalf, [r(100., 489., 1441., 438.), r(100., 343., 1441., 584.), r(100., 635., 1441., 292.)]),
        (WindowAction::BottomHalf, [r(100., 50., 1441., 438.), r(100., 50., 1441., 584.), r(100., 50., 1441., 292.)]),
        (WindowAction::UpperLeft, [r(100., 489., 720., 438.), r(100., 489., 960., 438.), r(100., 489., 480., 438.)]),
        (WindowAction::LowerLeft, [r(100., 50., 720., 438.), r(100., 50., 960., 438.), r(100., 50., 480., 438.)]),
        (WindowAction::UpperRight, [r(820., 489., 720., 438.), r(581., 489., 960., 438.), r(1061., 489., 480., 438.)]),
        (WindowAction::LowerRight, [r(820., 50., 720., 438.), r(581., 50., 960., 438.), r(1061., 50., 480., 438.)]),
    ];
    for (action, expected) in cycles {
        let mut current = WINDOW;
        for frame in expected.into_iter().chain([expected[0]]) {
            current = apply(action, current);
            assert_eq!(current, frame, "{action:?}");
        }
    }
}

#[test]
fn next_third_walks_columns_then_rows() {
    let expected = [
        Rect::new(100.0, 50.0, 480.0, 877.0),
        Rect::new(580.0, 50.0, 480.0, 877.0),
        Rect::new(1060.0, 50.0, 480.0, 877.0),
        Rect::new(100.0, 635.0, 1441.0, 292.0),
        Rect::new(100.0, 343.0, 1441.0, 292.0),
        Rect::new(100.0, 51.0, 1441.0, 292.0),
    ];
    let mut current = WINDOW;
    for frame in expected.into_iter().chain([expected[0]]) {
        current = apply(WindowAction::NextThird, current);
        assert_eq!(current, frame);
    }
    for frame in expected.into_iter().rev() {
        current = apply(WindowAction::PreviousThird, current);
        assert_eq!(current, frame);
    }
}

#[test]
fn larger_and_smaller_keep_the_center() {
    assert_eq!(apply(WindowAction::Larger, WINDOW), Rect::new(285.0, 185.0, 530.0, 430.0));
    assert_eq!(apply(WindowAction::Smaller, WINDOW), Rect::new(315.0, 215.0, 470.0, 370.0));
}

#[test]
fn resizing_keeps_touching_edges_pinned() {
    let left = Rect::new(100.0, 50.0, 720.0, 877.0);
    assert_eq!(apply(WindowAction::Smaller, left), Rect::new(100.0, 50.0, 690.0, 877.0));
    let right = Rect::new(821.0, 50.0, 720.0, 877.0);
    assert_eq!(apply(WindowAction::Larger, right), Rect::new(791.0, 50.0, 750.0, 877.0));
}

#[test]
fn shrinking_a_fullscreen_window_shrinks_all_sides() {
    assert_eq!(apply(WindowAction::Smaller, SCREEN), Rect::new(115.0, 65.0, 1411.0, 847.0));
    assert_eq!(apply(WindowAction::Larger, SCREEN), SCREEN);
}

#[test]
fn smaller_stops_at_a_quarter_of_the_screen() {
    let small = Rect::new(300.0, 200.0, 390.0, 400.0);
    assert_eq!(apply(WindowAction::Smaller, small), small);
}
