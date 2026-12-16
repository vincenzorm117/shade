/// A bounded, linear undo history: a list of states and a cursor on the current one.
///
/// Recording after an undo discards the undone states. Once `capacity` is reached, the
/// oldest state is dropped.
public struct UndoHistory<State> {
    public let capacity: Int
    private var states: [State] = []
    private var cursor = -1

    public init(capacity: Int = 50) {
        precondition(capacity > 0)
        self.capacity = capacity
    }

    public var isEmpty: Bool { states.isEmpty }
    public var current: State? { states.indices.contains(cursor) ? states[cursor] : nil }

    public mutating func record(_ state: State) {
        states.removeSubrange((cursor + 1)...)
        states.append(state)
        if states.count > capacity {
            states.removeFirst(states.count - capacity)
        }
        cursor = states.count - 1
    }

    /// Steps back and returns the state to restore, or `nil` at the oldest state.
    public mutating func undo() -> State? {
        guard cursor > 0 else { return nil }
        cursor -= 1
        return states[cursor]
    }

    /// Steps forward and returns the state to restore, or `nil` at the newest state.
    public mutating func redo() -> State? {
        guard cursor + 1 < states.count else { return nil }
        cursor += 1
        return states[cursor]
    }
}

extension UndoHistory: Sendable where State: Sendable {}
