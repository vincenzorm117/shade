import CoreGraphics

/// A window that can be moved and resized. Frames use Accessibility coordinates (top-left origin).
@MainActor
public protocol MovableWindow {
    /// The current frame, or `nil` if the window can't be read.
    var frame: CGRect? { get }
    /// Asks the window to take a frame. Apps may round or limit the size they accept.
    func requestFrame(_ frame: CGRect)
}

/// Moves windows, making the best of apps that don't accept arbitrary sizes.
@MainActor
public enum WindowMover {
    /// How much smaller each retry is, in points.
    static let shrinkStep: CGFloat = 2
    /// Retries stop below this fraction of the target size.
    static let minimumScale: CGFloat = 0.85

    /// Moves `window` to `target`.
    /// - Parameters:
    ///   - target: the wanted frame, in Accessibility coordinates.
    ///   - bounds: the area the window should stay inside, in Accessibility coordinates.
    public static func move(_ window: some MovableWindow, to target: CGRect, within bounds: CGRect) {
        guard window.frame != nil else { return }
        window.requestFrame(target)
        fit(window, to: target)
        keep(window, within: bounds)
    }

    /// Handles windows that resize in steps, such as terminals: shrinks the request until the
    /// window fits in `target`, then centers it there.
    private static func fit(_ window: some MovableWindow, to target: CGRect) {
        guard var actual = window.frame, actual != target else { return }
        var request = target
        while actual.width > target.width || actual.height > target.height {
            if actual.width > target.width { request.size.width -= shrinkStep }
            if actual.height > target.height { request.size.height -= shrinkStep }
            if request.width < target.width * minimumScale || request.height < target.height * minimumScale {
                break
            }
            window.requestFrame(request)
            guard let updated = window.frame else { return }
            actual = updated
        }
        request.origin.x += floor((target.width - actual.width) / 2)
        request.origin.y += floor((target.height - actual.height) / 2)
        window.requestFrame(request)
    }

    /// Pulls a window that ended up partly outside `bounds` back in.
    private static func keep(_ window: some MovableWindow, within bounds: CGRect) {
        guard let actual = window.frame else { return }
        var request = actual
        if actual.minX < bounds.minX {
            request.origin.x = bounds.minX
        } else if actual.maxX > bounds.maxX {
            request.origin.x = bounds.maxX - actual.width
        }
        // The bottom edge wins for windows taller than the bounds only if the top still fits,
        // so a title bar never ends up out of reach above the screen.
        if actual.maxY > bounds.maxY {
            request.origin.y = bounds.maxY - actual.height
        }
        if request.minY < bounds.minY {
            request.origin.y = bounds.minY
        }
        if request != actual {
            window.requestFrame(request)
        }
    }
}
