import AppKit

extension ScreenInfo {
    @MainActor
    public init(_ screen: NSScreen) {
        self.init(frame: screen.frame, visibleFrame: screen.visibleFrame)
    }
}

extension ScreenGeometry {
    /// The displays connected right now.
    @MainActor
    public static var current: ScreenGeometry {
        ScreenGeometry(screens: NSScreen.screens.map(ScreenInfo.init))
    }
}
