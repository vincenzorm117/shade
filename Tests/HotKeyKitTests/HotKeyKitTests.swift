import Testing
@testable import HotKeyKit

@Test func moduleLoads() {
    #expect(String(describing: HotKeyKit.self) == "HotKeyKit")
}
