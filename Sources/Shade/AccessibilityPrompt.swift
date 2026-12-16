import AppKit
import SwiftUI
import WindowKit

/// Asks for the Accessibility permission and disappears by itself once it is granted.
@MainActor
final class AccessibilityPrompt {
    private var window: FrostedWindow?
    private var timer: Timer?

    func showIfNeeded() {
        guard !Accessibility.isTrusted, window == nil else { return }
        let window = FrostedWindow(title: "Shade", content: AccessibilityPromptView {
            Accessibility.requestAccess()
            Accessibility.openSettings()
        })
        self.window = window
        window.present()
        timer = Timer.scheduledTimer(withTimeInterval: 1, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.closeIfTrusted() }
        }
    }

    private func closeIfTrusted() {
        guard Accessibility.isTrusted else { return }
        timer?.invalidate()
        timer = nil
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
        }
        .multilineTextAlignment(.center)
        .padding(.horizontal, 32)
        .padding(.top, 12)
        .padding(.bottom, 28)
        .frame(width: 400)
    }
}
