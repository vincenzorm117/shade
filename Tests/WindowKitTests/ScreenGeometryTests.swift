import CoreGraphics
import Testing
@testable import WindowKit

@Suite struct ScreenGeometryTests {
    static func screen(_ x: CGFloat, _ y: CGFloat, _ width: CGFloat, _ height: CGFloat) -> ScreenInfo {
        let frame = CGRect(x: x, y: y, width: width, height: height)
        return ScreenInfo(frame: frame, visibleFrame: frame.insetBy(dx: 0, dy: 20))
    }

    let primary = screen(0, 0, 1440, 900)
    let left = screen(-1920, 100, 1920, 1080)
    let right = screen(1440, -300, 2560, 1440)
    var geometry: ScreenGeometry { ScreenGeometry(screens: [left, right, primary]) }

    @Test func orderIsStableWhateverTheInputOrder() {
        #expect(geometry.screens == [primary, right, left])
        #expect(ScreenGeometry(screens: [right, primary, left]) == geometry)
    }

    @Test func screensSharingALeftEdgeAreOrderedTopToBottom() {
        let above = Self.screen(0, 900, 1440, 900)
        let below = Self.screen(0, -900, 1440, 900)
        #expect(ScreenGeometry(screens: [below, above, primary]).screens == [primary, above, below])
    }

    @Test func flippingUsesThePrimaryScreenAndIsItsOwnInverse() {
        let window = CGRect(x: 10, y: 25, width: 400, height: 300)
        #expect(geometry.flipped(window) == CGRect(x: 10, y: 575, width: 400, height: 300))
        #expect(geometry.flipped(geometry.flipped(window)) == window)
        // Above the top of the primary screen, Accessibility coordinates are negative.
        #expect(geometry.flipped(CGRect(x: -100, y: 950, width: 50, height: 50)).minY == -100)
    }

    @Test func findsTheScreenShowingMostOfAWindow() {
        #expect(geometry.screen(containing: CGRect(x: 100, y: 100, width: 200, height: 200)) == primary)
        #expect(geometry.screen(containing: CGRect(x: -50, y: 200, width: 200, height: 200)) == primary)
        #expect(geometry.screen(containing: CGRect(x: -150, y: 200, width: 200, height: 200)) == left)
        #expect(geometry.screen(containing: CGRect(x: 9000, y: 9000, width: 10, height: 10)) == nil)
    }

    @Test func steppingWrapsAround() {
        #expect(geometry.screen(1, after: primary) == right)
        #expect(geometry.screen(1, after: right) == left)
        #expect(geometry.screen(1, after: left) == primary)
        #expect(geometry.screen(-1, after: primary) == left)
        #expect(ScreenGeometry(screens: [primary]).screen(1, after: primary) == nil)
    }
}
