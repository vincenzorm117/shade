import HotKeyKit
import Testing
@testable import ShadeCore

@Suite struct WindowActionTests {
    @Test func sectionsCoverEveryActionInMenuOrder() {
        #expect(WindowAction.Section.allCases.flatMap(\.actions) == WindowAction.allCases)
        #expect(WindowAction.allCases.count == 18)
    }

    @Test func titlesAndDefaultShortcutsAreUnique() {
        #expect(Set(WindowAction.allCases.map(\.title)).count == 18)
        #expect(Set(WindowAction.allCases.map(\.defaultShortcut)).count == 18)
    }
}
