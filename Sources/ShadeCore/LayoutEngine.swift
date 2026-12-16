import CoreGraphics

/// Computes where a window should go. Pure geometry: no AppKit, no side effects.
///
/// All rectangles use Cocoa's bottom-left origin, so a larger `y` is further up.
public enum LayoutEngine {
    /// How far each "Make Larger" / "Make Smaller" step changes a window's size.
    static let sizeStep: CGFloat = 30

    /// The frame `action` gives a window, or `nil` for actions that don't compute one.
    /// - Parameters:
    ///   - window: the window's current frame.
    ///   - screen: the visible frame of the screen the window should end up on.
    public static func frame(for action: WindowAction, window: CGRect, screen: CGRect) -> CGRect? {
        switch action {
        case .center: centered(window, in: screen)
        case .fullscreen: screen
        case .leftHalf: cycledWidth(.minXEdge, rows: .full, window: window, screen: screen)
        case .rightHalf: cycledWidth(.maxXEdge, rows: .full, window: window, screen: screen)
        case .topHalf: cycledHeight(.maxYEdge, window: window, screen: screen)
        case .bottomHalf: cycledHeight(.minYEdge, window: window, screen: screen)
        case .upperLeft: cycledWidth(.minXEdge, rows: .top, window: window, screen: screen)
        case .lowerLeft: cycledWidth(.minXEdge, rows: .bottom, window: window, screen: screen)
        case .upperRight: cycledWidth(.maxXEdge, rows: .top, window: window, screen: screen)
        case .lowerRight: cycledWidth(.maxXEdge, rows: .bottom, window: window, screen: screen)
        case .nextDisplay, .previousDisplay: fits(window, in: screen) ? centered(window, in: screen) : screen
        case .nextThird: third(after: window, offset: 1, screen: screen)
        case .previousThird: third(after: window, offset: -1, screen: screen)
        case .larger: resized(window, by: sizeStep, screen: screen)
        case .smaller: resized(window, by: -sizeStep, screen: screen)
        case .undo, .redo: nil
        }
    }

    // MARK: - Centering

    private static func fits(_ window: CGRect, in screen: CGRect) -> Bool {
        window.width <= screen.width && window.height <= screen.height
    }

    private static func centered(_ window: CGRect, in screen: CGRect) -> CGRect {
        CGRect(
            x: floor(screen.width / 2) - floor(window.width / 2) + screen.minX,
            y: floor(screen.height / 2) - floor(window.height / 2) + screen.minY,
            width: window.width,
            height: window.height
        )
    }

    /// Whether `window` occupies `slot`: inside it and centered to within a point.
    /// Windows that can't fill a slot exactly (terminals, for example) still count.
    private static func occupies(_ window: CGRect, _ slot: CGRect) -> Bool {
        slot.contains(window)
            && abs(window.midX - slot.midX) <= 1
            && abs(window.midY - slot.midY) <= 1
    }

    // MARK: - Halves and corners

    private enum Rows { case full, top, bottom }

    /// Half the screen's width against a side, cycling ½ → ⅔ → ⅓ on repeated use.
    private static func cycledWidth(_ edge: CGRectEdge, rows: Rows, window: CGRect, screen: CGRect) -> CGRect {
        var band = screen
        if rows != .full {
            band.size.height = floor(screen.height / 2)
        }
        if rows == .top {
            band.origin.y = screen.maxY - band.height
        }
        func slot(_ width: CGFloat) -> CGRect {
            // The right half starts where the left half ends; wider and narrower
            // slots are flush with the edge instead.
            CGRect(x: band.minX, y: band.minY, width: width, height: band.height)
        }
        var half = slot(floor(screen.width / 2))
        var wide = slot(floor(screen.width * 2 / 3))
        var narrow = slot(floor(screen.width / 3))
        if edge == .maxXEdge {
            half.origin.x += half.width
            wide.origin.x = screen.maxX - wide.width
            narrow.origin.x = screen.maxX - narrow.width
        }
        return nextInCycle(half, wide, narrow, window: window)
    }

