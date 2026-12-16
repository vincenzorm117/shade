import AppKit
import HotKeyKit
import Observation
import ShadeCore

/// What the preferences window shows and does.
@MainActor
@Observable
final class PreferencesModel {
    let shortcuts: ShortcutController
    private let settings: Settings
    private let setStatusItemVisible: (Bool) -> Void

    private(set) var opensAtLogin = false
    private(set) var showsStatusItem: Bool

    init(shortcuts: ShortcutController, settings: Settings, setStatusItemVisible: @escaping (Bool) -> Void) {
        self.shortcuts = shortcuts
        self.settings = settings
        self.setStatusItemVisible = setStatusItemVisible
        showsStatusItem = settings.showsStatusItem
        refresh()
    }

    /// Picks up changes made elsewhere, such as in System Settings › Login Items.
    func refresh() {
        opensAtLogin = LoginItem.isEnabled
    }

    // MARK: - Shortcuts

    func record(_ combo: KeyCombo, for action: WindowAction) {
        let isTaken = shortcuts.shortcuts.contains { $0.key != action && $0.value == combo }
        if isTaken {
            Alerts.shortcutInUse(combo)
        } else if SystemHotKeys.contains(combo) {
            Alerts.shortcutInUseBySystem(combo)
        } else {
            shortcuts.setShortcut(combo, for: action)
        }
    }

    func restoreDefaults() {
        if Alerts.confirmRestoringDefaults() {
            shortcuts.restoreDefaults()
        }
    }

    // MARK: - Options

    func setOpensAtLogin(_ enabled: Bool) {
        do {
            try LoginItem.setEnabled(enabled)
        } catch {
            NSAlert(error: error).runModal()
        }
        refresh()
    }

    func setShowsStatusItem(_ isShown: Bool) {
        guard isShown != showsStatusItem else { return }
        if !isShown, !settings.suppressesBackgroundAlert {
            let answer = Alerts.confirmRunningInBackground()
            settings.suppressesBackgroundAlert = answer.isConfirmed && answer.isSuppressed
            guard answer.isConfirmed else { return }
        }
        showsStatusItem = isShown
        settings.showsStatusItem = isShown
        setStatusItemVisible(isShown)
    }
}
