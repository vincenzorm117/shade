// Writes golden data from the Swift implementation, for the Rust port to be compared against.
//
// Usage: swift run Fixtures crates
import AppKit
import Carbon.HIToolbox
@testable import HotKeyKit
@testable import ShadeCore
@testable import WindowKit

guard CommandLine.arguments.count == 2 else {
    print("usage: Fixtures <crates directory>")
    exit(64)
}
let crates = URL(filePath: CommandLine.arguments[1])

func write(_ value: Any, to path: String) throws {
    let url = crates.appending(path: path)
    try FileManager.default.createDirectory(at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    var data = try JSONSerialization.data(withJSONObject: value, options: [.sortedKeys, .withoutEscapingSlashes])
    data.append(0x0A)
    try data.write(to: url)
    print("wrote \(url.path)")
}

func numbers(_ rect: CGRect) -> [Double] {
    [rect.origin.x, rect.origin.y, rect.size.width, rect.size.height]
}

func optional(_ rect: CGRect?) -> Any {
    rect.map { numbers($0) as Any } ?? NSNull()
}

/// SplitMix64, so that the data is the same on every run.
struct Random {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9E37_79B9_7F4A_7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58_476D_1CE4_E5B9
        z = (z ^ (z >> 27)) &* 0x94D0_49BB_1331_11EB
        return z ^ (z >> 31)
    }

    mutating func int(_ range: ClosedRange<Int>) -> Int {
        range.lowerBound + Int(next() % UInt64(range.count))
    }

    mutating func number(_ range: ClosedRange<Int>) -> CGFloat {
        CGFloat(int(range))
    }
}

// MARK: - CGRect

func rectsFixture() -> Any {
    var random = Random(state: 3)
    func rect() -> CGRect {
        CGRect(x: random.number(-2...3), y: random.number(-2...3), width: random.number(-2...3), height: random.number(-2...3))
    }
    var pairs: [(CGRect, CGRect)] = (0..<600).map { _ in (rect(), rect()) }
    // Equal rectangles, and the same rectangle written with negative sizes.
    for _ in 0..<60 {
        let a = rect()
        pairs.append((a, a))
        pairs.append((a, CGRect(x: a.origin.x + a.size.width, y: a.origin.y, width: -a.size.width, height: a.size.height)))
        pairs.append((a, CGRect(x: a.origin.x, y: a.origin.y + a.size.height, width: a.size.width, height: -a.size.height)))
    }
    // Halves, as found in real layouts.
    pairs.append((CGRect(x: 65, y: 0.5, width: 1440.5, height: 875.25), CGRect(x: 65, y: 0.5, width: 720, height: 875.25)))
    return pairs.map { a, b -> Any in
        let intersection = a.intersection(b)
        return [
            "a": numbers(a), "b": numbers(b),
            "edges": [a.minX, a.midX, a.maxX, a.minY, a.midY, a.maxY, a.width, a.height],
            "contains": a.contains(b), "equal": a == b,
            "intersection": intersection.isNull ? NSNull() as Any : numbers(intersection),
        ]
    }
}

// MARK: - LayoutEngine

