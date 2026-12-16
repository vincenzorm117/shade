import Foundation
import Testing
@testable import ShadeCore

/// Checks the app's translations, which only fail at run time otherwise.
@Suite struct LocalizationTests {
    static let languages = ["es", "fi", "fr", "it", "pt"]
    static let sources = URL(filePath: #filePath).appending(path: "../../../Sources/Shade").standardized

    static func strings(_ language: String) throws -> [String: String] {
        let url = sources.appending(path: "Resources/\(language).lproj/Localizable.strings")
        let list = try PropertyListSerialization.propertyList(from: Data(contentsOf: url), format: nil)
        return try #require(list as? [String: String])
    }

    @Test(arguments: languages)
    func translationIsComplete(language: String) throws {
        let english = try Self.strings("en")
        let translated = try Self.strings(language)
        #expect(Set(translated.keys) == Set(english.keys))
        for (key, value) in translated {
            #expect(!value.isEmpty)
            #expect(value.contains("%@") == key.contains("%@"), "placeholder in \(key)")
        }
    }

    @Test func everyStringInTheAppIsListed() throws {
        let english = try Self.strings("en")
        for action in WindowAction.allCases {
            #expect(english[action.title] != nil, "\(action.title)")
        }
        let files = try #require(FileManager.default.enumerator(at: Self.sources, includingPropertiesForKeys: nil))
        for case let file as URL in files where file.pathExtension == "swift" {
            let code = try String(contentsOf: file, encoding: .utf8)
            for match in code.matches(of: /(?:localized: |Text\(|Toggle\(|Picker\(|Button\()"((?:[^"\\]|\\.)*)"/) {
                let key = match.1.replacing(/\\\([^)]*\)/, with: "%@")
                #expect(english[String(key)] != nil, "\(key) in \(file.lastPathComponent)")
            }
        }
    }
}
