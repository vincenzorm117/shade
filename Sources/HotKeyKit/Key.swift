import AppKit
import Carbon.HIToolbox

/// What is known about individual keys, independent of the keyboard layout.
enum Key {
    static let functionKeys: Set<UInt16> = Set(functionKeyCodes.map(UInt16.init))

    private static let functionKeyCodes = [
        kVK_F1, kVK_F2, kVK_F3, kVK_F4, kVK_F5, kVK_F6, kVK_F7, kVK_F8, kVK_F9, kVK_F10,
        kVK_F11, kVK_F12, kVK_F13, kVK_F14, kVK_F15, kVK_F16, kVK_F17, kVK_F18, kVK_F19, kVK_F20,
    ]

    /// A key that looks the same on every layout.
    struct Special: Sendable {
        let name: String
        let glyph: String
        /// What `NSMenuItem.keyEquivalent` expects for this key.
        let menuEquivalent: String
    }

    static let special: [UInt16: Special] = {
        func character(_ code: Int) -> String { String(UnicodeScalar(UInt16(code)).map(Character.init) ?? " ") }
        var keys: [Int: Special] = [
            kVK_LeftArrow: Special(name: "left", glyph: "←", menuEquivalent: character(NSLeftArrowFunctionKey)),
            kVK_RightArrow: Special(name: "right", glyph: "→", menuEquivalent: character(NSRightArrowFunctionKey)),
            kVK_UpArrow: Special(name: "up", glyph: "↑", menuEquivalent: character(NSUpArrowFunctionKey)),
            kVK_DownArrow: Special(name: "down", glyph: "↓", menuEquivalent: character(NSDownArrowFunctionKey)),
            kVK_Home: Special(name: "home", glyph: "↖", menuEquivalent: character(NSHomeFunctionKey)),
            kVK_End: Special(name: "end", glyph: "↘", menuEquivalent: character(NSEndFunctionKey)),
            kVK_PageUp: Special(name: "pageup", glyph: "⇞", menuEquivalent: character(NSPageUpFunctionKey)),
            kVK_PageDown: Special(name: "pagedown", glyph: "⇟", menuEquivalent: character(NSPageDownFunctionKey)),
            kVK_Help: Special(name: "help", glyph: "Help", menuEquivalent: character(NSHelpFunctionKey)),
            kVK_ForwardDelete: Special(name: "forwarddelete", glyph: "⌦", menuEquivalent: character(NSDeleteFunctionKey)),
            kVK_Delete: Special(name: "delete", glyph: "⌫", menuEquivalent: "\u{8}"),
            kVK_Return: Special(name: "return", glyph: "↩", menuEquivalent: "\r"),
            kVK_Tab: Special(name: "tab", glyph: "⇥", menuEquivalent: "\t"),
            kVK_Space: Special(name: "space", glyph: "Space", menuEquivalent: " "),
            kVK_Escape: Special(name: "escape", glyph: "⎋", menuEquivalent: "\u{1b}"),
            kVK_ANSI_KeypadEnter: Special(name: "keypadenter", glyph: "⌤", menuEquivalent: "\u{3}"),
            kVK_ANSI_KeypadClear: Special(name: "keypadclear", glyph: "⌧", menuEquivalent: character(NSClearLineFunctionKey)),
        ]
        let keypad = [
            (kVK_ANSI_KeypadDecimal, "decimal", "."), (kVK_ANSI_KeypadMultiply, "multiply", "*"),
            (kVK_ANSI_KeypadPlus, "plus", "+"), (kVK_ANSI_KeypadDivide, "divide", "/"),
            (kVK_ANSI_KeypadMinus, "minus", "-"), (kVK_ANSI_KeypadEquals, "equals", "="),
            (kVK_ANSI_Keypad0, "0", "0"), (kVK_ANSI_Keypad1, "1", "1"), (kVK_ANSI_Keypad2, "2", "2"),
            (kVK_ANSI_Keypad3, "3", "3"), (kVK_ANSI_Keypad4, "4", "4"), (kVK_ANSI_Keypad5, "5", "5"),
            (kVK_ANSI_Keypad6, "6", "6"), (kVK_ANSI_Keypad7, "7", "7"), (kVK_ANSI_Keypad8, "8", "8"),
            (kVK_ANSI_Keypad9, "9", "9"),
        ]
        for (code, name, symbol) in keypad {
            keys[code] = Special(name: "keypad" + name, glyph: symbol, menuEquivalent: symbol)
        }
        for (index, code) in functionKeyCodes.enumerated() {
            keys[code] = Special(
                name: "f\(index + 1)", glyph: "F\(index + 1)", menuEquivalent: character(NSF1FunctionKey + index)
            )
        }
        return Dictionary(uniqueKeysWithValues: keys.map { (UInt16($0), $1) })
    }()