func layoutFixture() -> Any {
    var random = Random(state: 1)
    let screens = [
        CGRect(x: 0, y: 70, width: 1512, height: 874),
        CGRect(x: 0, y: 0, width: 1920, height: 1055),
        CGRect(x: 1512, y: -136, width: 2560, height: 1415),
        CGRect(x: -1920, y: 200, width: 1920, height: 1080),
        CGRect(x: 0, y: 0, width: 1367, height: 741),
        CGRect(x: 65, y: 0.5, width: 1440.5, height: 875.25),
    ]
    var cases: [Any] = []
    var seen: Set<[Double]> = []

    func add(_ window: CGRect, _ screen: CGRect) {
        guard seen.insert(numbers(window) + numbers(screen)).inserted else { return }
        cases.append([
            "window": numbers(window),
            "screen": numbers(screen),
            "frames": WindowAction.allCases.map { optional(LayoutEngine.frame(for: $0, window: window, screen: screen)) },
        ])
    }

    for screen in screens {
        var bases = [
            screen,
            // Touching, nearly touching and not touching the screen's edges, for larger and smaller.
            CGRect(x: screen.minX, y: screen.minY + 100, width: 600, height: 400),
            CGRect(x: screen.maxX - 604, y: screen.maxY - 405, width: 600, height: 400),
            CGRect(x: screen.minX + 6, y: screen.minY, width: screen.width - 12, height: 500),
            CGRect(x: screen.minX + 5, y: screen.minY + 5, width: screen.width - 10, height: screen.height - 10),
            CGRect(x: screen.minX + 200, y: screen.minY + 150, width: floor(screen.width / 4) + 20, height: floor(screen.height / 4) + 20),
            // Larger than the screen.
            CGRect(x: screen.minX - 50, y: screen.minY - 40, width: screen.width + 300, height: screen.height + 200),
        ]
        for _ in 0..<3 {
            bases.append(CGRect(
                x: screen.minX + random.number(-200...Int(screen.width) - 200),
                y: screen.minY + random.number(-200...Int(screen.height) - 200),
                width: random.number(120...Int(screen.width) + 100),
                height: random.number(90...Int(screen.height) + 100)
            ))
        }
        for base in bases {
            add(base, screen)
            for action in WindowAction.allCases {
                // Repeating an action goes through its cycle.
                var window = base
                for step in 0..<3 {
                    guard let frame = LayoutEngine.frame(for: action, window: window, screen: screen) else { break }
                    add(frame, screen)
                    if step == 0 {
                        // Windows that almost occupy a slot, as those that resize in steps do.
                        switch random.int(0...4) {
                        case 0: add(frame.insetBy(dx: 3, dy: 7), screen)
                        case 1: add(frame.insetBy(dx: 0.5, dy: 0), screen)
                        case 2: add(frame.offsetBy(dx: 1, dy: 0), screen)
                        case 3: add(frame.offsetBy(dx: 0, dy: -2), screen)
                        default: add(CGRect(x: frame.minX, y: frame.minY, width: frame.width - 4, height: frame.height - 3), screen)
                        }
                    }
                    window = frame
                }
            }
        }
    }
    return ["actions": WindowAction.allCases.map(\.rawValue), "cases": cases]
}

// MARK: - WindowMover

/// A window that follows simple rules and records what it was told and what it answered.
@MainActor
final class ScriptedWindow: MovableWindow {
    var current: CGRect
    var widthStep: CGFloat = 0
    var heightStep: CGFloat = 0
    var minimum = CGSize.zero
    var maximum = CGSize(width: 100_000, height: 100_000)
    var movesAreIgnored = false
    /// Reads after this many return `nil`.
    var readableReads = Int.max

    private(set) var reads: [Any] = []
    private(set) var requests: [Any] = []

    init(_ frame: CGRect) { current = frame }

    var frame: CGRect? {
        let result: CGRect? = reads.count < readableReads ? current : nil
        reads.append(optional(result))
        return result
    }

    func requestFrame(_ frame: CGRect) {
        requests.append(numbers(frame))
        var size = frame.size
        if widthStep > 0 { size.width = floor(size.width / widthStep) * widthStep }
        if heightStep > 0 { size.height = floor(size.height / heightStep) * heightStep }
        size.width = min(max(size.width, minimum.width), maximum.width)
        size.height = min(max(size.height, minimum.height), maximum.height)
        current.size = size
        if !movesAreIgnored { current.origin = frame.origin }
    }
}

