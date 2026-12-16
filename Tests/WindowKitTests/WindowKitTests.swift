import Testing
@testable import WindowKit

@Test func moduleLoads() {
    #expect(String(describing: WindowKit.self) == "WindowKit")
}
