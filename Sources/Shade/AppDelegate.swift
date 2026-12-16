import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let settings = Settings.shared
    private let windows = WindowController()
    private let accessibilityPrompt = AccessibilityPrompt()
    private var statusMenu: StatusMenuController?
    private var preferences: PreferencesWindowController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        let shortcuts = ShortcutController(settings: settings) { [windows] in windows.perform($0) }
        let statusMenu = StatusMenuController(
            shortcuts: shortcuts,
            perform: { [windows] in windows.perform($0) },
            showPreferences: { [weak self] in self?.preferences?.show() }
        )
        statusMenu.isVisible = settings.showsStatusItem
        self.statusMenu = statusMenu
        preferences = PreferencesWindowController(model: PreferencesModel(
            shortcuts: shortcuts,
            settings: settings,
            setStatusItemVisible: { statusMenu.isVisible = $0 }
        ))
        NSApp.mainMenu = .shade
        accessibilityPrompt.showIfNeeded()
    }

    /// Opening Shade again is the way back in when it runs without a menu.
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows: Bool) -> Bool {
        preferences?.show()
        accessibilityPrompt.showIfNeeded()
        return false
    }
}

private extension NSMenu {
    /// Never visible, as Shade has no menu bar of its own, but makes ⌘W work in its windows.
    static var shade: NSMenu {
        let windowMenu = NSMenu()
        windowMenu.addItem(
            withTitle: String(localized: "Close"), action: #selector(NSWindow.performClose), keyEquivalent: "w"
        )
        let main = NSMenu()
        for submenu in [NSMenu(), windowMenu] {
            let item = NSMenuItem()
            item.submenu = submenu
            main.addItem(item)
        }
        return main
    }
}
