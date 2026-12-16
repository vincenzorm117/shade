import Carbon.HIToolbox

/// The keyboard shortcuts macOS itself uses, as set in System Settings › Keyboard.
@MainActor
public enum SystemHotKeys {
    /// Whether an enabled system shortcut already uses `combo`.
    public static func contains(_ combo: KeyCombo) -> Bool {
        var list: Unmanaged<CFArray>?
        guard CopySymbolicHotKeys(&list) == noErr,
              let entries = list?.takeRetainedValue() as? [[String: Any]]
        else { return false }
        return entries.contains { matches($0, combo) }
    }

    static func matches(_ entry: [String: Any], _ combo: KeyCombo) -> Bool {
        guard entry[kHISymbolicHotKeyEnabled] as? Bool == true,
              entry[kHISymbolicHotKeyCode] as? Int == Int(combo.keyCode),
              let mask = entry[kHISymbolicHotKeyModifiers] as? Int
        else { return false }
        // Arrows and function keys always carry the Fn flag. On any other key it means that
        // Fn must be held, which no `KeyCombo` can match.
        let requiresFn = mask & fnMask != 0 && !Key.impliesFn(combo.keyCode)
        return !requiresFn && KeyCombo.Modifiers(carbon: mask) == combo.modifiers
    }

    private static let fnMask = 1 << 17

    // MARK: - Pausing

    private static var pauseToken: UnsafeMutableRawPointer?

    /// Turns system shortcuts off so that a shortcut recorder can receive them.
    /// Only has an effect while this app is active. Balance with `resume()`.
    public static func pause() {
        guard pauseToken == nil else { return }
        pauseToken = PushSymbolicHotKeyMode(OptionBits(kHIHotKeyModeAllDisabled))
    }

    public static func resume() {
        guard let token = pauseToken else { return }
        PopSymbolicHotKeyMode(token)
        pauseToken = nil
    }
}

extension Key {
    static func impliesFn(_ code: UInt16) -> Bool {
        functionKeys.contains(code) || [
            kVK_LeftArrow, kVK_RightArrow, kVK_UpArrow, kVK_DownArrow,
            kVK_Home, kVK_End, kVK_PageUp, kVK_PageDown, kVK_ForwardDelete, kVK_Help,
        ].contains(Int(code))
    }
}