@MainActor
func moverFixture() -> Any {
    var random = Random(state: 2)
    var cases: [Any] = []
    let bounds = CGRect(x: 0, y: 25, width: 1512, height: 874)

    func add(_ name: String, target: CGRect, within bounds: CGRect, _ window: ScriptedWindow) {
        WindowMover.move(window, to: target, within: bounds)
        cases.append([
            "name": name, "target": numbers(target), "bounds": numbers(bounds),
            "reads": window.reads, "requests": window.requests,
        ])
    }

    let start = CGRect(x: 300, y: 200, width: 800, height: 600)
    let half = CGRect(x: 0, y: 25, width: 756, height: 874)
    add("exact", target: half, within: bounds, ScriptedWindow(start))

    var window = ScriptedWindow(start)
    window.readableReads = 0
    add("unreadable", target: half, within: bounds, window)

    for reads in 1...6 {
        window = ScriptedWindow(start)
        window.widthStep = 7
        window.heightStep = 15
        window.readableReads = reads
        add("stepped, unreadable after \(reads)", target: half, within: bounds, window)
    }

    window = ScriptedWindow(start)
    window.minimum = CGSize(width: 900, height: 300)
    add("too wide", target: half, within: bounds, window)

    window = ScriptedWindow(start)
    window.minimum = CGSize(width: 760, height: 880)
    add("slightly too large", target: half, within: bounds, window)

    window = ScriptedWindow(start)
    window.minimum = CGSize(width: 400, height: 1000)
    add("too tall", target: half, within: bounds, window)

    window = ScriptedWindow(start)
    window.maximum = CGSize(width: 500, height: 500)
    add("too small", target: half, within: bounds, window)

    window = ScriptedWindow(start)
    window.movesAreIgnored = true
    add("fixed position", target: half, within: bounds, window)

    window = ScriptedWindow(CGRect(x: -300, y: 1200, width: 500, height: 400))
    window.movesAreIgnored = true
    add("fixed outside", target: half, within: bounds, window)

    for index in 0..<40 {
        let target = CGRect(
            x: random.number(-100...1400), y: random.number(-50...800),
            width: random.number(200...1600), height: random.number(150...950)
        )
        window = ScriptedWindow(CGRect(
            x: random.number(0...900), y: random.number(25...600),
            width: random.number(200...900), height: random.number(150...700)
        ))
        if random.int(0...1) == 0 { window.widthStep = random.number(2...20) }
        if random.int(0...1) == 0 { window.heightStep = random.number(2...24) }
        if random.int(0...2) == 0 { window.minimum = CGSize(width: random.number(100...1000), height: random.number(100...800)) }
        if random.int(0...3) == 0 { window.maximum = CGSize(width: random.number(1000...1300), height: random.number(600...900)) }
        add("random \(index)", target: target, within: bounds, window)
    }
    return cases
}

// MARK: - ScreenGeometry

