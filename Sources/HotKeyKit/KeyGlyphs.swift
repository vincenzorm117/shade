import AppKit
import Carbon.HIToolbox

extension KeyCombo {
    /// For display, e.g. `⌥⌘←`. Letters follow the current keyboard layout.
    @MainActor
    public var displayString: String { modifiers.glyphs + keyGlyph }

    @MainActor
    private var keyGlyph: String {
        Key.special[keyCode]?.glyph ?? KeyboardLayout.character(for: keyCode)?.uppercased() ?? "?"
    }

    /// The value for `NSMenuItem.keyEquivalent`. Pair it with `modifiers.eventFlags`.
    @MainActor
    public var menuKeyEquivalent: String {
        Key.special[keyCode]?.menuEquivalent ?? KeyboardLayout.character(for: keyCode)?.lowercased() ?? ""
    }
}

/// Text Input Sources may only be used on the main thread.
@MainActor
enum KeyboardLayout {
    /// The character a key types without modifiers, or `nil` if it types none.
    static func character(for keyCode: UInt16) -> String? {
        let sources = [TISCopyCurrentKeyboardLayoutInputSource, TISCopyCurrentASCIICapableKeyboardLayoutInputSource]
        for copySource in sources {
            guard let source = copySource()?.takeRetainedValue(),
                  let property = TISGetInputSourceProperty(source, kTISPropertyUnicodeKeyLayoutData)
            else { continue }
            let data = Unmanaged<CFData>.fromOpaque(property).takeUnretainedValue() as Data
            return translate(keyCode, layout: data)
        }
        return nil
    }

    private static func translate(_ keyCode: UInt16, layout: Data) -> String? {
        var deadKeyState: UInt32 = 0
        var length = 0
        var characters = [UniChar](repeating: 0, count: 4)
        let status = layout.withUnsafeBytes { buffer -> OSStatus in
            guard let layout = buffer.bindMemory(to: UCKeyboardLayout.self).baseAddress else {
                return OSStatus(paramErr)
            }
            return UCKeyTranslate(
                layout, keyCode, UInt16(kUCKeyActionDisplay), 0, UInt32(LMGetKbdType()),
                OptionBits(kUCKeyTranslateNoDeadKeysMask), &deadKeyState, characters.count, &length, &characters
            )
        }
        guard status == noErr, length > 0 else { return nil }
        let text = String(utf16CodeUnits: characters, count: length).trimmingCharacters(in: .controlCharacters)
        return text.isEmpty ? nil : text
    }
}
