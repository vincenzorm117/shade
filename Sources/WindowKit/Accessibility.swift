import AppKit
import ApplicationServices

/// The Accessibility permission that controlling other apps' windows requires.
@MainActor
public enum Accessibility {
    public static var isTrusted: Bool { AXIsProcessTrusted() }

    /// Lists this app under Privacy & Security › Accessibility, where the user can enable it.
    /// macOS shows its own prompt if the app hasn't been allowed yet.
    public static func requestAccess() {
        // The value of `kAXTrustedCheckOptionPrompt`, which isn't concurrency-safe to read.
        let options = ["AXTrustedCheckOptionPrompt": true] as CFDictionary
        _ = AXIsProcessTrustedWithOptions(options)
    }

    public static func openSettings() {
        let pane = "x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility"
        if let url = URL(string: pane) {
            NSWorkspace.shared.open(url)
        }
    }
}
