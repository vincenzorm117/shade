//! Tests that have to run on the main thread, one after the other.

use hotkey_kit::key::code;
use hotkey_kit::{HotKeyCenter, KeyCombo, KeyComboRecorder, Labels, Modifiers, RecordingSession};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};
use objc2_foundation::{NSPoint, NSString};
use std::cell::Cell;
use std::cell::RefCell;
use std::ffi::{c_ulong, c_void};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::process::ExitCode;
use std::ptr;
use std::rc::Rc;

fn main() -> ExitCode {
    let mtm = MainThreadMarker::new().expect("cargo runs this on the main thread");
    type Test = (&'static str, fn(MainThreadMarker));
    let tests: &[Test] = &[
        (
            "presses_reach_the_handler_unless_suspended_or_cleared",
            presses_reach_the_handler_unless_suspended_or_cleared,
        ),
        ("displays_glyphs_in_mac_order", displays_glyphs_in_mac_order),
        ("usable_combos_are_recorded_once_and_end_the_session", usable_combos_are_recorded_once_and_end_the_session),
        ("plain_keys_are_swallowed_but_not_recorded", plain_keys_are_swallowed_but_not_recorded),
        ("escape_cancels_but_can_be_part_of_a_combo", escape_cancels_but_can_be_part_of_a_combo),
        ("only_clicks_outside_end_the_session", only_clicks_outside_end_the_session),
        ("sessions_report_changes_and_stop_when_dropped", sessions_report_changes_and_stop_when_dropped),
        ("recorder_shows_its_shortcut_or_a_hint", recorder_shows_its_shortcut_or_a_hint),
        ("recorder_leaves_it_to_the_app_to_accept_a_shortcut", recorder_leaves_it_to_the_app_to_accept_a_shortcut),
        ("recorder_hears_the_keys_the_app_is_sent", recorder_hears_the_keys_the_app_is_sent),
    ];
    println!("\nrunning {} tests", tests.len());
    let mut failed = 0;
    for (name, test) in tests {
        let is_ok = catch_unwind(AssertUnwindSafe(|| test(mtm))).is_ok();
        println!("test {name} ... {}", if is_ok { "ok" } else { "FAILED" });
        failed += usize::from(!is_ok);
    }
    let result = if failed == 0 { "ok" } else { "FAILED" };
    println!(
        "\ntest result: {result}. {} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out\n",
        tests.len() - failed
    );
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn combo(text: &str) -> KeyCombo {
    KeyCombo::parse(text).unwrap()
}

// Hotkeys

#[repr(C, packed(2))]
struct EventHotKeyID {
    signature: u32,
    id: u32,
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn GetEventDispatcherTarget() -> *mut c_void;
    fn CreateEvent(
        allocator: *const c_void,
        class: u32,
        kind: u32,
        when: f64,
        attributes: u32,
        event: *mut *mut c_void,
    ) -> i32;
    fn SetEventParameter(event: *mut c_void, name: u32, kind: u32, size: c_ulong, data: *const c_void) -> i32;
    fn SendEventToEventTarget(event: *mut c_void, target: *mut c_void) -> i32;
    fn ReleaseEvent(event: *mut c_void);
}

/// Sends the event that Carbon sends when the hotkey with this number is pressed.
fn press(number: u32) -> i32 {
    let (keyboard_class, hot_key_pressed) = (u32::from_be_bytes(*b"keyb"), 5);
    let (direct_object, hot_key_id_type) = (u32::from_be_bytes(*b"----"), u32::from_be_bytes(*b"hkid"));
    let id = EventHotKeyID { signature: 0x484B_4954, id: number };
    let mut event = ptr::null_mut();
    // SAFETY: The pointers are to variables of the types and sizes the functions are told.
    unsafe {
        CreateEvent(ptr::null(), keyboard_class, hot_key_pressed, 0.0, 0, &mut event);
        SetEventParameter(
            event,
            direct_object,
            hot_key_id_type,
            size_of::<EventHotKeyID>() as _,
            (&raw const id).cast(),
        );
        let status = SendEventToEventTarget(event, GetEventDispatcherTarget());
        ReleaseEvent(event);
        status
    }
}

/// Sends every plausible hotkey number, as real numbers are private.
fn press_all() {
    for number in 1..=50 {
        press(number);
    }
}

fn presses_reach_the_handler_unless_suspended_or_cleared(mtm: MainThreadMarker) {
    let pressed = Rc::new(RefCell::new(Vec::<&str>::new()));
    let sorted = |pressed: &RefCell<Vec<&'static str>>| {
        let mut pressed = pressed.take();
        pressed.sort();
        pressed
    };
    let log = Rc::clone(&pressed);
    let mut center = HotKeyCenter::new(mtm, move |id: &'static str| log.borrow_mut().push(id));
    center.set("a", Some(combo("ctrl+alt+shift+cmd+f18")));
    center.set("b", Some(combo("ctrl+alt+shift+cmd+f19")));
    press_all();
    assert_eq!(sorted(&pressed), ["a", "b"]);

    center.set_suspended(true);
    assert!(center.is_suspended());
    center.set("c", Some(combo("ctrl+alt+shift+cmd+f17")));
    press_all();
    assert!(sorted(&pressed).is_empty());

    center.set_suspended(false);
    center.set("a", None);
    press_all();
    assert_eq!(sorted(&pressed), ["b", "c"]);
    assert_eq!(center.id_using(combo("ctrl+alt+shift+cmd+f19")), Some("b"));
    assert_eq!(center.id_using(combo("ctrl+alt+shift+cmd+f18")), None);
    assert_eq!(center.get(&"c"), Some(combo("ctrl+alt+shift+cmd+f17")));

    // Without the center, nothing is registered any more.
    drop(center);
    press_all();
    assert!(sorted(&pressed).is_empty());
}

// Glyphs

fn displays_glyphs_in_mac_order(mtm: MainThreadMarker) {
    assert_eq!(combo("cmd+shift+alt+ctrl+left").display_string(mtm), "⌃⌥⇧⌘←");
    assert_eq!(combo("f1").display_string(mtm), "F1");
    assert_eq!(combo("alt+cmd+left").menu_key_equivalent(mtm), "\u{F702}");
    assert_eq!(combo("f3").menu_key_equivalent(mtm), "\u{F706}");
    // Whatever the layout, a letter key shows something.
    assert!(!combo("cmd+key#0").display_string(mtm).ends_with('?'));
    assert_eq!(combo("cmd+key#200").display_string(mtm), "⌘?");
}

// Recording

fn key_event(key_code: u16, flags: NSEventModifierFlags, event_type: NSEventType) -> Retained<NSEvent> {
    let empty = NSString::new();
    NSEvent::keyEventWithType_location_modifierFlags_timestamp_windowNumber_context_characters_charactersIgnoringModifiers_isARepeat_keyCode(
        event_type, NSPoint::ZERO, flags, 0.0, 0, None, &empty, &empty, false, key_code,
    )
    .unwrap()
}

fn key_down(key_code: u16, flags: NSEventModifierFlags) -> Retained<NSEvent> {
    key_event(key_code, flags, NSEventType::KeyDown)
}

fn click() -> Retained<NSEvent> {
    NSEvent::mouseEventWithType_location_modifierFlags_timestamp_windowNumber_context_eventNumber_clickCount_pressure(
        NSEventType::LeftMouseDown,
        NSPoint::ZERO,
        NSEventModifierFlags::empty(),
        0.0,
        0,
        None,
        0,
        1,
        1.0,
    )
    .unwrap()
}

/// A session that is recording, and the combos it has recorded.
fn recording(mtm: MainThreadMarker) -> (RecordingSession, Rc<RefCell<Vec<KeyCombo>>>) {
    let session = RecordingSession::new(mtm);
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&recorded);
    session.start(move |combo| log.borrow_mut().push(combo));
    (session, recorded)
}

fn usable_combos_are_recorded_once_and_end_the_session(mtm: MainThreadMarker) {
    let (session, recorded) = recording(mtm);
    assert!(session.is_recording());
    assert!(!session.handle(&key_event(code::COMMAND, NSEventModifierFlags::Command, NSEventType::FlagsChanged)));
    assert_eq!(session.held_modifiers(), Modifiers::COMMAND);
    let flags = NSEventModifierFlags::Command
        | NSEventModifierFlags::Option
        | NSEventModifierFlags::Function
        | NSEventModifierFlags::NumericPad;
    assert!(session.handle(&key_down(code::LEFT_ARROW, flags)));
    assert_eq!(*recorded.borrow(), [combo("alt+cmd+left")]);
    assert!(!session.is_recording());
    assert!(session.held_modifiers().is_empty());
}

fn plain_keys_are_swallowed_but_not_recorded(mtm: MainThreadMarker) {
    let (session, recorded) = recording(mtm);
    assert!(session.handle(&key_down(code::ANSI_A, NSEventModifierFlags::empty())));
    assert!(session.is_recording());
    session.stop();
    assert!(!session.is_recording());
    assert!(recorded.borrow().is_empty());
}

fn escape_cancels_but_can_be_part_of_a_combo(mtm: MainThreadMarker) {
    let (session, recorded) = recording(mtm);
    assert!(session.handle(&key_down(code::ESCAPE, NSEventModifierFlags::empty())));
    assert!(!session.is_recording());
    assert!(recorded.borrow().is_empty());
    let log = Rc::clone(&recorded);
    session.start(move |combo| log.borrow_mut().push(combo));
    session.handle(&key_down(code::ESCAPE, NSEventModifierFlags::Control));
    assert_eq!(*recorded.borrow(), [combo("ctrl+escape")]);
}

fn only_clicks_outside_end_the_session(mtm: MainThreadMarker) {
    let (session, _) = recording(mtm);
    session.set_pointer_inside(true);
    assert!(!session.handle(&click()));
    assert!(session.is_recording());
    session.set_pointer_inside(false);
    assert!(!session.handle(&click()));
    assert!(!session.is_recording());
}

fn sessions_report_changes_and_stop_when_dropped(mtm: MainThreadMarker) {
    let session = RecordingSession::new(mtm);
    let changes = Rc::new(Cell::new(0));
    let count = Rc::clone(&changes);
    session.set_on_change(move || count.set(count.get() + 1));
    session.start(|_| {});
    assert_eq!(changes.get(), 1);
    session.start(|_| {});
    assert_eq!(changes.get(), 1);
    session.handle(&key_event(code::COMMAND, NSEventModifierFlags::Command, NSEventType::FlagsChanged));
    assert_eq!(changes.get(), 2);
    session.stop();
    assert_eq!(changes.get(), 3);
    session.stop();
    assert_eq!(changes.get(), 3);
    // Dropped while recording, a session mustn't leave system shortcuts paused.
    session.start(|_| {});
    drop(session);
}

// The recorder control

fn recorder_shows_its_shortcut_or_a_hint(mtm: MainThreadMarker) {
    let recorder = KeyComboRecorder::new(mtm, None, Labels::default(), |_| {}, || {});
    assert_eq!(recorder.text(), "Click to record");
    assert_eq!(recorder.badge_label(), None);

    recorder.start_recording();
    assert_eq!(recorder.text(), "Enter shortcut");
    assert_eq!(recorder.badge_label(), Some("Stop recording"));
    let flags = NSEventModifierFlags::Command | NSEventModifierFlags::Shift;
    recorder.session().handle(&key_event(code::COMMAND, flags, NSEventType::FlagsChanged));
    assert_eq!(recorder.text(), "⇧⌘");
    recorder.session().handle(&key_down(code::ESCAPE, NSEventModifierFlags::empty()));
    assert_eq!(recorder.text(), "Click to record");

    recorder.set_combo(Some(combo("ctrl+alt+f1")));
    assert_eq!(recorder.text(), "⌃⌥F1");
    assert_eq!(recorder.badge_label(), Some("Clear shortcut"));
    recorder.start_recording();
    assert_eq!(recorder.text(), "Enter shortcut");
    assert_eq!(recorder.badge_label(), Some("Use existing"));
    recorder.reset();
    assert!(!recorder.session().is_recording());
    assert_eq!(recorder.text(), "⌃⌥F1");
}

fn recorder_leaves_it_to_the_app_to_accept_a_shortcut(mtm: MainThreadMarker) {
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let cleared = Rc::new(Cell::new(0));
    let (log, count) = (Rc::clone(&recorded), Rc::clone(&cleared));
    let recorder = KeyComboRecorder::new(
        mtm,
        Some(combo("alt+cmd+c")),
        Labels::default(),
        move |combo| log.borrow_mut().push(combo),
        move || count.set(count.get() + 1),
    );
    recorder.start_recording();
    recorder.session().handle(&key_down(code::ANSI_F, NSEventModifierFlags::Command | NSEventModifierFlags::Option));
    assert_eq!(*recorded.borrow(), [combo("alt+cmd+f")]);
    // Nobody set the new shortcut, so the control still shows the one it has.
    assert!(!recorder.session().is_recording());
    assert_eq!(recorder.combo(), Some(combo("alt+cmd+c")));
    assert_eq!(cleared.get(), 0);
}

fn recorder_hears_the_keys_the_app_is_sent(mtm: MainThreadMarker) {
    let recorded = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&recorded);
    let recorder =
        KeyComboRecorder::new(mtm, None, Labels::default(), move |combo| log.borrow_mut().push(combo), || {});
    let app = NSApplication::sharedApplication(mtm);

    // Not recording, keys go where they always go.
    app.sendEvent(&key_down(code::F5, NSEventModifierFlags::Control));
    assert!(recorded.borrow().is_empty());

    recorder.start_recording();
    app.sendEvent(&key_event(code::COMMAND, NSEventModifierFlags::Control, NSEventType::FlagsChanged));
    assert_eq!(recorder.text(), "⌃");
    app.sendEvent(&key_down(code::F5, NSEventModifierFlags::Control));
    assert_eq!(*recorded.borrow(), [combo("ctrl+f5")]);
    assert!(!recorder.session().is_recording());

    // A click anywhere but on the control ends a recording.
    recorder.start_recording();
    app.sendEvent(&click());
    assert!(!recorder.session().is_recording());
    assert_eq!(recorded.borrow().len(), 1);
}