func screensFixture() -> Any {
    func info(_ frame: CGRect, menuBar: CGFloat = 25, dock: CGFloat = 70) -> ScreenInfo {
        ScreenInfo(
            frame: frame,
            visibleFrame: CGRect(x: frame.minX, y: frame.minY + dock, width: frame.width, height: frame.height - dock - menuBar)
        )
    }
    func value(_ screen: ScreenInfo) -> Any {
        ["frame": numbers(screen.frame), "visibleFrame": numbers(screen.visibleFrame)]
    }
    let primary = info(CGRect(x: 0, y: 0, width: 1512, height: 982))
    let right = info(CGRect(x: 1512, y: -200, width: 2560, height: 1440), dock: 0)
    let left = info(CGRect(x: -1920, y: 100, width: 1920, height: 1080), dock: 0)
    let above = info(CGRect(x: 0, y: 982, width: 1512, height: 982), dock: 0)
    let aboveLeft = info(CGRect(x: -1920, y: 1180, width: 1920, height: 1080), dock: 0)
    let arrangements: [[ScreenInfo]] = [
        [], [primary], [right, primary], [left, primary, right], [above, left, right, primary, aboveLeft],
        // Without a display at the origin.
        [right, left],
    ]
    let stranger = info(CGRect(x: 5000, y: 5000, width: 800, height: 600))
    let rects = [
        CGRect(x: 100, y: 100, width: 800, height: 600),
        CGRect(x: 1400, y: 300, width: 400, height: 300),
        CGRect(x: 1300, y: 300, width: 400, height: 300),
        CGRect(x: 1312, y: 300, width: 400, height: 300),
        CGRect(x: -500, y: 900, width: 1000, height: 400),
        CGRect(x: -2100, y: 1100, width: 400, height: 300),
        CGRect(x: 9000, y: 9000, width: 100, height: 100),
        CGRect(x: 0, y: 0, width: 1512, height: 982),
        CGRect(x: 200, y: 200, width: 0, height: 0),
        CGRect(x: 1512, y: 100, width: 0, height: 50),
        CGRect(x: 1000, y: -100, width: 2000, height: 3000),
    ]
    return arrangements.map { arrangement -> Any in
        let geometry = ScreenGeometry(screens: arrangement)
        func index(_ screen: ScreenInfo?) -> Any {
            screen.flatMap { geometry.screens.firstIndex(of: $0) } ?? NSNull() as Any
        }
        return [
            "input": arrangement.map(value),
            "screens": geometry.screens.map(value),
            "rects": rects.map { rect -> Any in
                ["rect": numbers(rect), "flipped": numbers(geometry.flipped(rect)), "containing": index(geometry.screen(containing: rect))]
            },
            "after": (geometry.screens + [stranger]).map { screen -> Any in
                ["screen": value(screen), "offsets": (-4...4).map { index(geometry.screen($0, after: screen)) }]
            },
        ]
    }
}

// MARK: - Keys

