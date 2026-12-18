use objc2_foundation::{NSBundle, NSString};
use shade_core::WindowAction;

/// The text for `key` in the user's language, from the app's `Localizable.strings`, or
/// `key` itself, which is the English text.
pub fn localized(key: &str) -> String {
    NSBundle::mainBundle().localizedStringForKey_value_table(&NSString::from_str(key), None, None).to_string()
}

/// The text for `key`, with `argument` in the place of its `%@`.
pub fn localized_with(key: &str, argument: &str) -> String {
    localized(key).replacen("%@", argument, 1)
}

/// The action's title in the user's language.
pub fn localized_title(action: WindowAction) -> String {
    localized(action.title())
}

/// The app's version as people know it, like `1.2`.
pub fn short_version() -> String {
    NSBundle::mainBundle()
        .objectForInfoDictionaryKey(&NSString::from_str("CFBundleShortVersionString"))
        .and_then(|version| version.downcast::<NSString>().ok())
        .map_or("–".to_owned(), |version| version.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn texts_without_a_translation_stay_as_they_are() {
        // Tests run outside of the app's bundle, where there are no translations.
        assert_eq!(localized("Quit Shade"), "Quit Shade");
        assert_eq!(localized_with("for %@", "Finder"), "for Finder");
        assert_eq!(localized_with("for %@", "100%@"), "for 100%@");
        assert_eq!(localized_title(WindowAction::ALL[0]), WindowAction::ALL[0].title());
        assert_eq!(short_version(), "–");
    }
}
