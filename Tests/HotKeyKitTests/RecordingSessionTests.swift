import AppKit
import Carbon.HIToolbox
import Testing
@testable import HotKeyKit

@MainActor
@Suite(.serialized) struct RecordingSessionTests {
    private func key(_ code: Int, _ flags: NSEvent.ModifierFlags = [], type: NSEvent.EventType = .keyDown) -> NSEvent {
        NSEvent.keyEvent(
            with: type, location: .zero, modifierFlags: flags, timestamp: 0, windowNumber: 0, context: nil,
            characters: "", charactersIgnoringModifiers: "", isARepeat: false, keyCode: UInt16(code)
        )!
    }

    private func click() -> NSEvent {
        NSEvent.mouseEvent(
            with: .leftMouseDown, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0, context: nil,
            eventNumber: 0, clickCount: 1, pressure: 1
        )!
    }

    @Test func usableCombosAreRecordedOnceAndEndTheSession() {
        let session = RecordingSession()
        var recorded: [KeyCombo] = []
        session.start { recorded.append($0) }
        #expect(session.isRecording)
        #expect(!session.handle(key(kVK_Command, .command, type: .flagsChanged)))
        #expect(session.heldModifiers == .command)
        #expect(session.handle(key(kVK_LeftArrow, [.command, .option, .function, .numericPad])))
        #expect(recorded == [KeyCombo("alt+cmd+left")])
        #expect(!session.isRecording)
        #expect(session.heldModifiers.isEmpty)
    }

    @Test func plainKeysAreSwallowedButNotRecorded() {
        let session = RecordingSession()
        session.start { _ in Issue.record("recorded a plain key") }
        #expect(session.handle(key(kVK_ANSI_A)))
        #expect(session.isRecording)
        session.stop()
    }

    @Test func escapeCancelsButCanBePartOfACombo() {
        let session = RecordingSession()
        var recorded: [KeyCombo] = []
        session.start { recorded.append($0) }
        #expect(session.handle(key(kVK_Escape)))
        #expect(!session.isRecording)
        #expect(recorded.isEmpty)
        session.start { recorded.append($0) }
        _ = session.handle(key(kVK_Escape, .control))
        #expect(recorded == [KeyCombo("ctrl+escape")])
    }

    @Test func onlyClicksOutsideEndTheSession() {
        let session = RecordingSession()
        session.start { _ in }
        session.isPointerInside = true
        #expect(!session.handle(click()))
        #expect(session.isRecording)
        session.isPointerInside = false
        #expect(!session.handle(click()))
        #expect(!session.isRecording)
    }
}
