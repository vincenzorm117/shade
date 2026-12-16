import Carbon.HIToolbox
import Testing
@testable import HotKeyKit

@MainActor
@Suite(.serialized) struct HotKeyTests {
    private func press(number: UInt32, signature: OSType = 0x484B_4954) -> OSStatus {
        var event: EventRef?
        CreateEvent(nil, OSType(kEventClassKeyboard), UInt32(kEventHotKeyPressed), 0, 0, &event)
        var id = EventHotKeyID(signature: signature, id: number)
        SetEventParameter(
            event, EventParamName(kEventParamDirectObject), EventParamType(typeEventHotKeyID),
            MemoryLayout<EventHotKeyID>.size, &id
        )
        return SendEventToEventTarget(event, GetEventDispatcherTarget())
    }

    /// Sends every plausible hotkey number, as real numbers are private.
    private func pressAll() {
        for number in UInt32(1)...50 { _ = press(number: number) }
    }

    @Test func pressesReachTheHandlerUnlessSuspendedOrCleared() {
        var pressed: [String] = []
        let center = HotKeyCenter<String> { pressed.append($0) }
        center["a"] = KeyCombo("ctrl+alt+shift+cmd+f18")
        center["b"] = KeyCombo("ctrl+alt+shift+cmd+f19")
        pressAll()
        #expect(pressed.sorted() == ["a", "b"])

        pressed = []
        center.isSuspended = true
        center["c"] = KeyCombo("ctrl+alt+shift+cmd+f17")
        pressAll()
        #expect(pressed.isEmpty)

        center.isSuspended = false
        center["a"] = nil
        pressAll()
        #expect(pressed.sorted() == ["b", "c"])
        #expect(center.id(using: KeyCombo("ctrl+alt+shift+cmd+f19")!) == "b")
        #expect(center.id(using: KeyCombo("ctrl+alt+shift+cmd+f18")!) == nil)
    }

    @Test func systemShortcutsMatchOnlyWhenEnabledAndEqual() throws {
        func entry(_ code: Int, _ mask: Int, enabled: Bool = true) -> [String: Any] {
            [kHISymbolicHotKeyCode: code, kHISymbolicHotKeyModifiers: mask, kHISymbolicHotKeyEnabled: enabled]
        }
        let left = try #require(KeyCombo("ctrl+left"))
        #expect(SystemHotKeys.matches(entry(kVK_LeftArrow, controlKey | 1 << 17), left))
        #expect(!SystemHotKeys.matches(entry(kVK_LeftArrow, controlKey | 1 << 17, enabled: false), left))
        #expect(!SystemHotKeys.matches(entry(kVK_LeftArrow, cmdKey), left))
        let letter = try #require(KeyCombo("ctrl+f"))
        #expect(SystemHotKeys.matches(entry(kVK_ANSI_F, controlKey), letter))
        #expect(!SystemHotKeys.matches(entry(kVK_ANSI_F, controlKey | 1 << 17), letter))
    }
}
