import AppKit
import Carbon.HIToolbox

/// A key plus modifiers, such as ⌥⌘←.
///
/// The textual form (`alt+cmd+left`) is stable and meant for settings files.
public struct KeyCombo: Hashable, Sendable {
    /// Virtual key code (`kVK_…`): a position on the keyboard, whatever the layout.
    public var keyCode: UInt16
    public var modifiers: Modifiers

    public init(keyCode: UInt16, modifiers: Modifiers) {
        self.keyCode = keyCode
        self.modifiers = modifiers
    }

    public init(event: NSEvent) {
        self.init(keyCode: event.keyCode, modifiers: Modifiers(event.modifierFlags))
    }

    /// Whether this can be a global shortcut without getting in the way of typing:
    /// it needs a modifier unless the key is a function key.
    public var isUsableAsShortcut: Bool {
        !modifiers.isEmpty || Key.functionKeys.contains(keyCode)
    }
}

extension KeyCombo {
    public struct Modifiers: OptionSet, Hashable, Sendable {
        public let rawValue: UInt8
        public init(rawValue: UInt8) { self.rawValue = rawValue }

        public static let control = Modifiers(rawValue: 1 << 0)
        public static let option = Modifiers(rawValue: 1 << 1)
        public static let shift = Modifiers(rawValue: 1 << 2)
        public static let command = Modifiers(rawValue: 1 << 3)

        struct Description: Sendable {
            let modifier: Modifiers
            let flag: NSEvent.ModifierFlags
            let carbonMask: Int
            let glyph: String
            /// The first name is used for writing; all are accepted for reading.
            let names: [String]
        }

        /// Every modifier, in the order macOS displays them.
        static let all: [Description] = [
            Description(modifier: .control, flag: .control, carbonMask: controlKey, glyph: "⌃", names: ["ctrl", "control"]),
            Description(modifier: .option, flag: .option, carbonMask: optionKey, glyph: "⌥", names: ["alt", "option"]),
            Description(modifier: .shift, flag: .shift, carbonMask: shiftKey, glyph: "⇧", names: ["shift"]),
            Description(modifier: .command, flag: .command, carbonMask: cmdKey, glyph: "⌘", names: ["cmd", "command"]),
        ]

        /// Ignores flags other than the four modifiers, such as Caps Lock and Fn.
        public init(_ flags: NSEvent.ModifierFlags) {
            self = Self.all.reduce(into: []) { if flags.contains($1.flag) { $0.insert($1.modifier) } }
        }

        init(carbon mask: Int) {
            self = Self.all.reduce(into: []) { if mask & $1.carbonMask != 0 { $0.insert($1.modifier) } }
        }

        private var included: [Description] { Self.all.filter { contains($0.modifier) } }

        public var eventFlags: NSEvent.ModifierFlags { included.reduce(into: []) { $0.insert($1.flag) } }
        var carbon: UInt32 { UInt32(included.reduce(0) { $0 | $1.carbonMask }) }

        /// For display, e.g. `⌃⌥`.
        public var glyphs: String { included.map(\.glyph).joined() }
        var names: [String] { included.compactMap(\.names.first) }
    }
}

// MARK: - Textual form

extension KeyCombo: LosslessStringConvertible {
    /// Parses `alt+cmd+left`. Case and spaces around the parts don't matter.
    public init?(_ description: String) {
        var parts = description.split(separator: "+", omittingEmptySubsequences: false)
            .map { $0.trimmingCharacters(in: .whitespacesAndNewlines).lowercased() }
        guard let keyName = parts.popLast(), let keyCode = Key.code(named: keyName) else { return nil }
        var modifiers: Modifiers = []
        for part in parts {
            guard let match = Modifiers.all.first(where: { $0.names.contains(part) }) else { return nil }
            modifiers.insert(match.modifier)
        }
        self.init(keyCode: keyCode, modifiers: modifiers)
    }

    public var description: String {
        (modifiers.names + [Key.name(of: keyCode)]).joined(separator: "+")
    }
}

extension KeyCombo: Codable {
    public init(from decoder: any Decoder) throws {
        let container = try decoder.singleValueContainer()
        let text = try container.decode(String.self)
        guard let combo = KeyCombo(text) else {
            throw DecodingError.dataCorruptedError(in: container, debugDescription: "Not a key combo: \(text)")
        }
        self = combo
    }

    public func encode(to encoder: any Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(description)
    }
}
