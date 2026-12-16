import AppKit
import SwiftUI

/// A titled window made of Liquid Glass, sized to fit its SwiftUI content.
final class GlassWindow: NSWindow {
    init(title: String, content: some View) {
        super.init(
            contentRect: .zero, styleMask: [.titled, .closable, .fullSizeContentView], backing: .buffered, defer: true
        )
        self.title = title
        titlebarAppearsTransparent = true
        isMovableByWindowBackground = true
        isReleasedWhenClosed = false
        isOpaque = false
        backgroundColor = .clear

        let hostingView = NSHostingView(rootView: content)
        hostingView.sizingOptions = [.preferredContentSize, .minSize, .maxSize]
        let glass = NSGlassEffectView()
        glass.contentView = hostingView
        contentView = glass
        setContentSize(hostingView.fittingSize)
        center()
    }

    /// Shows the window and brings the app, which normally stays in the background, to the front.
    func present() {
        NSApp.activate(ignoringOtherApps: true)
        makeKeyAndOrderFront(nil)
    }
}
