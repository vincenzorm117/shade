import Foundation
import Testing
@testable import HotKeyKit

@Suite struct ShortcutStoreTests {
    enum Action: String, CaseIterable { case open, save, quit }

    let defaults: [Action: KeyCombo] = [.open: KeyCombo("cmd+o")!, .save: KeyCombo("cmd+s")!, .quit: KeyCombo("cmd+q")!]
    let store = ShortcutStore<Action>(
        url: FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString)/Shortcuts.json")
    )

    private func write(_ text: String) throws {
        try FileManager.default.createDirectory(at: store.url.deletingLastPathComponent(), withIntermediateDirectories: true)
        try Data(text.utf8).write(to: store.url)
    }

    @Test func defaultsApplyWithoutAFile() throws {
        #expect(try store.load(defaults: defaults) == defaults)
    }

    @Test func savedChoicesIncludingClearedOnesRoundTrip() throws {
        let shortcuts: [Action: KeyCombo] = [.open: KeyCombo("ctrl+alt+left")!, .quit: KeyCombo("f5")!]
        try store.save(shortcuts, ids: Action.allCases)
        #expect(try store.load(defaults: defaults) == shortcuts)
        #expect(try String(contentsOf: store.url, encoding: .utf8).contains(#""save" : null"#))
    }

    @Test func unknownInvalidAndMissingEntriesFallBack() throws {
        try write(#"{ "open": "nonsense", "save": "cmd+d", "launch": "cmd+l" }"#)
        var expected = defaults
        expected[.save] = KeyCombo("cmd+d")
        #expect(try store.load(defaults: defaults) == expected)
    }

    @Test func brokenFilesAreReported() throws {
        try write("{ not json")
        #expect(throws: (any Error).self) { try store.load(defaults: defaults) }
    }

    @Test func savingKeepsSymlinks() throws {
        let real = FileManager.default.temporaryDirectory.appending(path: "\(UUID().uuidString).json")
        try write("{}")
        try Data("{}".utf8).write(to: real)
        try FileManager.default.removeItem(at: store.url)
        try FileManager.default.createSymbolicLink(at: store.url, withDestinationURL: real)
        try store.save(defaults, ids: Action.allCases)
        #expect(try ShortcutStore<Action>(url: real).load(defaults: [:]) == defaults)
        #expect(try FileManager.default.destinationOfSymbolicLink(atPath: store.url.path) == real.path)
    }
}
