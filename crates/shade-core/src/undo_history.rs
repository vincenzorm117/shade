/// A bounded, linear undo history: a list of states and a cursor on the current one.
///
/// Recording after an undo discards the undone states. Once `capacity` is reached, the
/// oldest state is dropped.
#[derive(Clone, Debug)]
pub struct UndoHistory<State> {
    capacity: usize,
    states: Vec<State>,
    /// The index of the current state. Means nothing while there are no states.
    cursor: usize,
}

impl<State> UndoHistory<State> {
    pub const DEFAULT_CAPACITY: usize = 50;

    /// Panics if `capacity` is zero.
    pub fn with_capacity(capacity: usize) -> Self {
        assert!(capacity > 0);
        Self { capacity, states: Vec::new(), cursor: 0 }
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.states.is_empty()
    }

    pub fn current(&self) -> Option<&State> {
        self.states.get(self.cursor)
    }

    pub fn record(&mut self, state: State) {
        self.states.truncate(self.cursor + 1);
        self.states.push(state);
        if self.states.len() > self.capacity {
            self.states.drain(..self.states.len() - self.capacity);
        }
        self.cursor = self.states.len() - 1;
    }

    /// Steps back and returns the state to restore, or `None` at the oldest state.
    pub fn undo(&mut self) -> Option<&State> {
        if self.cursor == 0 {
            return None;
        }
        self.cursor -= 1;
        self.states.get(self.cursor)
    }

    /// Steps forward and returns the state to restore, or `None` at the newest state.
    pub fn redo(&mut self) -> Option<&State> {
        if self.cursor + 1 >= self.states.len() {
            return None;
        }
        self.cursor += 1;
        self.states.get(self.cursor)
    }
}

impl<State> Default for UndoHistory<State> {
    fn default() -> Self {
        Self::with_capacity(Self::DEFAULT_CAPACITY)
    }
}
