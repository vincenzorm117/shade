//! Tests of the app's parts that have to run on the main thread, one after the other.

use hotkey_kit::{KeyCombo, KeyComboRecorder};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, msg_send};
use objc2_app_kit::{
    NSApplication, NSApplicationActivationPolicy, NSBackingStoreType, NSControlStateValueOff, NSControlStateValueOn,
    NSEventMask, NSMenu, NSRunningApplication, NSView, NSWindow, NSWindowStyleMask, NSWorkspace,
};
use objc2_foundation::{NSDate, NSDefaultRunLoopMode, NSPoint, NSRect, NSSize, NSString, NSUserDefaults};
use shade::preferences::{PreferencesModel, preferences_view};
use shade::settings::Settings;
use shade::shortcut_controller::ShortcutController;
use shade::status_menu_controller::StatusMenuController;
use shade::window_controller::WindowController;
use shade_core::{WindowAction, layout_engine};
use std::cell::{Cell, RefCell};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;
use window_kit::{Rect, ScreenGeometry};

fn main() -> ExitCode {
    let mtm = MainThreadMarker::new().expect("cargo runs this on the main thread");
    type Test = (&'static str, fn(MainThreadMarker));
    let tests: &[Test] = &[
        ("shortcuts_start_with_the_defaults_and_are_saved", shortcuts_start_with_the_defaults_and_are_saved),
        ("shortcuts_are_read_from_their_file", shortcuts_are_read_from_their_file),
        ("shortcuts_can_be_turned_off", shortcuts_can_be_turned_off),
        ("menu_lists_everything_in_order", menu_lists_everything_in_order),
        ("menu_shows_the_shortcuts_and_the_pause", menu_shows_the_shortcuts_and_the_pause),
        ("preferences_show_a_recorder_for_every_action", preferences_show_a_recorder_for_every_action),
        ("moves_a_real_window", moves_a_real_window),
    ];
    println!("\nrunning {} tests", tests.len());
    let mut failed = 0;
    for (name, test) in tests {
        let is_ok = catch_unwind(AssertUnwindSafe(|| test(mtm))).is_ok();
        println!("test {name} ... {}", if is_ok { "ok" } else { "FAILED" });
        failed += usize::from(!is_ok);
    }
    let result = if failed == 0 { "ok" } else { "FAILED" };
    let passed = tests.len() - failed;
    println!("\ntest result: {result}. {passed} passed; {failed} failed; 0 ignored; 0 measured; 0 filtered out\n");
    if failed == 0 { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}

fn combo(text: &str) -> KeyCombo {
    KeyCombo::parse(text).unwrap()
}

/// A folder and a settings domain of its own for a test, both removed again when dropped.
struct Scratch {
    folder: PathBuf,
    suite: String,
    settings: Settings,
}

impl Scratch {
    fn new(name: &str, mtm: MainThreadMarker) -> Self {
        let suite = format!("shade-tests-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(&suite);
        fs::create_dir_all(&folder).unwrap();
        Self { folder, settings: Settings::in_suite(&suite, mtm).unwrap(), suite }
    }

    fn file(&self) -> PathBuf {
        self.folder.join("Shortcuts.json")
    }

    /// A controller for the shortcuts in the folder.
    fn controller(&self, mtm: MainThreadMarker) -> Rc<ShortcutController> {
        ShortcutController::with_file(mtm, self.settings.clone(), self.file(), |_| {})
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.folder);
        NSUserDefaults::standardUserDefaults().removePersistentDomainForName(&NSString::from_str(&self.suite));
    }
}

// Shortcuts

fn shortcuts_start_with_the_defaults_and_are_saved(mtm: MainThreadMarker) {
    let scratch = Scratch::new("defaults", mtm);
    let shortcuts = scratch.controller(mtm);
    assert_eq!(shortcuts.shortcuts(), ShortcutController::default_shortcuts());
    assert_eq!(shortcuts.shortcut(WindowAction::Center), Some(combo("alt+cmd+c")));
    assert!(!scratch.file().exists());

    let changes = Rc::new(Cell::new(0));
    let count = Rc::clone(&changes);
    shortcuts.observe(move || count.set(count.get() + 1));
    shortcuts.set_shortcut(Some(combo("ctrl+alt+shift+cmd+f16")), WindowAction::Center);
    shortcuts.set_shortcut(None, WindowAction::Undo);
    assert_eq!(changes.get(), 2);
    assert_eq!(shortcuts.shortcut(WindowAction::Center), Some(combo("ctrl+alt+shift+cmd+f16")));
    assert_eq!(shortcuts.shortcut(WindowAction::Undo), None);

    let saved = fs::read_to_string(scratch.file()).unwrap();
    assert!(saved.starts_with("{\n  \"MakeLarger\" : \"ctrl+alt+shift+right\",\n"), "{saved}");
    assert!(saved.contains("  \"MoveToCenter\" : \"ctrl+alt+shift+cmd+f16\",\n"), "{saved}");
    assert!(saved.ends_with("  \"RedoLastMove\" : \"alt+shift+cmd+z\",\n  \"UndoLastMove\" : null\n}"), "{saved}");

    // What was saved is what the next launch starts with.
    drop(shortcuts);
    let shortcuts = scratch.controller(mtm);
    assert_eq!(shortcuts.shortcut(WindowAction::Center), Some(combo("ctrl+alt+shift+cmd+f16")));
    assert_eq!(shortcuts.shortcut(WindowAction::Undo), None);
    assert_eq!(shortcuts.shortcut(WindowAction::Redo), Some(combo("alt+shift+cmd+z")));

    shortcuts.restore_defaults();
    assert_eq!(shortcuts.shortcuts(), ShortcutController::default_shortcuts());
    assert!(fs::read_to_string(scratch.file()).unwrap().ends_with("  \"UndoLastMove\" : \"alt+cmd+z\"\n}"));
}

fn shortcuts_are_read_from_their_file(mtm: MainThreadMarker) {
    let scratch = Scratch::new("file", mtm);
    fs::write(
        scratch.file(),
        r#"{"MoveToCenter": "ctrl+alt+shift+cmd+f15", "RedoLastMove": null, "Unknown": "cmd+a"}"#,
    )
    .unwrap();
    let shortcuts = scratch.controller(mtm);
    assert_eq!(shortcuts.shortcut(WindowAction::Center), Some(combo("ctrl+alt+shift+cmd+f15")));
    assert_eq!(shortcuts.shortcut(WindowAction::Redo), None);
    assert_eq!(shortcuts.shortcut(WindowAction::Undo), Some(combo("alt+cmd+z")));
    drop(shortcuts);

    // A file that can't be read leaves the defaults, and stays as it is.
    fs::write(scratch.file(), "{ this isn't JSON").unwrap();
    let shortcuts = scratch.controller(mtm);
    assert_eq!(shortcuts.shortcuts(), ShortcutController::default_shortcuts());
    assert_eq!(fs::read_to_string(scratch.file()).unwrap(), "{ this isn't JSON");
}

fn shortcuts_can_be_turned_off(mtm: MainThreadMarker) {
    let scratch = Scratch::new("off", mtm);
    let shortcuts = scratch.controller(mtm);
    assert!(!shortcuts.is_paused());
    shortcuts.toggle_pause();
    assert!(shortcuts.is_paused());
    shortcuts.toggle_pause();
    assert!(!shortcuts.is_paused());

    assert!(shortcuts.exclusions().built_in().contains("com.adobe.Photoshop"));
    shortcuts.toggle_disabled("com.example.b");
    shortcuts.toggle_disabled("com.example.a");
    assert_eq!(scratch.settings.disabled_apps(), ["com.example.a", "com.example.b"]);
    assert!(!shortcuts.exclusions().allows_shortcuts(Some("com.example.a")));
    shortcuts.toggle_disabled("com.example.b");
    assert_eq!(scratch.settings.disabled_apps(), ["com.example.a"]);
}

// The status menu

fn status_menu(scratch: &Scratch, mtm: MainThreadMarker) -> (Rc<ShortcutController>, Retained<StatusMenuController>) {
    let shortcuts = scratch.controller(mtm);
    let menu = StatusMenuController::new(mtm, Rc::clone(&shortcuts), |_| {}, || {});
    (shortcuts, menu)
}

fn update(controller: &StatusMenuController) {
    let menu: &NSMenu = controller.menu();
    // What AppKit does right before the menu opens.
    let _: () = unsafe { msg_send![controller, menuNeedsUpdate: menu] };
}

fn menu_lists_everything_in_order(mtm: MainThreadMarker) {
    let scratch = Scratch::new("menu", mtm);
    let (_shortcuts, controller) = status_menu(&scratch, mtm);
    update(&controller);
    let titles: Vec<String> = controller
        .menu()
        .itemArray()
        .iter()
        .map(|item| if item.isSeparatorItem() { "-".to_owned() } else { item.title().to_string() })
        .collect();
    let expected = [
        "About Shade",
        "-",
        "Disable",
        "-",
        "Preferences…",
        "-",
        "Center",
        "Fullscreen",
        "-",
        "Left Half",
        "Right Half",
        "Top Half",
        "Bottom Half",
        "-",
        "Upper Left",
        "Lower Left",
        "Upper Right",
        "Lower Right",
        "-",
        "Next Display",
        "Previous Display",
        "-",
        "Next Third",
        "Previous Third",
        "-",
        "Make Larger",
        "Make Smaller",
        "-",
        "Undo",
        "Redo",
        "-",
        "Quit Shade",
    ];
    assert_eq!(titles, expected);

    let disable = controller.menu().itemWithTitle(&NSString::from_str("Disable")).unwrap().submenu().unwrap();
    assert_eq!(disable.numberOfItems(), 2);
    assert_eq!(disable.itemAtIndex(0).unwrap().title().to_string(), "for an hour");

    assert!(!controller.is_visible());
}

fn menu_shows_the_shortcuts_and_the_pause(mtm: MainThreadMarker) {
    let scratch = Scratch::new("menu-state", mtm);
    let (shortcuts, controller) = status_menu(&scratch, mtm);
    shortcuts.set_shortcut(None, WindowAction::Fullscreen);
    update(&controller);
    let item = |title: &str| controller.menu().itemWithTitle(&NSString::from_str(title)).unwrap();
    assert_eq!(item("Left Half").keyEquivalent().to_string(), "\u{F702}");
    let flags = combo("alt+cmd+left").modifiers.event_flags();
    assert_eq!(item("Left Half").keyEquivalentModifierMask().0, flags);
    assert!(!item("Left Half").allowsAutomaticKeyEquivalentLocalization());
    assert!(!item("Left Half").allowsAutomaticKeyEquivalentMirroring());
    assert_eq!(item("Fullscreen").keyEquivalent().to_string(), "");
    assert_eq!(item("Fullscreen").keyEquivalentModifierMask().0, 0);

    let pause = item("Disable").submenu().unwrap().itemAtIndex(0).unwrap();
    assert_eq!(pause.state(), NSControlStateValueOff);
    let _: () = unsafe { msg_send![&controller, togglePause: None::<&AnyObject>] };
    update(&controller);
    assert_eq!(pause.state(), NSControlStateValueOn);
    assert!(shortcuts.is_paused());
    shortcuts.toggle_pause();
    update(&controller);
    assert_eq!(pause.state(), NSControlStateValueOff);
}

// Preferences

fn recorders(view: &NSView, found: &mut Vec<Retained<KeyComboRecorder>>) {
    for subview in view.subviews().iter() {
        match subview.downcast::<KeyComboRecorder>() {
            Ok(recorder) => found.push(recorder),
            Err(subview) => recorders(&subview, found),
        }
    }
}

fn preferences_show_a_recorder_for_every_action(mtm: MainThreadMarker) {
    let scratch = Scratch::new("preferences", mtm);
    let shortcuts = scratch.controller(mtm);
    let shown = Rc::new(RefCell::new(Vec::new()));
    let log = Rc::clone(&shown);
    let model = PreferencesModel::new(mtm, Rc::clone(&shortcuts), scratch.settings.clone(), move |is_shown| {
        log.borrow_mut().push(is_shown)
    });
    assert!(model.shows_status_item());

    let view = preferences_view(mtm, &model);
    assert_eq!(view.fittingSize().width, 660.0);
    let mut found = Vec::new();
    recorders(&view, &mut found);
    // The left card, then the right one, each from the top.
    let texts: Vec<String> = found.iter().map(|recorder| recorder.text()).collect();
    let expected = [
        "⌥⌘C",
        "⌥⌘F",
        "⌥⌘←",
        "⌥⌘→",
        "⌥⌘↑",
        "⌥⌘↓",
        "⌃⌘←",
        "⌃⇧⌘←",
        "⌃⌘→",
        "⌃⇧⌘→",
        "⌃⌥⌘→",
        "⌃⌥⌘←",
        "⌃⌥→",
        "⌃⌥←",
        "⌃⌥⇧→",
        "⌃⌥⇧←",
        "⌥⌘Z",
        "⌥⇧⌘Z",
    ];
    assert_eq!(texts, expected);

    // The recorders follow the shortcuts, whoever changes them.
    shortcuts.set_shortcut(None, WindowAction::Center);
    assert_eq!(found[0].text(), "Click to record");
    shortcuts.restore_defaults();
    assert_eq!(found[0].text(), "⌥⌘C");

    // Going back to the menu bar needs no confirmation.
    scratch.settings.set_shows_status_item(false);
    let model = PreferencesModel::new(mtm, shortcuts, scratch.settings.clone(), |_| {});
    assert!(!model.shows_status_item());
    model.set_shows_status_item(true);
    assert!(model.shows_status_item());
    assert!(scratch.settings.shows_status_item());
    assert!(shown.borrow().is_empty());
}

// Windows

/// Lets the app handle its events for a moment, which is when windows and activation settle.
fn handle_events(app: &NSApplication, seconds: f64) {
    let until = NSDate::dateWithTimeIntervalSinceNow(seconds);
    // SAFETY: The mode is a valid constant.
    while let Some(event) = unsafe {
        app.nextEventMatchingMask_untilDate_inMode_dequeue(NSEventMask::Any, Some(&until), NSDefaultRunLoopMode, true)
    } {
        app.sendEvent(&event);
    }
}

fn frame_of(window: &NSWindow) -> Rect {
    let frame = window.frame();
    Rect::new(frame.origin.x, frame.origin.y, frame.size.width, frame.size.height)
}

fn is_close(a: Rect, b: Rect) -> bool {
    let close = |a: f64, b: f64| (a - b).abs() <= 1.0;
    close(a.origin.x, b.origin.x)
        && close(a.origin.y, b.origin.y)
        && close(a.size.width, b.size.width)
        && close(a.size.height, b.size.height)
}

/// Performs actions on a window of this program, which the Accessibility API allows without
/// the user's permission. This takes the place of the frontmost app for a few seconds, so it
/// only runs where `SHADE_TEST_REAL_WINDOWS` is set.
fn moves_a_real_window(mtm: MainThreadMarker) {
    if std::env::var_os("SHADE_TEST_REAL_WINDOWS").is_none() {
        return println!("    (skipped without SHADE_TEST_REAL_WINDOWS)");
    }
    let app = NSApplication::sharedApplication(mtm);
    app.setActivationPolicy(NSApplicationActivationPolicy::Accessory);
    app.finishLaunching();
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Resizable;
    let content = NSRect::new(NSPoint::new(300.0, 300.0), NSSize::new(500.0, 400.0));
    // SAFETY: The window isn't released when closed, which is set right below.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            content,
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.makeKeyAndOrderFront(None);
    #[allow(deprecated)]
    app.activateIgnoringOtherApps(true);
    let me = NSRunningApplication::currentApplication();
    let is_frontmost = || NSWorkspace::sharedWorkspace().frontmostApplication().is_some_and(|front| front == me);
    for _ in 0..20 {
        handle_events(&app, 0.25);
        if is_frontmost() && window.isKeyWindow() {
            break;
        }
    }
    assert!(is_frontmost() && window.isKeyWindow(), "the test's window didn't come to the front");

    let controller = WindowController::new(mtm);
    let geometry = ScreenGeometry::current(mtm);
    let screen = geometry.screen_containing(frame_of(&window)).expect("the window is on a screen").visible_frame;
    let start = frame_of(&window);

    use WindowAction::*;
    let actions = [
        LeftHalf,
        LeftHalf,
        LeftHalf,
        RightHalf,
        RightHalf,
        TopHalf,
        BottomHalf,
        BottomHalf,
        UpperLeft,
        UpperLeft,
        LowerLeft,
        UpperRight,
        LowerRight,
        LowerRight,
        Center,
        Fullscreen,
        NextThird,
        NextThird,
        NextThird,
        NextThird,
        PreviousThird,
        Smaller,
        Smaller,
        Larger,
        Center,
    ];
    let mut frames = vec![start];
    for action in actions {
        let current = frame_of(&window);
        // Where the tested rules put the window, in the same coordinates as the window's own.
        let expected = layout_engine::frame(action, current, screen).filter(|expected| *expected != current);
        controller.perform(action);
        handle_events(&app, 0.05);
        let moved = frame_of(&window);
        match expected {
            Some(expected) => {
                assert!(is_close(moved, expected), "{action:?} from {current:?}: {moved:?}, not {expected:?}");
                frames.push(moved);
            }
            None => assert!(is_close(moved, current), "{action:?} moved the window from {current:?} to {moved:?}"),
        }
    }
    assert!(frames.len() > 15, "most actions move the window: {}", frames.len());

    // Back through everything, and forward again.
    for expected in frames.iter().rev().skip(1) {
        controller.perform(Undo);
        handle_events(&app, 0.02);
        assert!(is_close(frame_of(&window), *expected), "undo: {:?}, not {expected:?}", frame_of(&window));
    }
    assert!(is_close(frame_of(&window), start));
    for expected in frames.iter().skip(1) {
        controller.perform(Redo);
        handle_events(&app, 0.02);
        assert!(is_close(frame_of(&window), *expected), "redo: {:?}, not {expected:?}", frame_of(&window));
    }

    // The other display, if there is one.
    if geometry.screens().len() > 1 {
        controller.perform(NextDisplay);
        handle_events(&app, 0.05);
        let other = geometry.screen_containing(frame_of(&window)).expect("the window is on a screen").visible_frame;
        assert!(other != screen, "the window stayed on its display");
        controller.perform(PreviousDisplay);
        handle_events(&app, 0.05);
        let back = geometry.screen_containing(frame_of(&window)).expect("the window is on a screen").visible_frame;
        assert!(back == screen, "the window didn't come back to its display");
    }
    window.close();
}
