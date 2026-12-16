import AppKit
import Carbon.HIToolbox
import Testing
@testable import HotKeyKit

@Suite struct KeyComboTests {
    @Test(arguments: [
        ("alt+cmd+left", kVK_LeftArrow, [.option, .command]),
        ("ctrl+alt+shift+cmd+z", kVK_ANSI_Z, [.control, .option, .shift, .command]),
        ("f5", kVK_F5, []),
        ("cmd+=", kVK_ANSI_Equal, [.command]),
        ("ctrl+keypadplus", kVK_ANSI_KeypadPlus, [.control]),
        ("ctrl+key#10", kVK_ISO_Section, [.control]),
    ] as [(String, Int, KeyCombo.Modifiers)])
    func textRoundTrips(text: String, keyCode: Int, modifiers: KeyCombo.Modifiers) throws {
        let combo = try #require(KeyCombo(text))
        #expect(combo == KeyCombo(keyCode: UInt16(keyCode), modifiers: modifiers))
        #expect(combo.description == text)
    }

    @Test func everyKeyCodeRoundTrips() {
        for code in UInt16(0)...127 {
            let combo = KeyCombo(keyCode: code, modifiers: .command)
            #expect(KeyCombo(combo.description) == combo)
        }
    }

    @Test func parsingAcceptsAliasesCaseAndSpaces() {
        #expect(KeyCombo(" Command + OPTION + Left ") == KeyCombo("alt+cmd+left"))
        #expect(KeyCombo("control+c") == KeyCombo("ctrl+c"))
    }

    @Test(arguments: ["", "cmd+", "cmd+nope", "hyper+c", "+", "key#70000"])
    func parsingRejectsNonsense(text: String) {
        #expect(KeyCombo(text) == nil)
    }

    @Test func modifiersConvertBetweenSystems() {
        let all: KeyCombo.Modifiers = [.control, .option, .shift, .command]
        #expect(all.eventFlags == [.control, .option, .shift, .command])
        #expect(all.carbon == UInt32(controlKey | optionKey | shiftKey | cmdKey))
        #expect(KeyCombo.Modifiers(carbon: controlKey | cmdKey) == [.control, .command])
        #expect(KeyCombo.Modifiers([.command, .capsLock, .function, .numericPad]) == .command)
    }

    @Test func shortcutsNeedAModifierOrAFunctionKey() throws {
        #expect(try #require(KeyCombo("cmd+c")).isUsableAsShortcut)
        #expect(try #require(KeyCombo("f12")).isUsableAsShortcut)
        #expect(try !#require(KeyCombo("c")).isUsableAsShortcut)
        #expect(try !#require(KeyCombo("left")).isUsableAsShortcut)
    }

    @MainActor
    @Test func displaysGlyphsInMacOrder() throws {
        #expect(try #require(KeyCombo("cmd+shift+alt+ctrl+left")).displayString == "⌃⌥⇧⌘←")
        #expect(try #require(KeyCombo("f1")).displayString == "F1")
        #expect(try #require(KeyCombo("alt+cmd+left")).menuKeyEquivalent == "\u{F702}")
        #expect(try #require(KeyCombo("f3")).menuKeyEquivalent == "\u{F706}")
    }

    @Test func codesAsItsText() throws {
        let combo = try #require(KeyCombo("ctrl+alt+right"))
        let data = try JSONEncoder().encode([combo])
        #expect(String(decoding: data, as: UTF8.self) == #"["ctrl+alt+right"]"#)
        #expect(try JSONDecoder().decode([KeyCombo].self, from: data) == [combo])
        #expect(throws: DecodingError.self) { try JSONDecoder().decode([KeyCombo].self, from: Data(#"["x+y"]"#.utf8)) }
    }
}
