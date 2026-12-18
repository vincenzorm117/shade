use window_kit::{Rect, ScreenGeometry, ScreenInfo};

fn screen(x: f64, y: f64, width: f64, height: f64) -> ScreenInfo {
    ScreenInfo { frame: Rect::new(x, y, width, height), visible_frame: Rect::new(x, y + 20.0, width, height - 40.0) }
}

fn primary() -> ScreenInfo {
    screen(0.0, 0.0, 1440.0, 900.0)
}

fn left() -> ScreenInfo {
    screen(-1920.0, 100.0, 1920.0, 1080.0)
}

fn right() -> ScreenInfo {
    screen(1440.0, -300.0, 2560.0, 1440.0)
}

fn geometry() -> ScreenGeometry {
    ScreenGeometry::new([left(), right(), primary()])
}

#[test]
fn order_is_stable_whatever_the_input_order() {
    assert_eq!(geometry().screens(), [primary(), right(), left()]);
    assert_eq!(ScreenGeometry::new([right(), primary(), left()]), geometry());
}

#[test]
fn screens_sharing_a_left_edge_are_ordered_top_to_bottom() {
    let above = screen(0.0, 900.0, 1440.0, 900.0);
    let below = screen(0.0, -900.0, 1440.0, 900.0);
    assert_eq!(ScreenGeometry::new([below, above, primary()]).screens(), [primary(), above, below]);
}

#[test]
fn flipping_uses_the_primary_screen_and_is_its_own_inverse() {
    let geometry = geometry();
    let window = Rect::new(10.0, 25.0, 400.0, 300.0);
    assert_eq!(geometry.flipped(window), Rect::new(10.0, 575.0, 400.0, 300.0));
    assert_eq!(geometry.flipped(geometry.flipped(window)), window);
    // Above the top of the primary screen, Accessibility coordinates are negative.
    assert_eq!(geometry.flipped(Rect::new(-100.0, 950.0, 50.0, 50.0)).min_y(), -100.0);
}

#[test]
fn finds_the_screen_showing_most_of_a_window() {
    let geometry = geometry();
    assert_eq!(geometry.screen_containing(Rect::new(100.0, 100.0, 200.0, 200.0)), Some(primary()));
    assert_eq!(geometry.screen_containing(Rect::new(-50.0, 200.0, 200.0, 200.0)), Some(primary()));
    assert_eq!(geometry.screen_containing(Rect::new(-150.0, 200.0, 200.0, 200.0)), Some(left()));
    assert_eq!(geometry.screen_containing(Rect::new(9000.0, 9000.0, 10.0, 10.0)), None);
}

#[test]
fn stepping_wraps_around() {
    let geometry = geometry();
    assert_eq!(geometry.screen_after(primary(), 1), Some(right()));
    assert_eq!(geometry.screen_after(right(), 1), Some(left()));
    assert_eq!(geometry.screen_after(left(), 1), Some(primary()));
    assert_eq!(geometry.screen_after(primary(), -1), Some(left()));
    assert_eq!(ScreenGeometry::new([primary()]).screen_after(primary(), 1), None);
}
