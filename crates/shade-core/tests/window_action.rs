use hotkey_kit::KeyCombo;
use shade_core::{Section, WindowAction};
use std::collections::HashSet;

#[test]
fn sections_cover_every_action_in_menu_order() {
    let actions: Vec<WindowAction> = Section::ALL.into_iter().flat_map(Section::actions).collect();
    assert_eq!(actions, WindowAction::ALL);
    assert_eq!(WindowAction::ALL.len(), 18);
}

#[test]
fn titles_and_default_shortcuts_are_unique() {
    assert_eq!(WindowAction::ALL.map(WindowAction::title).into_iter().collect::<HashSet<_>>().len(), 18);
    assert_eq!(WindowAction::ALL.map(WindowAction::default_shortcut).into_iter().collect::<HashSet<_>>().len(), 18);
}

#[test]
fn default_shortcuts_are_valid() {
    for action in WindowAction::ALL {
        let combo = KeyCombo::parse(action.default_shortcut()).unwrap();
        assert!(combo.is_usable_as_shortcut());
        assert_eq!(combo.to_string(), action.default_shortcut());
    }
}

#[test]
fn raw_values_round_trip() {
    for action in WindowAction::ALL {
        assert_eq!(WindowAction::from_raw_value(action.raw_value()), Some(action));
    }
    assert_eq!(WindowAction::from_raw_value("movetocenter"), None);
}

/// Raw values are in people's shortcut files, so a change here loses their shortcuts.
#[test]
fn raw_values_are_the_ones_swift_saved() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("fixtures/layout.json")).unwrap();
    let saved: Vec<&str> = fixture["actions"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
    assert_eq!(saved, WindowAction::ALL.map(WindowAction::raw_value));
}
