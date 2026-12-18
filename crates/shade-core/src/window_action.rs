/// Everything Shade can do to a window.
///
/// This enum is the single source of truth for the status menu, the preferences
/// window, the default shortcuts and the shortcuts file. [`WindowAction::ALL`] is in menu
/// order, and raw values are persisted, so they must stay stable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowAction {
    Center,
    Fullscreen,
    LeftHalf,
    RightHalf,
    TopHalf,
    BottomHalf,
    UpperLeft,
    LowerLeft,
    UpperRight,
    LowerRight,
    NextDisplay,
    PreviousDisplay,
    NextThird,
    PreviousThird,
    Larger,
    Smaller,
    Undo,
    Redo,
}

impl WindowAction {
    pub const ALL: [WindowAction; 18] = [
        Self::Center,
        Self::Fullscreen,
        Self::LeftHalf,
        Self::RightHalf,
        Self::TopHalf,
        Self::BottomHalf,
        Self::UpperLeft,
        Self::LowerLeft,
        Self::UpperRight,
        Self::LowerRight,
        Self::NextDisplay,
        Self::PreviousDisplay,
        Self::NextThird,
        Self::PreviousThird,
        Self::Larger,
        Self::Smaller,
        Self::Undo,
        Self::Redo,
    ];

    /// The name the action is saved under.
    pub fn raw_value(self) -> &'static str {
        match self {
            Self::Center => "MoveToCenter",
            Self::Fullscreen => "MoveToFullscreen",
            Self::LeftHalf => "MoveToLeftHalf",
            Self::RightHalf => "MoveToRightHalf",
            Self::TopHalf => "MoveToTopHalf",
            Self::BottomHalf => "MoveToBottomHalf",
            Self::UpperLeft => "MoveToUpperLeft",
            Self::LowerLeft => "MoveToLowerLeft",
            Self::UpperRight => "MoveToUpperRight",
            Self::LowerRight => "MoveToLowerRight",
            Self::NextDisplay => "MoveToNextDisplay",
            Self::PreviousDisplay => "MoveToPreviousDisplay",
            Self::NextThird => "MoveToNextThird",
            Self::PreviousThird => "MoveToPreviousThird",
            Self::Larger => "MakeLarger",
            Self::Smaller => "MakeSmaller",
            Self::Undo => "UndoLastMove",
            Self::Redo => "RedoLastMove",
        }
    }

    pub fn from_raw_value(raw_value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.raw_value() == raw_value)
    }

    pub fn section(self) -> Section {
        match self {
            Self::Center | Self::Fullscreen => Section::Placement,
            Self::LeftHalf | Self::RightHalf | Self::TopHalf | Self::BottomHalf => Section::Halves,
            Self::UpperLeft | Self::LowerLeft | Self::UpperRight | Self::LowerRight => Section::Corners,
            Self::NextDisplay | Self::PreviousDisplay => Section::Displays,
            Self::NextThird | Self::PreviousThird => Section::Thirds,
            Self::Larger | Self::Smaller => Section::Size,
            Self::Undo | Self::Redo => Section::History,
        }
    }

    /// English title, which doubles as the localization key.
    pub fn title(self) -> &'static str {
        match self {
            Self::Center => "Center",
            Self::Fullscreen => "Fullscreen",
            Self::LeftHalf => "Left Half",
            Self::RightHalf => "Right Half",
            Self::TopHalf => "Top Half",
            Self::BottomHalf => "Bottom Half",
            Self::UpperLeft => "Upper Left",
            Self::LowerLeft => "Lower Left",
            Self::UpperRight => "Upper Right",
            Self::LowerRight => "Lower Right",
            Self::NextDisplay => "Next Display",
            Self::PreviousDisplay => "Previous Display",
            Self::NextThird => "Next Third",
            Self::PreviousThird => "Previous Third",
            Self::Larger => "Make Larger",
            Self::Smaller => "Make Smaller",
            Self::Undo => "Undo",
            Self::Redo => "Redo",
        }
    }

    /// Default shortcut in textual form, e.g. `alt+cmd+left`.
    pub fn default_shortcut(self) -> &'static str {
        match self {
            Self::Center => "alt+cmd+c",
            Self::Fullscreen => "alt+cmd+f",
            Self::LeftHalf => "alt+cmd+left",
            Self::RightHalf => "alt+cmd+right",
            Self::TopHalf => "alt+cmd+up",
            Self::BottomHalf => "alt+cmd+down",
            Self::UpperLeft => "ctrl+cmd+left",
            Self::LowerLeft => "ctrl+shift+cmd+left",
            Self::UpperRight => "ctrl+cmd+right",
            Self::LowerRight => "ctrl+shift+cmd+right",
            Self::NextDisplay => "ctrl+alt+cmd+right",
            Self::PreviousDisplay => "ctrl+alt+cmd+left",
            Self::NextThird => "ctrl+alt+right",
            Self::PreviousThird => "ctrl+alt+left",
            Self::Larger => "ctrl+alt+shift+right",
            Self::Smaller => "ctrl+alt+shift+left",
            Self::Undo => "alt+cmd+z",
            Self::Redo => "alt+shift+cmd+z",
        }
    }
}

/// Groups of related actions, separated from each other in menus and preferences.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Section {
    Placement,
    Halves,
    Corners,
    Displays,
    Thirds,
    Size,
    History,
}

impl Section {
    pub const ALL: [Section; 7] =
        [Self::Placement, Self::Halves, Self::Corners, Self::Displays, Self::Thirds, Self::Size, Self::History];

    pub fn actions(self) -> Vec<WindowAction> {
        WindowAction::ALL.into_iter().filter(|action| action.section() == self).collect()
    }
}
