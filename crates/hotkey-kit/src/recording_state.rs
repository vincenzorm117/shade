use crate::key::code;
use crate::{KeyCombo, Modifiers};

/// What a shortcut recorder gets to see of the keyboard and the mouse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecorderEvent {
    /// A modifier key went down or up, leaving these held.
    FlagsChanged(Modifiers),
    KeyDown(KeyCombo),
    MouseDown,
}

/// What has to happen after an event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Nothing, or nothing more than the state shows.
    None,
    /// The recording ended with this combo.
    Recorded(KeyCombo),
    /// The key can't be a shortcut by itself, which calls for a beep.
    Rejected,
}

/// The rules of recording a shortcut: what ends it, and with what result.
///
/// Recording ends with Escape, a click outside the control, or a usable key combo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RecordingState {
    is_recording: bool,
    held_modifiers: Modifiers,
    /// Clicks inside are left to the control's own buttons; clicks elsewhere end the recording.
    pub is_pointer_inside: bool,
}

impl RecordingState {
    pub fn is_recording(&self) -> bool {
        self.is_recording
    }

    pub fn held_modifiers(&self) -> Modifiers {
        self.held_modifiers
    }

    /// Returns `false` if a recording was already going on.
    pub fn start(&mut self) -> bool {
        !std::mem::replace(&mut self.is_recording, true)
    }

    /// Returns `false` if there was no recording to end.
    pub fn stop(&mut self) -> bool {
        self.held_modifiers = Modifiers::NONE;
        std::mem::replace(&mut self.is_recording, false)
    }

    /// Returns whether the event was meant for the recorder, in which case nothing else
    /// should get it, and what follows from it.
    pub fn handle(&mut self, event: RecorderEvent) -> (bool, Outcome) {
        match event {
            RecorderEvent::FlagsChanged(modifiers) => {
                self.held_modifiers = modifiers;
                (false, Outcome::None)
            }
            RecorderEvent::KeyDown(combo) => {
                let outcome = if combo == KeyCombo::new(code::ESCAPE, Modifiers::NONE) {
                    self.stop();
                    Outcome::None
                } else if combo.is_usable_as_shortcut() {
                    if self.stop() { Outcome::Recorded(combo) } else { Outcome::None }
                } else {
                    Outcome::Rejected
                };
                (true, outcome)
            }
            RecorderEvent::MouseDown => {
                if !self.is_pointer_inside {
                    self.stop();
                }
                (false, Outcome::None)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(text: &str) -> RecorderEvent {
        RecorderEvent::KeyDown(KeyCombo::parse(text).unwrap())
    }

    fn recording() -> RecordingState {
        let mut state = RecordingState::default();
        assert!(state.start());
        state
    }

    #[test]
    fn usable_combos_are_recorded_once_and_end_the_session() {
        let mut state = recording();
        assert!(state.is_recording());
        assert!(!state.start());
        assert_eq!(state.handle(RecorderEvent::FlagsChanged(Modifiers::COMMAND)), (false, Outcome::None));
        assert_eq!(state.held_modifiers(), Modifiers::COMMAND);
        let combo = KeyCombo::parse("alt+cmd+left").unwrap();
        assert_eq!(state.handle(key("alt+cmd+left")), (true, Outcome::Recorded(combo)));
        assert!(!state.is_recording());
        assert!(state.held_modifiers().is_empty());
        // The session is over, so the same keys record nothing more.
        assert_eq!(state.handle(key("alt+cmd+left")), (true, Outcome::None));
    }

    #[test]
    fn plain_keys_are_swallowed_but_not_recorded() {
        let mut state = recording();
        assert_eq!(state.handle(key("a")), (true, Outcome::Rejected));
        assert!(state.is_recording());
        assert!(state.stop());
        assert!(!state.stop());
    }

    #[test]
    fn escape_cancels_but_can_be_part_of_a_combo() {
        let mut state = recording();
        assert_eq!(state.handle(key("escape")), (true, Outcome::None));
        assert!(!state.is_recording());
        assert!(state.start());
        let combo = KeyCombo::parse("ctrl+escape").unwrap();
        assert_eq!(state.handle(key("ctrl+escape")), (true, Outcome::Recorded(combo)));
    }

    #[test]
    fn only_clicks_outside_end_the_session() {
        let mut state = recording();
        state.is_pointer_inside = true;
        assert_eq!(state.handle(RecorderEvent::MouseDown), (false, Outcome::None));
        assert!(state.is_recording());
        state.is_pointer_inside = false;
        assert_eq!(state.handle(RecorderEvent::MouseDown), (false, Outcome::None));
        assert!(!state.is_recording());
    }
}
