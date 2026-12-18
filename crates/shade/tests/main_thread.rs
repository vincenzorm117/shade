//! Tests of the app's parts that have to run on the main thread, one after the other.

use hotkey_kit::{KeyCombo, KeyComboRecorder};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{NSControlStateValueOff, NSControlStateValueOn, NSMenu, NSView};
use objc2_foundation::{NSString, NSUserDefaults};
use shade::preferences::{PreferencesModel, preferences_view};
use shade::settings::Settings;
use shade::shortcut_controller::ShortcutController;
use shade::status_menu_controller::StatusMenuController;
use shade_core::WindowAction;
use std::cell::{Cell, RefCell};
use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;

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
