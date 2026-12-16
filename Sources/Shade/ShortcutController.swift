import AppKit
import HotKeyKit
import OSLog
import Observation
import ShadeCore

/// Owns the keyboard shortcuts: which are assigned, where they are saved and when they are active.
@MainActor
@Observable
final class ShortcutController {
    static let defaultShortcuts: [WindowAction: KeyCombo] = Dictionary(
        uniqueKeysWithValues: WindowAction.allCases.compactMap { action in
            KeyCombo(action.defaultShortcut).map { (action, $0) }
        }
    )

    private(set) var shortcuts: [WindowAction: KeyCombo] = [:]
    /// Whether the user turned shortcuts off for an hour.
    private(set) var isPaused = false

    @ObservationIgnored private(set) var exclusions: AppExclusions
    @ObservationIgnored private let hotKeys: HotKeyCenter<WindowAction>
    @ObservationIgnored private let store: ShortcutStore<WindowAction>
    @ObservationIgnored private let settings: Settings
    @ObservationIgnored private var pauseTimer: Timer?
    @ObservationIgnored private var activeAppID: String?

    private static let pauseDuration: TimeInterval = 60 * 60
    private static let log = Logger(subsystem: Bundle.main.bundleIdentifier ?? "Shade", category: "Shortcuts")

    init(settings: Settings, perform: @escaping (WindowAction) -> Void) {
        self.settings = settings
        hotKeys = HotKeyCenter(onPress: perform)
        store = ShortcutStore(url: URL.applicationSupportDirectory.appending(path: "Shade/Shortcuts.json"))
        // Shade's own windows need the keyboard for recording shortcuts.
        exclusions = AppExclusions(
            builtIn: settings.excludedApps + [Bundle.main.bundleIdentifier].compactMap(\.self),
            disabledByUser: settings.disabledApps
        )

        activeAppID = NSWorkspace.shared.frontmostApplication?.bundleIdentifier
        updateSuspension()
        do {
            apply(try store.load(defaults: Self.defaultShortcuts))
        } catch {
            Self.log.error("Can't read \(self.store.url.path, privacy: .public), using the defaults: \(error)")
            apply(Self.defaultShortcuts)
        }
        NSWorkspace.shared.notificationCenter.addObserver(
            self, selector: #selector(appDidActivate), name: NSWorkspace.didActivateApplicationNotification, object: nil
        )
    }

    // MARK: - Assigning

    func setShortcut(_ combo: KeyCombo?, for action: WindowAction) {
        var updated = shortcuts
        updated[action] = combo
        apply(updated)
        save()
    }

    func restoreDefaults() {
        apply(Self.defaultShortcuts)
        save()
    }

    private func apply(_ updated: [WindowAction: KeyCombo]) {
        shortcuts = updated
        // Clear first, so that a combo moving between actions is never registered twice.
        for action in WindowAction.allCases where hotKeys[action] != updated[action] { hotKeys[action] = nil }
        for action in WindowAction.allCases { hotKeys[action] = updated[action] }
    }

    private func save() {
        do {
            try store.save(shortcuts, ids: WindowAction.allCases)
        } catch {
            Self.log.error("Can't save shortcuts: \(error)")
        }
    }

    // MARK: - Turning off

    func togglePause() {
        pauseTimer?.invalidate()
        pauseTimer = nil
        isPaused.toggle()
        if isPaused {
            pauseTimer = Timer.scheduledTimer(
                timeInterval: Self.pauseDuration, target: self, selector: #selector(pauseDidEnd), userInfo: nil, repeats: false
            )
        }
        updateSuspension()
    }

    @objc private func pauseDidEnd() {
        if isPaused { togglePause() }
    }

    func toggleDisabled(appID: String) {
        exclusions.toggleDisabled(appID)
        settings.disabledApps = exclusions.disabledByUser.sorted()
        updateSuspension()
    }

    @objc private func appDidActivate(_ notification: Notification) {
        let app = notification.userInfo?[NSWorkspace.applicationUserInfoKey] as? NSRunningApplication
        activeAppID = app?.bundleIdentifier
        updateSuspension()
    }

    private func updateSuspension() {
        hotKeys.isSuspended = isPaused || !exclusions.allowsShortcuts(in: activeAppID)
    }
}
