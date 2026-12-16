import AppKit
import SwiftUI
import WindowKit

/// Asks for the Accessibility permission and disappears by itself once it is granted.
@MainActor
final class AccessibilityPrompt {
    private var window: FrostedWindow?
    private var timer: Timer?
    private var activationObserver: NSObjectProtocol?

    func showIfNeeded() {
        guard !Accessibility.isTrusted, window == nil else { return }
        let window = FrostedWindow(title: "Shade", content: AccessibilityPromptView { [weak self] in
            self?.openSettings()
        })
        // Stays above System Settings, so that the icon can be dragged into it.
        window.level = .floating
        self.window = window
        window.present()
        timer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.closeIfTrusted() }
        }
        activationObserver = NotificationCenter.default.addObserver(
            forName: NSApplication.didBecomeActiveNotification, object: nil, queue: .main
        ) { [weak self] _ in
            MainActor.assumeIsolated { self?.closeIfTrusted() }
        }
    }

    private func openSettings() {
        Accessibility.requestAccess()
        Accessibility.openSettings()
        // Moves aside, so that it doesn't cover the list in System Settings.
        if let window, let screen = window.screen ?? NSScreen.main {
            let visible = screen.visibleFrame
            window.setFrameOrigin(NSPoint(x: visible.minX + 40, y: visible.midY - window.frame.height / 2))
        }
    }

    private func closeIfTrusted() {
        guard Accessibility.isTrusted else { return }
        timer?.invalidate()
        timer = nil
        if let activationObserver {
            NotificationCenter.default.removeObserver(activationObserver)
        }
        activationObserver = nil
        window?.close()
        window = nil
    }
}

struct AccessibilityPromptView: View {
    let openSettings: () -> Void

    var body: some View {
        VStack(spacing: 14) {
            Image(nsImage: NSApp.applicationIconImage)
                .resizable()
                .frame(width: 72, height: 72)
                // Dropping the app itself into the Accessibility list adds it there.
                .onDrag { NSItemProvider(object: Bundle.main.bundleURL as NSURL) }
                .help(Text("Drag Shade into the Accessibility list"))
                .accessibilityHidden(true)
            Text("Shade needs your permission to move windows")
                .font(.title3.bold())
                .fixedSize(horizontal: false, vertical: true)
            Text("Turn on Shade under Privacy & Security › Accessibility in System Settings. Until then, its shortcuts can't do anything.")
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
            Button("Open System Settings", action: openSettings)
                .buttonStyle(.glassProminent)
                .controlSize(.large)
                .keyboardShortcut(.defaultAction)
                .padding(.top, 4)
            Text("Or drag this icon into the Accessibility list. If Shade is already listed but still doesn't work, remove it with – and drag it in again.")
                .font(.callout)
                .foregroundStyle(.secondary)
                .fixedSize(horizontal: false, vertical: true)
        }
        .multilineTextAlignment(.center)
        .padding(.horizontal, 32)
        .padding(.top, 12)
        .padding(.bottom, 28)
        .frame(width: 400)
    }
}
