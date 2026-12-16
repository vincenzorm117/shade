import Foundation

/// Shade's preferences, stored in the app's own defaults domain.
/// Keyboard shortcuts are kept separately, in a `ShortcutStore`.
@MainActor
struct Settings {
    static let shared = Settings()

    private enum Key {
        static let showsStatusItem = "StatusItemEnabled"
        static let suppressesBackgroundAlert = "BackgroundAlertSuppressed"
        static let excludedApps = "ExcludedApplications"
        static let disabledApps = "DisabledApplications"
    }

    private let defaults = UserDefaults.standard

    init() {
        defaults.register(defaults: [
            Key.showsStatusItem: true,
            Key.suppressesBackgroundAlert: false,
            Key.excludedApps: ["com.adobe.Photoshop", "com.valvesoftware.steam"],
            Key.disabledApps: [String](),
        ])
    }

    var showsStatusItem: Bool {
        get { defaults.bool(forKey: Key.showsStatusItem) }
        nonmutating set { defaults.set(newValue, forKey: Key.showsStatusItem) }
    }

    /// Whether the user chose not to be warned again about running without a menu.
    var suppressesBackgroundAlert: Bool {
        get { defaults.bool(forKey: Key.suppressesBackgroundAlert) }
        nonmutating set { defaults.set(newValue, forKey: Key.suppressesBackgroundAlert) }
    }

    /// Bundle IDs of apps that need the keyboard for themselves. Has no UI; change it with
    /// `defaults write`.
    var excludedApps: [String] {
        defaults.stringArray(forKey: Key.excludedApps) ?? []
    }

    /// Bundle IDs of the apps the user disabled shortcuts for.
    var disabledApps: [String] {
        get { defaults.stringArray(forKey: Key.disabledApps) ?? [] }
        nonmutating set { defaults.set(newValue, forKey: Key.disabledApps) }
    }
}
