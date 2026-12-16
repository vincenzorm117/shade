import AppKit
import ShadeCore
import WindowKit

/// Performs window actions on the frontmost app's focused window.
@MainActor
final class WindowController {
    private struct Placement {
        let window: AXWindow
        /// In Accessibility coordinates.
        let frame: CGRect
    }

    /// One history per app, by bundle ID.
    private var histories: [String: UndoHistory<Placement>] = [:]

    /// Beeps if there is nothing to do or the window can't be moved.
    func perform(_ action: WindowAction) {
        guard let app = NSWorkspace.shared.frontmostApplication else { return NSSound.beep() }
        let appID = app.bundleIdentifier ?? "pid \(app.processIdentifier)"
        let isDone = switch action {
        case .undo: restore(histories[appID]?.undo())
        case .redo: restore(histories[appID]?.redo())
        default: move(app, appID: appID, action: action)
        }
        if !isDone { NSSound.beep() }
    }

    private func move(_ app: NSRunningApplication, appID: String, action: WindowAction) -> Bool {
        guard let window = AXWindow(focusedIn: app), !window.isSheet, !window.isSystemDialog,
              let frame = window.frame
        else { return false }

        let geometry = ScreenGeometry.current
        let current = geometry.flipped(frame)
        guard let source = geometry.screen(containing: current) ?? NSScreen.main.map(ScreenInfo.init),
              let destination = destination(of: action, from: source, in: geometry),
              let target = LayoutEngine.frame(for: action, window: current, screen: destination.visibleFrame),
              target != current
        else { return false }

        var history = histories[appID] ?? UndoHistory()
        if history.isEmpty {
            history.record(Placement(window: window, frame: frame))
        }
        let placement = Placement(window: window, frame: geometry.flipped(target))
        history.record(placement)
        histories[appID] = history

        WindowMover.move(window, to: placement.frame, within: geometry.flipped(destination.visibleFrame))
        return true
    }

    private func destination(of action: WindowAction, from source: ScreenInfo, in geometry: ScreenGeometry) -> ScreenInfo? {
        switch action {
        case .nextDisplay: geometry.screen(1, after: source)
        case .previousDisplay: geometry.screen(-1, after: source)
        default: source
        }
    }

    private func restore(_ placement: Placement?) -> Bool {
        guard let placement, placement.window.frame != nil else { return false }
        let geometry = ScreenGeometry.current
        // The screen the window goes back to, which needn't be the one it is on now.
        guard let screen = geometry.screen(containing: geometry.flipped(placement.frame))
            ?? NSScreen.main.map(ScreenInfo.init)
        else { return false }
        WindowMover.move(placement.window, to: placement.frame, within: geometry.flipped(screen.visibleFrame))
        return true
    }
}
