import AppKit
import HotKeyKit
import ShadeCore

/// The menu bar item and its menu.
@MainActor
final class StatusMenuController: NSObject, NSMenuDelegate {
    private let shortcuts: ShortcutController
    private let perform: (WindowAction) -> Void
    private let showPreferences: () -> Void

    private let menu = NSMenu()
    private var actionItems: [WindowAction: NSMenuItem] = [:]
    private let pauseItem = NSMenuItem()
    private let disableForAppItem = NSMenuItem()
    private var statusItem: NSStatusItem?

    init(
        shortcuts: ShortcutController,
        perform: @escaping (WindowAction) -> Void,
        showPreferences: @escaping () -> Void
    ) {
        self.shortcuts = shortcuts
        self.perform = perform
        self.showPreferences = showPreferences
        super.init()
        buildMenu()
    }

    var isVisible: Bool {
        get { statusItem != nil }
        set {
            guard newValue != isVisible else { return }
            if newValue {
                let item = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
                item.button?.image = .shadeStatusItem
                item.button?.toolTip = "Shade \(Bundle.main.shortVersion)"
                item.menu = menu
                statusItem = item
            } else if let statusItem {
                NSStatusBar.system.removeStatusItem(statusItem)
                self.statusItem = nil
            }
        }
    }

    // MARK: - Building

    private func buildMenu() {
        menu.delegate = self
        menu.addItem(item(String(localized: "About Shade"), #selector(showAbout)))
        menu.addItem(.separator())

        let disableItem = NSMenuItem(title: String(localized: "Disable"), action: nil, keyEquivalent: "")
        disableItem.submenu = buildDisableMenu()
        menu.addItem(disableItem)
        menu.addItem(.separator())

        menu.addItem(item(String(localized: "Preferences…"), #selector(openPreferences)))

        for section in WindowAction.Section.allCases {
            menu.addItem(.separator())
            for action in section.actions {
                let item = item(action.localizedTitle, #selector(performAction))
                item.representedObject = action
                // Shortcuts are tied to physical keys, so macOS mustn't remap them.
                item.allowsAutomaticKeyEquivalentLocalization = false
                item.allowsAutomaticKeyEquivalentMirroring = false
                actionItems[action] = item
                menu.addItem(item)
            }
        }
        menu.addItem(.separator())

        let quitItem = NSMenuItem(
            title: String(localized: "Quit Shade"), action: #selector(NSApplication.terminate), keyEquivalent: ""
        )
        quitItem.target = NSApp
        menu.addItem(quitItem)
    }

    private func buildDisableMenu() -> NSMenu {
        let submenu = NSMenu()
        pauseItem.title = String(localized: "for an hour")
        pauseItem.action = #selector(togglePause)
        pauseItem.target = self
        disableForAppItem.action = #selector(toggleDisabledForApp)
        disableForAppItem.target = self
        submenu.items = [pauseItem, disableForAppItem]
        return submenu
    }

    private func item(_ title: String, _ selector: Selector) -> NSMenuItem {
        let item = NSMenuItem(title: title, action: selector, keyEquivalent: "")
        item.target = self
        return item
    }

    // MARK: - NSMenuDelegate

    /// Brings everything up to date right before the menu opens, including key names, which
    /// depend on the current keyboard layout.
    func menuNeedsUpdate(_ menu: NSMenu) {
        for (action, item) in actionItems {
            let combo = shortcuts.shortcuts[action]
            item.keyEquivalent = combo?.menuKeyEquivalent ?? ""
            item.keyEquivalentModifierMask = combo?.modifiers.eventFlags ?? []
        }

        pauseItem.state = shortcuts.isPaused ? .on : .off

        let app = NSWorkspace.shared.frontmostApplication
        disableForAppItem.representedObject = app?.bundleIdentifier
        if let name = app?.localizedName, let id = app?.bundleIdentifier, !shortcuts.exclusions.builtIn.contains(id) {
            disableForAppItem.isHidden = false
            disableForAppItem.title = String(localized: "for \(name)", comment: "Disable shortcuts for the named app")
            disableForAppItem.state = shortcuts.exclusions.disabledByUser.contains(id) ? .on : .off
        } else {
            disableForAppItem.isHidden = true
        }
    }

    // MARK: - Actions

    @objc private func performAction(_ sender: NSMenuItem) {
        guard let action = sender.representedObject as? WindowAction else { return }
        perform(action)
    }

    @objc private func togglePause() {
        shortcuts.togglePause()
    }

    @objc private func toggleDisabledForApp(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String else { return }
        shortcuts.toggleDisabled(appID: id)
    }

    @objc private func openPreferences() {
        showPreferences()
    }

    @objc private func showAbout() {
        NSApp.activate(ignoringOtherApps: true)
        NSApp.orderFrontStandardAboutPanel(nil)
    }
}
