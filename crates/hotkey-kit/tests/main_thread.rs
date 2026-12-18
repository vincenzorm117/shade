//! Tests that have to run on the main thread, one after the other.

use hotkey_kit::{HotKeyCenter, KeyCombo};
use objc2::MainThreadMarker;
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