    /// Names of the remaining keys, after their position on a US keyboard.
    private static let ansiNames: [UInt16: String] = {
        let keys: [(Int, String)] = [
            (kVK_ANSI_A, "a"), (kVK_ANSI_B, "b"), (kVK_ANSI_C, "c"), (kVK_ANSI_D, "d"), (kVK_ANSI_E, "e"),
            (kVK_ANSI_F, "f"), (kVK_ANSI_G, "g"), (kVK_ANSI_H, "h"), (kVK_ANSI_I, "i"), (kVK_ANSI_J, "j"),
            (kVK_ANSI_K, "k"), (kVK_ANSI_L, "l"), (kVK_ANSI_M, "m"), (kVK_ANSI_N, "n"), (kVK_ANSI_O, "o"),
            (kVK_ANSI_P, "p"), (kVK_ANSI_Q, "q"), (kVK_ANSI_R, "r"), (kVK_ANSI_S, "s"), (kVK_ANSI_T, "t"),
            (kVK_ANSI_U, "u"), (kVK_ANSI_V, "v"), (kVK_ANSI_W, "w"), (kVK_ANSI_X, "x"), (kVK_ANSI_Y, "y"),
            (kVK_ANSI_Z, "z"),
            (kVK_ANSI_0, "0"), (kVK_ANSI_1, "1"), (kVK_ANSI_2, "2"), (kVK_ANSI_3, "3"), (kVK_ANSI_4, "4"),
            (kVK_ANSI_5, "5"), (kVK_ANSI_6, "6"), (kVK_ANSI_7, "7"), (kVK_ANSI_8, "8"), (kVK_ANSI_9, "9"),
            (kVK_ANSI_Equal, "="), (kVK_ANSI_Minus, "-"), (kVK_ANSI_LeftBracket, "["),
            (kVK_ANSI_RightBracket, "]"), (kVK_ANSI_Quote, "'"), (kVK_ANSI_Semicolon, ";"),
            (kVK_ANSI_Backslash, "\\"), (kVK_ANSI_Comma, ","), (kVK_ANSI_Slash, "/"),
            (kVK_ANSI_Period, "."), (kVK_ANSI_Grave, "`"),
        ]
        return Dictionary(uniqueKeysWithValues: keys.map { (UInt16($0), $1) })
    }()

    private static let codesByName: [String: UInt16] = {
        let names = special.mapValues(\.name).merging(ansiNames) { name, _ in name }
        return Dictionary(uniqueKeysWithValues: names.map { ($1, $0) })
    }()

    /// Keys without a name, such as those found only on ISO and JIS keyboards, are written by number.
    private static let numberPrefix = "key#"

    static func name(of code: UInt16) -> String {
        special[code]?.name ?? ansiNames[code] ?? "\(numberPrefix)\(code)"
    }

    static func code(named name: String) -> UInt16? {
        if let code = codesByName[name] { return code }
        guard name.hasPrefix(numberPrefix) else { return nil }
        return UInt16(name.dropFirst(numberPrefix.count))
    }
}
