import AppKit
import HotKeyKit

@MainActor
enum Alerts {
    static func shortcutInUse(_ combo: KeyCombo) {
        run(
            String(localized: "\(combo.displayString) is already in use"),
            String(localized: "Another Shade action uses this shortcut. Choose a different one, or clear the other action's shortcut first.")
        )
    }

    static func shortcutInUseBySystem(_ combo: KeyCombo) {
        run(
            String(localized: "\(combo.displayString) is already in use"),
            String(localized: "macOS uses this shortcut. To use it in Shade, first change it under Keyboard › Keyboard Shortcuts in System Settings.")
        )
    }

    static func confirmRestoringDefaults() -> Bool {
        let alert = confirmation(
            String(localized: "Restore the default shortcuts?"),
            String(localized: "This replaces all of your custom shortcuts."),
            confirm: String(localized: "Restore Defaults")
        )
        return alert.runModal() == .alertFirstButtonReturn
    }

    static func confirmRunningInBackground() -> (isConfirmed: Bool, isSuppressed: Bool) {
        let alert = confirmation(
            String(localized: "Run Shade without a menu?"),
            String(localized: "Shade will keep working in the background. To get back to this window, open Shade again from the Applications folder."),
            confirm: String(localized: "OK")
        )
        alert.showsSuppressionButton = true
        let isConfirmed = alert.runModal() == .alertFirstButtonReturn
        return (isConfirmed, alert.suppressionButton?.state == .on)
    }

    private static func confirmation(_ title: String, _ message: String, confirm: String) -> NSAlert {
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = message
        alert.addButton(withTitle: confirm)
        alert.addButton(withTitle: String(localized: "Cancel"))
        return alert
    }

    private static func run(_ title: String, _ message: String) {
        let alert = NSAlert()
        alert.alertStyle = .warning
        alert.messageText = title
        alert.informativeText = message
        alert.addButton(withTitle: String(localized: "OK"))
        alert.runModal()
    }
}
