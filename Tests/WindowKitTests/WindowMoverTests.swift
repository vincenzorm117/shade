import CoreGraphics
import Testing
@testable import WindowKit

@MainActor
private final class FakeWindow: MovableWindow {
    var current: CGRect?
    let adjust: (CGSize) -> CGSize
    private(set) var requests = 0

    init(_ frame: CGRect?, adjust: @escaping (CGSize) -> CGSize = { $0 }) {
        current = frame
        self.adjust = adjust
    }

    var frame: CGRect? { current }
    func requestFrame(_ frame: CGRect) {
        requests += 1
        current = CGRect(origin: frame.origin, size: adjust(frame.size))
    }
}

@MainActor
@Suite struct WindowMoverTests {
    let bounds = CGRect(x: 0, y: 25, width: 1440, height: 875)
    let start = CGRect(x: 50, y: 50, width: 300, height: 300)

    @Test func cooperativeWindowsMoveInOneRequest() {
        let window = FakeWindow(start)
        let target = CGRect(x: 720, y: 25, width: 720, height: 875)
        WindowMover.move(window, to: target, within: bounds)
        #expect(window.frame == target)
        #expect(window.requests == 1)
    }

    @Test func windowsThatRoundUpShrinkToFitAndAreCentered() {
        // Like a terminal with 20 pt cells that rounds up to whole cells.
        let window = FakeWindow(start) { size in
            CGSize(width: (size.width / 20).rounded(.up) * 20, height: (size.height / 20).rounded(.up) * 20)
        }
        let target = CGRect(x: 0, y: 25, width: 715, height: 875)
        WindowMover.move(window, to: target, within: bounds)
        #expect(window.frame == CGRect(x: 7, y: 32, width: 700, height: 860))
    }

    @Test func windowsWithAMinimumSizeStayOnScreen() {
        let window = FakeWindow(start) { CGSize(width: max($0.width, 900), height: $0.height) }
        WindowMover.move(window, to: CGRect(x: 720, y: 25, width: 720, height: 875), within: bounds)
        #expect(window.frame == CGRect(x: 540, y: 25, width: 900, height: 875))
    }

    @Test func fixedSizeWindowsAreCenteredInTheTarget() {
        let window = FakeWindow(start) { _ in CGSize(width: 300, height: 300) }
        WindowMover.move(window, to: CGRect(x: 0, y: 25, width: 720, height: 875), within: bounds)
        #expect(window.frame == CGRect(x: 210, y: 312, width: 300, height: 300))
    }

    @Test func titleBarsStayReachable() {
        let window = FakeWindow(start) { CGSize(width: $0.width, height: max($0.height, 1000)) }
        WindowMover.move(window, to: CGRect(x: 0, y: 25, width: 720, height: 875), within: bounds)
        #expect(window.frame?.minY == 25)
    }

    @Test func unreadableWindowsAreLeftAlone() {
        let window = FakeWindow(nil)
        WindowMover.move(window, to: start, within: bounds)
        #expect(window.requests == 0)
    }
}
