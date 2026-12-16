import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let settings = Settings.shared
    private let windows = WindowController()
    private var shortcuts: ShortcutController?
    private var statusMenu: StatusMenuController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let shortcuts = ShortcutController(settings: settings) { [windows] in windows.perform($0) }
        let statusMenu = StatusMenuController(
            shortcuts: shortcuts,
            perform: { [windows] in windows.perform($0) },
            showPreferences: { [weak self] in self?.showPreferences() }
        )
        statusMenu.isVisible = settings.showsStatusItem
        self.shortcuts = shortcuts
        self.statusMenu = statusMenu
    }

    /// Opening Shade again is the way back in when it runs without a menu.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        showPreferences()
        return false
    }

    private func showPreferences() {}
}