@MainActor
func keysFixture() -> Any {
    let codes = Array(UInt16(0)...200) + [1000, 65535]
    let keys = codes.map { code -> Any in
        var key: [String: Any] = [
            "code": Int(code), "name": Key.name(of: code),
            "isFunctionKey": Key.functionKeys.contains(code), "impliesFn": Key.impliesFn(code),
        ]
        if let special = Key.special[code] {
            key["glyph"] = special.glyph
            key["menuEquivalent"] = special.menuEquivalent
        }
        return key
    }

    let modifiers = (UInt8(0)...15).map { raw -> Any in
        let modifiers = KeyCombo.Modifiers(rawValue: raw)
        return [
            "raw": Int(raw), "carbon": Int(modifiers.carbon), "eventFlags": Int(modifiers.eventFlags.rawValue),
            "glyphs": modifiers.glyphs, "names": modifiers.names,
        ]
    }
    let masks = [0, 256, 512, 2048, 4096, 1 << 17, 256 | 4096, 512 | 2048 | 1 << 17, 0xFFFF_FFFF, 1024, 8192, 1 << 16]
    let carbonMasks = masks.map { ["mask": $0, "raw": Int(KeyCombo.Modifiers(carbon: $0).rawValue)] as Any }
    let flags: [UInt] = [0, 1 << 16, 1 << 17, 1 << 18, 1 << 19, 1 << 20, 1 << 21, 1 << 23, 0x12_0000, 0xA0_0000 | 1 << 20 | 1 << 19, 0x1E_0000 | 0x108]
    let eventFlags = flags.map {
        ["flags": Int($0), "raw": Int(KeyCombo.Modifiers(NSEvent.ModifierFlags(rawValue: $0)).rawValue)] as Any
    }

    var texts = [
        "alt+cmd+left", "ALT+CMD+LEFT", " alt + cmd + left ", "option+command+left", "control+shift+f5", "ctrl+ctrl+a",
        "cmd+alt+a", "shift+cmd+alt+ctrl+a", "f1", "f20", "f21", "a", "A", "space", "cmd+space", "cmd++", "cmd+", "+", "",
        "+a", "cmd+ +a", "cmd+plus", "cmd+keypadplus", "cmd+keypad0", "cmd+0", "cmd+=", "cmd+-", "cmd+[", "cmd+]", "cmd+'",
        "cmd+;", "cmd+\\", "cmd+,", "cmd+/", "cmd+.", "cmd+`", "cmd+key#10", "cmd+key#0", "cmd+key#65535", "cmd+key#65536",
        "cmd+key#-1", "cmd+key#-0", "cmd+key#", "cmd+key# 5", "cmd+key#5 ", "cmd+KEY#93", "cmd+key#007", "cmd+key#1e2",
        "cmd+key#٣", "key#50", "fn+a", "meta+a", "cmd-a", "cmd a", "cmd+aa", "cmd+é", "cmd+ß", "CMD+\u{212A}", "cmd+İ",
        "\tcmd\t+\na\r", "\u{00A0}cmd\u{00A0}+\u{2003}a\u{3000}", "\u{200B}cmd+a", "cmd+a\u{200B}", "\u{FEFF}cmd+a",
        "cmd+\u{0085}a", "cmd+\u{2028}a\u{2029}", "cmd+\u{1680}a", "cmd+\u{180E}a", "\u{000B}cmd\u{000C}+a", "\u{001F}cmd+a",
        "escape", "ctrl+escape", "delete", "forwarddelete", "return", "tab", "home", "end", "pageup", "pagedown", "help",
        "keypadenter", "keypadclear", "keypaddecimal", "keypadmultiply", "keypaddivide", "keypadminus", "keypadequals",
        "up", "down", "right", "cmd+shift", "shift", "cmd+cmd", "alt+option+a", "command+cmd+control+ctrl+z",
    ]
    texts += codes.map { "ctrl+" + Key.name(of: $0) }
    let parsed = texts.map { text -> Any in
        guard let combo = KeyCombo(text) else { return ["text": text] }
        return [
            "text": text, "keyCode": Int(combo.keyCode), "modifiers": Int(combo.modifiers.rawValue),
            "description": combo.description, "isUsableAsShortcut": combo.isUsableAsShortcut,
        ]
    }

    var system: [Any] = []
    let combos = ["ctrl+left", "ctrl+f", "cmd+space", "f11", "ctrl+alt+shift+cmd+f18", "shift+cmd+forwarddelete", "alt+key#10"]
    for text in combos {
        let combo = KeyCombo(text)!
        for code in [Int(combo.keyCode), Int(combo.keyCode) + 1] {
            for mask in [0, Int(combo.modifiers.carbon), Int(combo.modifiers.carbon) | 1 << 17, Int(combo.modifiers.carbon) | 1 << 16, 256, 1 << 17] {
                for enabled in [true, false] {
                    let entry: [String: Any] = [
                        kHISymbolicHotKeyCode: code, kHISymbolicHotKeyModifiers: mask, kHISymbolicHotKeyEnabled: enabled,
                    ]
                    system.append([
                        "combo": text, "code": code, "mask": mask, "enabled": enabled,
                        "matches": SystemHotKeys.matches(entry, combo),
                    ])
                }
            }
        }
    }
    return [
        "keys": keys, "modifiers": modifiers, "carbonMasks": carbonMasks, "eventFlags": eventFlags,
        "parsed": parsed, "system": system,
    ]
}

// MARK: - ShortcutStore

struct Name: RawRepresentable, Hashable {
    let rawValue: String
    init(rawValue: String) { self.rawValue = rawValue }
}

