import CoreGraphics

/// A display's frames in Cocoa coordinates (bottom-left origin).
public struct ScreenInfo: Hashable, Sendable {
    public var frame: CGRect
    /// The part of `frame` not covered by the menu bar and the Dock.
    public var visibleFrame: CGRect

    public init(frame: CGRect, visibleFrame: CGRect) {
        self.frame = frame
        self.visibleFrame = visibleFrame
    }
}

/// The arrangement of all connected displays.
///
/// Also converts between the two coordinate systems macOS uses: Cocoa puts the origin at
/// the bottom left of the primary display, Accessibility at its top left.
public struct ScreenGeometry: Equatable, Sendable {
    /// Primary display first, then the rest from right to left, and top to bottom for
    /// displays that share a left edge.
    public let screens: [ScreenInfo]

    /// - Parameter screens: the displays in any order. The primary one has its origin at zero.
    public init(screens: [ScreenInfo]) {
        func rank(_ screen: ScreenInfo) -> (Int, CGFloat, CGFloat) {
            (screen.frame.origin == .zero ? 0 : 1, -screen.frame.minX, -screen.frame.minY)
        }
        self.screens = screens.sorted { rank($0) < rank($1) }
    }

    /// Converts a rectangle between Cocoa and Accessibility coordinates, in either direction.
    public func flipped(_ rect: CGRect) -> CGRect {
        guard let primary = screens.first else { return rect }
        var result = rect
        result.origin.y = primary.frame.height - rect.maxY
        return result
    }

    /// The screen that contains `rect` (in Cocoa coordinates), or else the one showing most of it.
    public func screen(containing rect: CGRect) -> ScreenInfo? {
        if let container = screens.first(where: { $0.frame.contains(rect) }) {
            return container
        }
        var best: (screen: ScreenInfo, area: CGFloat)?
        for screen in screens {
            let overlap = screen.frame.intersection(rect)
            let area = overlap.isNull ? 0 : overlap.width * overlap.height
            if area > (best?.area ?? 0) { best = (screen, area) }
        }
        return best?.screen
    }

    /// The screen `offset` places after `screen`, wrapping around.
    /// Returns `nil` if there is no other screen to go to.
    public func screen(_ offset: Int, after screen: ScreenInfo) -> ScreenInfo? {
        guard screens.count > 1, let index = screens.firstIndex(of: screen) else { return nil }
        let count = screens.count
        return screens[((index + offset) % count + count) % count]
    }
}
