import AppKit
import SwiftUI

/// A titled window with a frosted, blurred background, sized to fit its SwiftUI content.
final class FrostedWindow: NSWindow {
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
        hostingView.translatesAutoresizingMaskIntoConstraints = false

        // Blurs what is behind the window, and keeps doing so while the window is inactive.
        let background = NSVisualEffectView()
        background.material = .windowBackground
        background.blendingMode = .behindWindow
        background.state = .active
        background.addSubview(hostingView)
        NSLayoutConstraint.activate([
            hostingView.leadingAnchor.constraint(equalTo: background.leadingAnchor),
            hostingView.trailingAnchor.constraint(equalTo: background.trailingAnchor),
            hostingView.topAnchor.constraint(equalTo: background.topAnchor),
            hostingView.bottomAnchor.constraint(equalTo: background.bottomAnchor),
        ])
        contentView = background
        setContentSize(hostingView.fittingSize)
        center()
    }

    /// Shows the window and brings the app, which normally stays in the background, to the front.
    func present() {
        NSApp.activate(ignoringOtherApps: true)
        makeKeyAndOrderFront(nil)
    }
}