func storeFixture() throws -> Any {
    let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
    defer { try? FileManager.default.removeItem(at: folder) }
    let url = folder.appending(path: "Shortcuts.json")

    func saved<ID: RawRepresentable & Hashable>(_ shortcuts: [ID: KeyCombo], ids: [ID]) throws -> Any where ID.RawValue == String {
        try? FileManager.default.removeItem(at: url)
        try ShortcutStore<ID>(url: url).save(shortcuts, ids: ids)
        return [
            "ids": ids.map(\.rawValue),
            "shortcuts": Dictionary(uniqueKeysWithValues: shortcuts.map { ($0.rawValue, $1.description) }),
            "text": try String(contentsOf: url, encoding: .utf8),
        ]
    }

    let defaults = Dictionary(uniqueKeysWithValues: WindowAction.allCases.compactMap { action in
        KeyCombo(action.defaultShortcut).map { (action, $0) }
    })
    var custom = defaults
    custom[.center] = nil
    custom[.redo] = nil
    custom[.larger] = KeyCombo("ctrl+\\")
    custom[.smaller] = KeyCombo("ctrl+/")
    custom[.undo] = KeyCombo("shift+'")
    custom[.nextThird] = KeyCombo("f13")
    custom[.previousThird] = KeyCombo("cmd+key#10")

    func name(_ text: String) -> Name { Name(rawValue: text) }
    let odd = ["a", "B", "c", "A", "b", "10", "9", "é", "e", "z", "Z", "", " ", "a b", "a/b", "a\\b", "a\"b", "a\nb", "a\tb", "a\u{1}b", "a\u{7F}b", "ü", "日本", "😀", "<&>", "a\u{2028}b"]
    let saves: [Any] = [
        try saved(defaults, ids: WindowAction.allCases),
        try saved(custom, ids: WindowAction.allCases),
        try saved([WindowAction: KeyCombo](), ids: WindowAction.allCases),
        try saved(defaults, ids: [WindowAction.center]),
        try saved(defaults, ids: [WindowAction]()),
        try saved(Dictionary(uniqueKeysWithValues: odd.enumerated().compactMap { index, text in
            index % 3 == 0 ? nil : (name(text), KeyCombo(keyCode: UInt16(index), modifiers: KeyCombo.Modifiers(rawValue: UInt8(index % 16))))
        }), ids: odd.map(name)),
    ]

    let texts: [String] = [
        "{}", "", " ", "{ not json", "[]", "null", "\"MoveToCenter\"", "{\"MoveToCenter\": null}",
        "{\"MoveToCenter\": \"ctrl+a\", \"MoveToFullscreen\": null, \"UndoLastMove\": \"nonsense\", \"Launch\": \"cmd+l\"}",
        "{\"MoveToCenter\": 5, \"MoveToFullscreen\": true, \"MoveToLeftHalf\": [], \"MoveToRightHalf\": {}, \"MoveToTopHalf\": 1.5, \"MoveToBottomHalf\": \"\"}",
        "{\"MoveToCenter\": \" CTRL + A \"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"MoveToCenter\": \"ctrl+b\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"MoveToCenter\": null}",
        "{\"MoveToCenter\": null, \"MoveToCenter\": \"ctrl+b\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"MoveToCenter\": 7}",
        "{\"movetocenter\": \"ctrl+a\"}",
        "{\"MoveToCenter\": \"ctrl+a\",}",
        "{\"MoveToCenter\": \"ctrl+a\"} ",
        "{\"MoveToCenter\": \"ctrl+a\"} x",
        "{\"MoveToCenter\": \"ctrl+a\"}{}",
        "// comment\n{\"MoveToCenter\": \"ctrl+a\"}",
        "{'MoveToCenter': 'ctrl+a'}",
        "{MoveToCenter: \"ctrl+a\"}",
        "\u{FEFF}{\"MoveToCenter\": \"ctrl+a\"}",
        "{\"MoveToCenter\": \"ctrl+\\u0061\"}",
        "{\"MoveTo\\u0043enter\": \"ctrl+a\"}",
        "{\"MoveToCenter\": \"ctrl+\\\\\"}",
        "{\"MoveToCenter\": \"ctrl+\\/\"}",
        "{\"MoveToCenter\": NaN}",
        "{\"MoveToCenter\": 1e999}",
        "{\"MoveToCenter\": 01}",
        "{\"MoveToCenter\": \"ctrl+a\"\n\n}\n\n",
        "\n\t {\"MoveToCenter\"\n:\n\"ctrl+a\"}",
        "{\"MoveToCenter\": \"ctrl+\ta\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": {\"y\": [1, 2, {\"z\": null}]}}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": [1, 2,]}",
        // Foundation checks strings and numbers only when they are read.
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": \"\\q \\u12\\uZZZZ \u{1}\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": [\"\\uD800\", -, 1.2.3, --1, 1e, 0x10, -e+.5]}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\q\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"a\u{1}b\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\uD83D\\uDE00\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\uD83D\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\uDE00\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\uD83D\\u0041\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"\\u004\": 1}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": \"\\u004\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": \"\\u00\"}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": \"\\",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": \"\\\"}",
        "{\"MoveToCenter\": \"ctrl+\\u0041\", \"MoveToFullscreen\": \"ctrl+\\u004a\", \"MoveToLeftHalf\": \"ctrl+\\u004B\"}",
        "{\"MoveToCenter\": \"ctrl+\\uD83D\"}",
        "{\"MoveToCenter\": \"ctrl+\\b\\f\\n\\r\\ta\"}",
        "{\"MoveToCenter\": \"ctrl+\\x61\"}",
        "{\"MoveToCenter\": \"\\u0063trl\\u002Ba\"}",
        "{\"MoveToCenter\": \"ctrl+\\u0000a\"}",
        "{\"MoveToCenter\": tru}", "{\"MoveToCenter\": truee}", "{\"MoveToCenter\": True}", "{\"MoveToCenter\": nul}",
        "{\"MoveToCenter\": nulll}", "{\"MoveToCenter\": false}", "{\"MoveToCenter\": -}", "{\"MoveToCenter\": +1}",
        "{\"MoveToCenter\": .5}", "{\"MoveToCenter\": 5.}", "{\"MoveToCenter\": Infinity}", "{\"MoveToCenter\":}",
        "{\"MoveToCenter\" \"ctrl+a\"}", "{\"MoveToCenter\": \"ctrl+a\" \"MoveToFullscreen\": null}", "{,}", "{", "}",
        "{\"MoveToCenter\": \"ctrl+a\",,}", "{\"MoveToCenter\": \"ctrl+a\", \"x\": [,]}", "{\"MoveToCenter\": \"ctrl+a\", \"x\": []}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": [1 2]}", "{\"MoveToCenter\": \"ctrl+a\", \"x\": [1,,2]}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": [}", "{5: \"ctrl+a\"}", "{null: \"ctrl+a\"}", "{\"MoveToCenter\"}",
        "{\"MoveToCenter\": \"ctrl+a\"}\u{C}", "\u{C}{\"MoveToCenter\": \"ctrl+a\"}", "{\"MoveToCenter\": \"ctrl+a\"}\u{0}",
        "{\"MoveToCenter\":\u{A0}\"ctrl+a\"}", "{\"MoveToCenter\": \"ctrl+a\"}\r\n\t ", "\u{FEFF}", "\u{FEFF}{}", "{}\u{FEFF}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": " + String(repeating: "[", count: 511) + String(repeating: "]", count: 511) + "}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": " + String(repeating: "[", count: 512) + String(repeating: "]", count: 512) + "}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": " + String(repeating: "{\"a\":", count: 511) + "1" + String(repeating: "}", count: 511) + "}",
        "{\"MoveToCenter\": \"ctrl+a\", \"x\": " + String(repeating: "{\"a\":", count: 512) + "1" + String(repeating: "}", count: 512) + "}",
    ]
    var loads: [Any] = []
    func load(_ data: Data, _ description: Any) throws {
        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        try data.write(to: url)
        var result: [String: Any] = ["bytes": data.map { Int($0) }, "description": description]
        if let shortcuts = try? ShortcutStore<WindowAction>(url: url).load(defaults: defaults) {
            result["shortcuts"] = Dictionary(uniqueKeysWithValues: shortcuts.map { ($0.rawValue, $1.description) })
        }
        loads.append(result)
    }
    for text in texts { try load(Data(text.utf8), text) }
    try load(Data([0x7B, 0x22, 0xFF, 0x22, 0x3A, 0x6E, 0x75, 0x6C, 0x6C, 0x7D]), "invalid UTF-8 in a key")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16)!, "UTF-16 with a byte order mark")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16LittleEndian)!, "UTF-16 little endian")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf32BigEndian)!, "UTF-32 big endian")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf32LittleEndian)!, "UTF-32 little endian")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf32)!, "UTF-32 with a byte order mark")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16BigEndian)!, "UTF-16 big endian")
    try load(Data([0xFE, 0xFF]) + "{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16BigEndian)!, "UTF-16 big endian with a byte order mark")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16LittleEndian)! + Data([0x00]), "UTF-16 with an odd length")
    try load("{\"MoveToCenter\": \"ctrl+a\"}".data(using: .utf16LittleEndian)! + Data([0x00, 0xD8]), "UTF-16 ending in half a pair")
    try load(Data([0x7B, 0x22, 0x78, 0x22, 0x3A, 0x22, 0xC3, 0x28, 0x22, 0x7D]), "invalid UTF-8 in a value")
    try load(Data([0x7B, 0x22, 0x4D, 0x6F, 0x76, 0x65, 0x54, 0x6F, 0x43, 0x65, 0x6E, 0x74, 0x65, 0x72, 0x22, 0x3A, 0x22, 0xC3, 0x28, 0x22, 0x7D]), "invalid UTF-8 in a shortcut")
    try load(Data([0x7B, 0x7D, 0xFF]), "invalid UTF-8 after the value")
    try load(Data([0x20, 0x00, 0x7B, 0x00, 0x7D, 0x00]), "UTF-16 starting with a space")
    func utf16(_ units: [UInt16]) -> Data { Data(units.flatMap { [UInt8($0 & 0xFF), UInt8($0 >> 8)] }) }
    try load(utf16(Array("{\"MoveToCenter\": \"ctrl+a\", \"x\": \"".utf16) + [0xD800] + Array("\"}".utf16)), "UTF-16 with half a pair in a value")
    try load(utf16(Array("{\"MoveToCenter\": \"ctrl+a\", \"".utf16) + [0xDC00] + Array("\": 1}".utf16)), "UTF-16 with half a pair in a key")
    try load(utf16(Array("{\"MoveToCenter\": \"ctrl+".utf16) + [0xD83D, 0xDE00] + Array("\"}".utf16)), "UTF-16 with a pair in a shortcut")
    try load(Data([0x7B]), "one byte")
    try load(Data([0x7B, 0x00]), "two bytes of UTF-16")
    try load(Data([0x00, 0x7B, 0x00, 0x7D]), "UTF-16 big endian, two characters")
    try load(Data([0xEF, 0xBB, 0xBF]), "only a UTF-8 byte order mark")
    try load(Data([0xFF, 0xFE]), "only a UTF-16 byte order mark")

    return [
        "defaults": Dictionary(uniqueKeysWithValues: defaults.map { ($0.rawValue, $1.description) }),
        "saves": saves, "loads": loads,
    ]
}

try write(rectsFixture(), to: "geometry/tests/fixtures/rects.json")
try write(layoutFixture(), to: "shade-core/tests/fixtures/layout.json")
try write(moverFixture(), to: "window-kit/tests/fixtures/mover.json")
try write(screensFixture(), to: "window-kit/tests/fixtures/screens.json")
try write(keysFixture(), to: "hotkey-kit/tests/fixtures/keys.json")
try write(storeFixture(), to: "hotkey-kit/tests/fixtures/shortcut-store.json")
