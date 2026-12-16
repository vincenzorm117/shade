import Testing
@testable import ShadeCore

@Test func moduleLoads() {
    #expect(String(describing: ShadeCore.self) == "ShadeCore")
}
