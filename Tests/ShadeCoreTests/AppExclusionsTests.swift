import Testing
@testable import ShadeCore

@Suite struct AppExclusionsTests {
    @Test func togglingDisablesAndReenables() {
        var exclusions = AppExclusions(builtIn: ["a"], disabledByUser: ["b"])
        #expect(!exclusions.allowsShortcuts(in: "a"))
        #expect(!exclusions.allowsShortcuts(in: "b"))
        #expect(exclusions.allowsShortcuts(in: "c"))
        #expect(exclusions.allowsShortcuts(in: nil))
        exclusions.toggleDisabled("b")
        exclusions.toggleDisabled("c")
        #expect(exclusions.allowsShortcuts(in: "b"))
        #expect(!exclusions.allowsShortcuts(in: "c"))
        #expect(exclusions.disabledByUser == ["c"])
    }
}
