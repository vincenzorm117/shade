use shade_core::UndoHistory;

fn recorded(states: std::ops::RangeInclusive<i32>) -> UndoHistory<i32> {
    let mut history = UndoHistory::default();
    states.for_each(|state| history.record(state));
    history
}

#[test]
fn empty_history_has_nothing_to_restore() {
    let mut history = UndoHistory::<i32>::default();
    assert!(history.is_empty());
    assert_eq!(history.current(), None);
    assert_eq!(history.undo(), None);
    assert_eq!(history.redo(), None);
}

#[test]
fn undo_and_redo_walk_the_states() {
    let mut history = recorded(1..=3);
    assert_eq!(history.undo(), Some(&2));
    assert_eq!(history.undo(), Some(&1));
    assert_eq!(history.undo(), None);
    assert_eq!(history.current(), Some(&1));
    assert_eq!(history.redo(), Some(&2));
    assert_eq!(history.redo(), Some(&3));
    assert_eq!(history.redo(), None);
    assert_eq!(history.current(), Some(&3));
}

#[test]
fn recording_after_undo_drops_undone_states() {
    let mut history = recorded(1..=3);
    history.undo();
    history.record(9);
    assert_eq!(history.redo(), None);
    assert_eq!(history.undo(), Some(&2));
}

#[test]
fn oldest_states_are_dropped_at_capacity() {
    let mut history = UndoHistory::with_capacity(50);
    (1..=60).for_each(|state| history.record(state));
    let mut last = None;
    let mut steps = 0;
    while let Some(&state) = history.undo() {
        last = Some(state);
        steps += 1;
    }
    assert_eq!(steps, 49);
    assert_eq!(last, Some(11));
}

#[test]
fn the_default_capacity_is_fifty() {
    assert_eq!(UndoHistory::<i32>::default().capacity(), 50);
}

#[test]
fn a_single_state_can_be_recorded_over_and_over() {
    let mut history = UndoHistory::with_capacity(1);
    history.record(1);
    history.record(2);
    assert_eq!(history.current(), Some(&2));
    assert_eq!(history.undo(), None);
    assert_eq!(history.redo(), None);
}
