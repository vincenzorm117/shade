import CoreGraphics
import Testing
@testable import ShadeCore

@Suite struct LayoutEngineTests {
    /// Odd sizes and a non-zero origin expose rounding mistakes.
    let screen = CGRect(x: 100, y: 50, width: 1441, height: 877)
    let window = CGRect(x: 300, y: 200, width: 500, height: 400)

    func apply(_ action: WindowAction, _ window: CGRect) -> CGRect {
        LayoutEngine.frame(for: action, window: window, screen: screen)!
    }

    @Test func centerKeepsSize() {
        #expect(apply(.center, window) == CGRect(x: 570, y: 288, width: 500, height: 400))
    }

    @Test func fullscreenFillsVisibleFrame() {
        #expect(apply(.fullscreen, window) == screen)
    }

    @Test(arguments: [
        (WindowAction.leftHalf, [
            CGRect(x: 100, y: 50, width: 720, height: 877),
            CGRect(x: 100, y: 50, width: 960, height: 877),
            CGRect(x: 100, y: 50, width: 480, height: 877),
        ]),
        (.rightHalf, [
            CGRect(x: 820, y: 50, width: 720, height: 877),
            CGRect(x: 581, y: 50, width: 960, height: 877),
            CGRect(x: 1061, y: 50, width: 480, height: 877),
        ]),
        (.topHalf, [
            CGRect(x: 100, y: 489, width: 1441, height: 438),
            CGRect(x: 100, y: 343, width: 1441, height: 584),
            CGRect(x: 100, y: 635, width: 1441, height: 292),
        ]),
        (.bottomHalf, [
            CGRect(x: 100, y: 50, width: 1441, height: 438),
            CGRect(x: 100, y: 50, width: 1441, height: 584),
            CGRect(x: 100, y: 50, width: 1441, height: 292),
        ]),
        (.upperLeft, [
            CGRect(x: 100, y: 489, width: 720, height: 438),
            CGRect(x: 100, y: 489, width: 960, height: 438),
            CGRect(x: 100, y: 489, width: 480, height: 438),
        ]),
        (.lowerLeft, [
            CGRect(x: 100, y: 50, width: 720, height: 438),
            CGRect(x: 100, y: 50, width: 960, height: 438),
            CGRect(x: 100, y: 50, width: 480, height: 438),
        ]),
        (.upperRight, [
            CGRect(x: 820, y: 489, width: 720, height: 438),
            CGRect(x: 581, y: 489, width: 960, height: 438),
            CGRect(x: 1061, y: 489, width: 480, height: 438),
        ]),
        (.lowerRight, [
            CGRect(x: 820, y: 50, width: 720, height: 438),
            CGRect(x: 581, y: 50, width: 960, height: 438),
            CGRect(x: 1061, y: 50, width: 480, height: 438),
        ]),
    ])
    func repeatedUseCyclesThroughSizes(action: WindowAction, expected: [CGRect]) {
        var current = window
        for frame in expected + [expected[0]] {
            current = apply(action, current)
            #expect(current == frame)
        }
    }

    @Test func nextThirdWalksColumnsThenRows() {
        let expected = [
            CGRect(x: 100, y: 50, width: 480, height: 877),
            CGRect(x: 580, y: 50, width: 480, height: 877),
            CGRect(x: 1060, y: 50, width: 480, height: 877),
            CGRect(x: 100, y: 635, width: 1441, height: 292),
            CGRect(x: 100, y: 343, width: 1441, height: 292),
            CGRect(x: 100, y: 51, width: 1441, height: 292),
        ]
        var current = window
        for frame in expected + [expected[0]] {
            current = apply(.nextThird, current)
            #expect(current == frame)
        }
        for frame in expected.reversed() {
            current = apply(.previousThird, current)
            #expect(current == frame)
        }
    }

    @Test func largerAndSmallerKeepTheCenter() {
        #expect(apply(.larger, window) == CGRect(x: 285, y: 185, width: 530, height: 430))
        #expect(apply(.smaller, window) == CGRect(x: 315, y: 215, width: 470, height: 370))
    }

    @Test func resizingKeepsTouchingEdgesPinned() {
        let left = CGRect(x: 100, y: 50, width: 720, height: 877)
        #expect(apply(.smaller, left) == CGRect(x: 100, y: 50, width: 690, height: 877))
        let right = CGRect(x: 821, y: 50, width: 720, height: 877)
        #expect(apply(.larger, right) == CGRect(x: 791, y: 50, width: 750, height: 877))
    }

    @Test func shrinkingAFullscreenWindowShrinksAllSides() {
        #expect(apply(.smaller, screen) == CGRect(x: 115, y: 65, width: 1411, height: 847))
        #expect(apply(.larger, screen) == screen)
    }

    @Test func smallerStopsAtAQuarterOfTheScreen() {
        let small = CGRect(x: 300, y: 200, width: 390, height: 400)
        #expect(apply(.smaller, small) == small)
    }

    @Test(arguments: [WindowAction.nextDisplay, .previousDisplay])
    func displayMovesCenterOrFill(action: WindowAction) {
        #expect(apply(action, window) == apply(.center, window))
        #expect(apply(action, CGRect(x: 0, y: 0, width: 2000, height: 400)) == screen)
    }

    @Test(arguments: [WindowAction.undo, .redo])
    func historyActionsHaveNoFrame(action: WindowAction) {
        #expect(LayoutEngine.frame(for: action, window: window, screen: screen) == nil)
    }
}