    /// Half the screen's height against the top or bottom, cycling ½ → ⅔ → ⅓.
    private static func cycledHeight(_ edge: CGRectEdge, window: CGRect, screen: CGRect) -> CGRect {
        func slot(_ height: CGFloat) -> CGRect {
            CGRect(
                x: screen.minX,
                y: edge == .maxYEdge ? screen.maxY - height : screen.minY,
                width: screen.width,
                height: height
            )
        }
        return nextInCycle(
            slot(floor(screen.height / 2)),
            slot(floor(screen.height * 2 / 3)),
            slot(floor(screen.height / 3)),
            window: window
        )
    }

    private static func nextInCycle(_ half: CGRect, _ wide: CGRect, _ narrow: CGRect, window: CGRect) -> CGRect {
        if occupies(window, half) { return wide }
        if occupies(window, wide) { return narrow }
        return half
    }

    // MARK: - Thirds

    /// Steps through the three columns (left to right), then the three rows (top to bottom).
    private static func third(after window: CGRect, offset: Int, screen: CGRect) -> CGRect {
        let width = floor(screen.width / 3)
        let height = floor(screen.height / 3)
        let columns = (0..<3).map {
            CGRect(x: screen.minX + width * CGFloat($0), y: screen.minY, width: width, height: screen.height)
        }
        let rows = (1...3).map {
            CGRect(x: screen.minX, y: screen.maxY - height * CGFloat($0), width: screen.width, height: height)
        }
        let slots = columns + rows
        guard let current = slots.firstIndex(where: { occupies(window, $0) }) else { return slots[0] }
        return slots[(current + offset + slots.count) % slots.count]
    }

    // MARK: - Larger and smaller

    /// Grows or shrinks a window around its center. Edges touching the screen stay put.
    private static func resized(_ window: CGRect, by delta: CGFloat, screen: CGRect) -> CGRect {
        let oldX = Span(origin: window.minX, length: window.width)
        let oldY = Span(origin: window.minY, length: window.height)
        let screenX = Span(origin: screen.minX, length: screen.width)
        let screenY = Span(origin: screen.minY, length: screen.height)

        var x: Span
        var y: Span
        if delta < 0, oldX.fills(screenX), oldY.fills(screenY) {
            // A window filling the screen would otherwise be pinned on all sides.
            x = oldX.grown(by: delta)
            y = oldY.grown(by: delta)
        } else {
            x = oldX.grown(by: delta, pinnedWithin: screenX)
            y = oldY.grown(by: delta, pinnedWithin: screenY)
            x.length = min(x.length, screenX.length)
            if y.length >= screenY.length {
                y = Span(origin: oldY.origin, length: screenY.length)
            }
        }

        let isTooSmall = x.length <= floor(screen.width / 4) || y.length <= floor(screen.height / 4)
        return isTooSmall ? window : CGRect(x: x.origin, y: y.origin, width: x.length, height: y.length)
    }
}

/// One axis of a rectangle.
private struct Span {
    /// How close an edge must be to the screen's edge to count as touching it.
    static let edgeTolerance: CGFloat = 5

    var origin: CGFloat
    var length: CGFloat
    var end: CGFloat { origin + length }

    func touchesStart(of other: Span) -> Bool { abs(origin - other.origin) <= Self.edgeTolerance }
    func touchesEnd(of other: Span) -> Bool { abs(end - other.end) <= Self.edgeTolerance }
    func fills(_ other: Span) -> Bool { touchesStart(of: other) && touchesEnd(of: other) }

    func grown(by delta: CGFloat) -> Span {
        Span(origin: origin - floor(delta / 2), length: length + delta)
    }

    func grown(by delta: CGFloat, pinnedWithin bounds: Span) -> Span {
        if fills(bounds) { return bounds }
        var result = grown(by: delta)
        if touchesEnd(of: bounds) { result.origin = bounds.end - result.length }
        if touchesStart(of: bounds) { result.origin = bounds.origin }
        return result
    }
}
