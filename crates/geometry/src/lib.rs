//! Points, sizes and rectangles, as macOS understands them.
//!
//! [`Rect`] answers like `CGRect` does, which the Swift code this was ported from relied on.
//! A size may be negative, in which case the rectangle extends backwards from its origin;
//! edges, comparisons and intersections all look at the rectangle that results.

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub const ZERO: Point = Point::new(0.0, 0.0);

    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f64,
    pub height: f64,
}

impl Size {
    pub const ZERO: Size = Size::new(0.0, 0.0);

    pub const fn new(width: f64, height: f64) -> Self {
        Self { width, height }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Rect {
    pub origin: Point,
    pub size: Size,
}

impl Rect {
    pub const ZERO: Rect = Rect::new(0.0, 0.0, 0.0, 0.0);

    pub const fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self { origin: Point::new(x, y), size: Size::new(width, height) }
    }

    pub fn min_x(&self) -> f64 {
        self.origin.x + self.size.width.min(0.0)
    }

    pub fn mid_x(&self) -> f64 {
        self.origin.x + self.size.width / 2.0
    }

    pub fn max_x(&self) -> f64 {
        self.origin.x + self.size.width.max(0.0)
    }

    pub fn min_y(&self) -> f64 {
        self.origin.y + self.size.height.min(0.0)
    }

    pub fn mid_y(&self) -> f64 {
        self.origin.y + self.size.height / 2.0
    }

    pub fn max_y(&self) -> f64 {
        self.origin.y + self.size.height.max(0.0)
    }

    /// Never negative.
    pub fn width(&self) -> f64 {
        self.size.width.abs()
    }

    /// Never negative.
    pub fn height(&self) -> f64 {
        self.size.height.abs()
    }

    /// The same rectangle with a size that isn't negative.
    pub fn standardized(&self) -> Rect {
        Rect::new(self.min_x(), self.min_y(), self.width(), self.height())
    }

    /// Whether all of `other` is inside this rectangle. Sharing an edge counts as inside.
    pub fn contains(&self, other: Rect) -> bool {
        self.min_x() <= other.min_x()
            && self.max_x() >= other.max_x()
            && self.min_y() <= other.min_y()
            && self.max_y() >= other.max_y()
    }

    /// The part that both rectangles cover, or `None` if they are apart.
    /// Rectangles that only touch have an intersection without width or height.
    pub fn intersection(&self, other: Rect) -> Option<Rect> {
        let min_x = self.min_x().max(other.min_x());
        let max_x = self.max_x().min(other.max_x());
        let min_y = self.min_y().max(other.min_y());
        let max_y = self.max_y().min(other.max_y());
        if min_x > max_x || min_y > max_y {
            return None;
        }
        Some(Rect::new(min_x, min_y, max_x - min_x, max_y - min_y))
    }
}

/// Rectangles are equal if they cover the same area, however their sizes are written.
impl PartialEq for Rect {
    fn eq(&self, other: &Self) -> bool {
        let (a, b) = (self.standardized(), other.standardized());
        a.origin == b.origin && a.size == b.size
    }
}
