use std::cell::Cell;
use window_kit::{MovableWindow, Rect, Size, window_mover};

/// A window that accepts any position, and whatever size `adjust` makes of the wanted one.
struct FakeWindow<F: Fn(Size) -> Size> {
    current: Cell<Option<Rect>>,
    adjust: F,
    requests: Cell<usize>,
}

impl<F: Fn(Size) -> Size> FakeWindow<F> {
    fn new(frame: Option<Rect>, adjust: F) -> Self {
        Self { current: Cell::new(frame), adjust, requests: Cell::new(0) }
    }
}

impl<F: Fn(Size) -> Size> MovableWindow for FakeWindow<F> {
    fn frame(&self) -> Option<Rect> {
        self.current.get()
    }

    fn request_frame(&self, frame: Rect) {
        self.requests.set(self.requests.get() + 1);
        self.current.set(Some(Rect { origin: frame.origin, size: (self.adjust)(frame.size) }));
    }
}

const BOUNDS: Rect = Rect::new(0.0, 25.0, 1440.0, 875.0);
const START: Rect = Rect::new(50.0, 50.0, 300.0, 300.0);

#[test]
fn cooperative_windows_move_in_one_request() {
    let window = FakeWindow::new(Some(START), |size| size);
    let target = Rect::new(720.0, 25.0, 720.0, 875.0);
    window_mover::move_window(&window, target, BOUNDS);
    assert_eq!(window.frame(), Some(target));
    assert_eq!(window.requests.get(), 1);
}

#[test]
fn windows_that_round_up_shrink_to_fit_and_are_centered() {
    // Like a terminal with 20 pt cells that rounds up to whole cells.
    let window = FakeWindow::new(Some(START), |size| {
        Size::new((size.width / 20.0).ceil() * 20.0, (size.height / 20.0).ceil() * 20.0)
    });
    let target = Rect::new(0.0, 25.0, 715.0, 875.0);
    window_mover::move_window(&window, target, BOUNDS);
    assert_eq!(window.frame(), Some(Rect::new(7.0, 32.0, 700.0, 860.0)));
}

#[test]
fn windows_with_a_minimum_size_stay_on_screen() {
    let window = FakeWindow::new(Some(START), |size| Size::new(size.width.max(900.0), size.height));
    window_mover::move_window(&window, Rect::new(720.0, 25.0, 720.0, 875.0), BOUNDS);
    assert_eq!(window.frame(), Some(Rect::new(540.0, 25.0, 900.0, 875.0)));
}

#[test]
fn fixed_size_windows_are_centered_in_the_target() {
    let window = FakeWindow::new(Some(START), |_| Size::new(300.0, 300.0));
    window_mover::move_window(&window, Rect::new(0.0, 25.0, 720.0, 875.0), BOUNDS);
    assert_eq!(window.frame(), Some(Rect::new(210.0, 312.0, 300.0, 300.0)));
}

#[test]
fn title_bars_stay_reachable() {
    let window = FakeWindow::new(Some(START), |size| Size::new(size.width, size.height.max(1000.0)));
    window_mover::move_window(&window, Rect::new(0.0, 25.0, 720.0, 875.0), BOUNDS);
    assert_eq!(window.frame().map(|frame| frame.min_y()), Some(25.0));
}

#[test]
fn unreadable_windows_are_left_alone() {
    let window = FakeWindow::new(None, |size| size);
    window_mover::move_window(&window, START, BOUNDS);
    assert_eq!(window.requests.get(), 0);
}
