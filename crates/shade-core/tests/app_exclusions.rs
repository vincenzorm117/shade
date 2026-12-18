use shade_core::AppExclusions;

#[test]
fn toggling_disables_and_reenables() {
    let mut exclusions = AppExclusions::new(["a"], ["b"]);
    assert!(!exclusions.allows_shortcuts(Some("a")));
    assert!(!exclusions.allows_shortcuts(Some("b")));
    assert!(exclusions.allows_shortcuts(Some("c")));
    assert!(exclusions.allows_shortcuts(None));
    exclusions.toggle_disabled("b");
    exclusions.toggle_disabled("c");
    assert!(exclusions.allows_shortcuts(Some("b")));
    assert!(!exclusions.allows_shortcuts(Some("c")));
    assert_eq!(exclusions.disabled_by_user().iter().collect::<Vec<_>>(), ["c"]);
}

#[test]
fn built_in_apps_stay_excluded_whatever_the_user_toggles() {
    let mut exclusions = AppExclusions::new(["a"], Vec::<String>::new());
    exclusions.toggle_disabled("a");
    exclusions.toggle_disabled("a");
    assert!(!exclusions.allows_shortcuts(Some("a")));
    assert!(exclusions.built_in().contains("a"));
}
