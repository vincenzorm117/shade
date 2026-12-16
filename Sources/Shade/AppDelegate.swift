import AppKit

@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate {
    private let windows = WindowController()
    private var shortcuts: ShortcutController?

    func applicationDidFinishLaunching(_ notification: Notification) {
        shortcuts = ShortcutController(settings: .shared) { [windows] in windows.perform($0) }
    }
}
