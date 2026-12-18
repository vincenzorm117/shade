use hotkey_kit::{KeyCombo, ShortcutStore};
use serde_json::Value;
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Action {
    Open,
    Save,
    Quit,
}

impl Action {
    const ALL: [Action; 3] = [Action::Open, Action::Save, Action::Quit];

    fn name(&self) -> String {
        format!("{self:?}").to_lowercase()
    }

    fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }
}

fn combo(text: &str) -> KeyCombo {
    KeyCombo::parse(text).unwrap()
}

fn defaults() -> HashMap<Action, KeyCombo> {
    HashMap::from([(Action::Open, combo("cmd+o")), (Action::Save, combo("cmd+s")), (Action::Quit, combo("cmd+q"))])
}

/// A path in a folder of its own that doesn't exist yet.
fn temporary_path(file: &str) -> PathBuf {
    static COUNT: AtomicUsize = AtomicUsize::new(0);
    let folder = format!("hotkey-kit-tests-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
    std::env::temp_dir().join(folder).join(file)
}

fn store() -> ShortcutStore<Action> {
    ShortcutStore::new(temporary_path("Shortcuts.json"), Action::name, Action::named)
}

fn write(store: &ShortcutStore<Action>, text: &str) {
    fs::create_dir_all(store.path().parent().unwrap()).unwrap();
    fs::write(store.path(), text).unwrap();
}

#[test]
fn defaults_apply_without_a_file() {
    assert_eq!(store().load(&defaults()).unwrap(), defaults());
}

#[test]
fn saved_choices_including_cleared_ones_round_trip() {
    let store = store();
    let shortcuts = HashMap::from([(Action::Open, combo("ctrl+alt+left")), (Action::Quit, combo("f5"))]);
    store.save(&shortcuts, Action::ALL).unwrap();
    assert_eq!(store.load(&defaults()).unwrap(), shortcuts);
    assert!(fs::read_to_string(store.path()).unwrap().contains(r#""save" : null"#));
}

#[test]
fn unknown_invalid_and_missing_entries_fall_back() {
    let store = store();
    write(&store, r#"{ "open": "nonsense", "save": "cmd+d", "launch": "cmd+l" }"#);
    let mut expected = defaults();
    expected.insert(Action::Save, combo("cmd+d"));
    assert_eq!(store.load(&defaults()).unwrap(), expected);
}

#[test]
fn broken_files_are_reported() {
    let store = store();
    write(&store, "{ not json");
    assert!(store.load(&defaults()).is_err());
}

#[test]
fn saving_keeps_symlinks() {
    let store = store();
    let real = temporary_path("Real.json");
    fs::create_dir_all(real.parent().unwrap()).unwrap();
    fs::write(&real, "{}").unwrap();
    fs::create_dir_all(store.path().parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&real, store.path()).unwrap();
    store.save(&defaults(), Action::ALL).unwrap();
    let through_real = ShortcutStore::new(&real, Action::name, Action::named);
    assert_eq!(through_real.load(&HashMap::new()).unwrap(), defaults());
    assert_eq!(fs::read_link(store.path()).unwrap(), real);
}

#[test]
fn saving_follows_relative_links_and_links_to_folders() {
    let store = store();
    let folder = store.path().parent().unwrap();
    fs::create_dir_all(folder.join("dotfiles/shade")).unwrap();
    fs::create_dir_all(folder.join("dotfiles/other")).unwrap();
    // The link leads through another link, to dotfiles/shade, and from there to its sibling.
    std::os::unix::fs::symlink("dotfiles/other", folder.join("link")).unwrap();
    std::os::unix::fs::symlink("./link/../shade/Shortcuts.json", store.path()).unwrap();
    store.save(&defaults(), Action::ALL).unwrap();
    assert!(fs::symlink_metadata(store.path()).unwrap().is_symlink());
    assert!(fs::symlink_metadata(folder.join("dotfiles/shade/Shortcuts.json")).unwrap().is_file());
    assert_eq!(store.load(&HashMap::new()).unwrap(), defaults());
    // Nothing else is left behind.
    assert_eq!(fs::read_dir(folder.join("dotfiles/shade")).unwrap().count(), 1);
}

#[test]
fn saving_creates_missing_folders_and_replaces_the_file() {
    let store = ShortcutStore::new(temporary_path("a/b/Shortcuts.json"), Action::name, Action::named);
    store.save(&defaults(), Action::ALL).unwrap();
    store.save(&HashMap::new(), [Action::Quit]).unwrap();
    assert_eq!(fs::read_to_string(store.path()).unwrap(), "{\n  \"quit\" : null\n}");
}

// Golden data

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/shortcut-store.json")).unwrap()
}

/// A store for any names, as in the golden data.
fn named_store() -> ShortcutStore<String> {
    ShortcutStore::new(temporary_path("Shortcuts.json"), String::clone, |name| Some(name.to_owned()))
}

fn combos(value: &Value) -> HashMap<String, KeyCombo> {
    value.as_object().unwrap().iter().map(|(name, text)| (name.clone(), combo(text.as_str().unwrap()))).collect()
}

/// Only the names the Swift app knew are kept when loading.
fn known_store(fixture: &Value) -> ShortcutStore<String> {
    static KNOWN: std::sync::OnceLock<Vec<String>> = std::sync::OnceLock::new();
    KNOWN.get_or_init(|| {
        let ids = fixture["saves"][0]["ids"].as_array().unwrap();
        ids.iter().map(|id| id.as_str().unwrap().to_owned()).collect()
    });
    ShortcutStore::new(temporary_path("Shortcuts.json"), String::clone, |name| {
        KNOWN.get().unwrap().iter().find(|known| *known == name).cloned()
    })
}

#[test]
fn files_load_as_in_swift() {
    let fixture = fixture();
    let defaults = combos(&fixture["defaults"]);
    assert_eq!(defaults.len(), 18);
    let cases = fixture["loads"].as_array().unwrap();
    assert_eq!(cases.len(), 115);
    for case in cases {
        let bytes: Vec<u8> =
            case["bytes"].as_array().unwrap().iter().map(|byte| byte.as_u64().unwrap() as u8).collect();
        let store = known_store(&fixture);
        fs::create_dir_all(store.path().parent().unwrap()).unwrap();
        fs::write(store.path(), bytes).unwrap();
        let expected = case.get("shortcuts").map(combos);
        assert_eq!(store.load(&defaults).ok(), expected, "{}", case["description"]);
    }
}

#[test]
fn files_are_written_as_in_swift() {
    let fixture = fixture();
    let cases = fixture["saves"].as_array().unwrap();
    assert_eq!(cases.len(), 6);
    for case in cases {
        let store = named_store();
        let ids = case["ids"].as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned());
        store.save(&combos(&case["shortcuts"]), ids).unwrap();
        assert_eq!(fs::read_to_string(store.path()).unwrap(), case["text"].as_str().unwrap());
    }
}
