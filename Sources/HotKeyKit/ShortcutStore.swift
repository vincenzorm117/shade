import Foundation

/// Saves shortcuts to a JSON file that people can read and edit:
///
///     { "Save" : "ctrl+alt+s", "Quit" : null }
///
/// `null` means the shortcut was cleared on purpose. An `ID` missing from the file has no
/// saved choice, so the app's default applies.
public struct ShortcutStore<ID: RawRepresentable & Hashable> where ID.RawValue == String {
    public let url: URL

    public init(url: URL) {
        self.url = url
    }

    /// The shortcuts to use: saved choices where there are any, `defaults` for the rest.
    /// Entries that can't be understood are ignored. Throws if the file exists but isn't valid JSON.
    public func load(defaults: [ID: KeyCombo]) throws -> [ID: KeyCombo] {
        let data: Data
        do {
            data = try Data(contentsOf: url)
        } catch CocoaError.fileReadNoSuchFile {
            return defaults
        }
        var shortcuts = defaults
        for (name, value) in try JSONDecoder().decode([String: Entry].self, from: data) {
            guard let id = ID(rawValue: name) else { continue }
            switch value {
            case .combo(let combo): shortcuts[id] = combo
            case .cleared: shortcuts[id] = nil
            case .invalid: break
            }
        }
        return shortcuts
    }

    /// Saves the choice for every one of `ids`. Those without a shortcut are saved as cleared.
    public func save(_ shortcuts: [ID: KeyCombo], ids: some Sequence<ID>) throws {
        let entries = Dictionary(uniqueKeysWithValues: ids.map { id in
            (id.rawValue, shortcuts[id].map(Entry.combo) ?? .cleared)
        })
        let encoder = JSONEncoder()
        encoder.outputFormatting = [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        // Write through symlinks, so that the file can live in a dotfiles repository.
        let target = url.resolvingSymlinksInPath()
        try FileManager.default.createDirectory(at: target.deletingLastPathComponent(), withIntermediateDirectories: true)
        try encoder.encode(entries).write(to: target, options: .atomic)
    }

    private enum Entry: Codable {
        case combo(KeyCombo), cleared, invalid

        init(from decoder: any Decoder) throws {
            let container = try decoder.singleValueContainer()
            if container.decodeNil() {
                self = .cleared
            } else if let combo = try? container.decode(KeyCombo.self) {
                self = .combo(combo)
            } else {
                self = .invalid
            }
        }

        func encode(to encoder: any Encoder) throws {
            var container = encoder.singleValueContainer()
            if case .combo(let combo) = self {
                try container.encode(combo)
            } else {
                try container.encodeNil()
            }
        }
    }
}
