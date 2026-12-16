/// Everything Shade can do to a window.
///
/// This enum is the single source of truth for the status menu, the preferences
/// window, the default shortcuts and the shortcuts file. `allCases` is in menu order,
/// and raw values are persisted, so they must stay stable.
public enum WindowAction: String, CaseIterable, Codable, Sendable {
    case center = "MoveToCenter"
    case fullscreen = "MoveToFullscreen"
    case leftHalf = "MoveToLeftHalf"
    case rightHalf = "MoveToRightHalf"
    case topHalf = "MoveToTopHalf"
    case bottomHalf = "MoveToBottomHalf"
    case upperLeft = "MoveToUpperLeft"
    case lowerLeft = "MoveToLowerLeft"
    case upperRight = "MoveToUpperRight"
    case lowerRight = "MoveToLowerRight"
    case nextDisplay = "MoveToNextDisplay"
    case previousDisplay = "MoveToPreviousDisplay"
    case nextThird = "MoveToNextThird"
    case previousThird = "MoveToPreviousThird"
    case larger = "MakeLarger"
    case smaller = "MakeSmaller"
    case undo = "UndoLastMove"
    case redo = "RedoLastMove"
}

extension WindowAction {
    /// Groups of related actions, separated from each other in menus and preferences.
    public enum Section: CaseIterable, Sendable {
        case placement, halves, corners, displays, thirds, size, history

        public var actions: [WindowAction] {
            WindowAction.allCases.filter { $0.section == self }
        }
    }

    public var section: Section {
        switch self {
        case .center, .fullscreen: .placement
        case .leftHalf, .rightHalf, .topHalf, .bottomHalf: .halves
        case .upperLeft, .lowerLeft, .upperRight, .lowerRight: .corners
        case .nextDisplay, .previousDisplay: .displays
        case .nextThird, .previousThird: .thirds
        case .larger, .smaller: .size
        case .undo, .redo: .history
        }
    }

    /// English title, which doubles as the localization key.
    public var title: String {
        switch self {
        case .center: "Center"
        case .fullscreen: "Fullscreen"
        case .leftHalf: "Left Half"
        case .rightHalf: "Right Half"
        case .topHalf: "Top Half"
        case .bottomHalf: "Bottom Half"
        case .upperLeft: "Upper Left"
        case .lowerLeft: "Lower Left"
        case .upperRight: "Upper Right"
        case .lowerRight: "Lower Right"
        case .nextDisplay: "Next Display"
        case .previousDisplay: "Previous Display"
        case .nextThird: "Next Third"
        case .previousThird: "Previous Third"
        case .larger: "Make Larger"
        case .smaller: "Make Smaller"
        case .undo: "Undo"
        case .redo: "Redo"
        }
    }

    /// Default shortcut in textual form, e.g. `alt+cmd+left`.
    public var defaultShortcut: String {
        switch self {
        case .center: "alt+cmd+c"
        case .fullscreen: "alt+cmd+f"
        case .leftHalf: "alt+cmd+left"
        case .rightHalf: "alt+cmd+right"
        case .topHalf: "alt+cmd+up"
        case .bottomHalf: "alt+cmd+down"
        case .upperLeft: "ctrl+cmd+left"
        case .lowerLeft: "ctrl+shift+cmd+left"
        case .upperRight: "ctrl+cmd+right"
        case .lowerRight: "ctrl+shift+cmd+right"
        case .nextDisplay: "ctrl+alt+cmd+right"
        case .previousDisplay: "ctrl+alt+cmd+left"
        case .nextThird: "ctrl+alt+right"
        case .previousThird: "ctrl+alt+left"
        case .larger: "ctrl+alt+shift+right"
        case .smaller: "ctrl+alt+shift+left"
        case .undo: "alt+cmd+z"
        case .redo: "alt+shift+cmd+z"
        }
    }
}
