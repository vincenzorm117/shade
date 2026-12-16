import Testing
@testable import ShadeCore

@Suite struct UndoHistoryTests {
    @Test func emptyHistoryHasNothingToRestore() {
        var history = UndoHistory<Int>()
        #expect(history.isEmpty)
        #expect(history.current == nil)
        #expect(history.undo() == nil)
        #expect(history.redo() == nil)
    }

    @Test func undoAndRedoWalkTheStates() {
        var history = UndoHistory<Int>()
        (1...3).forEach { history.record($0) }
        #expect(history.undo() == 2)
        #expect(history.undo() == 1)
        #expect(history.undo() == nil)
        #expect(history.current == 1)
        #expect(history.redo() == 2)
        #expect(history.redo() == 3)
        #expect(history.redo() == nil)
        #expect(history.current == 3)
    }

    @Test func recordingAfterUndoDropsUndoneStates() {
        var history = UndoHistory<Int>()
        (1...3).forEach { history.record($0) }
        _ = history.undo()
        history.record(9)
        #expect(history.redo() == nil)
        #expect(history.undo() == 2)
    }

    @Test func oldestStatesAreDroppedAtCapacity() {
        var history = UndoHistory<Int>(capacity: 50)
        (1...60).forEach { history.record($0) }
        var last: Int?
        var steps = 0
        while let state = history.undo() { last = state; steps += 1 }
        #expect(steps == 49)
        #expect(last == 11)
    }
}
