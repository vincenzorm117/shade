import AppKit

extension NSImage {
    /// The menu bar icon: a window with its left half filled. A template, so it adapts to the menu bar.
    @MainActor
    static var shadeStatusItem: NSImage {
        let image = NSImage(size: NSSize(width: 18, height: 18), flipped: false) { bounds in
            let frame = bounds.insetBy(dx: 1.75, dy: 3.25)
            let outline = NSBezierPath(roundedRect: frame, xRadius: 3, yRadius: 3)
            outline.lineWidth = 1.5
            NSColor.black.setStroke()
            outline.stroke()

            let inner = frame.insetBy(dx: 2, dy: 2)
            let pane = NSRect(x: inner.minX, y: inner.minY, width: floor(inner.width / 2), height: inner.height)
            NSColor.black.setFill()
            NSBezierPath(roundedRect: pane, xRadius: 1.25, yRadius: 1.25).fill()
            return true
        }
        image.isTemplate = true
        image.accessibilityDescription = "Shade"
        return image
    }
}
