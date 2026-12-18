use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AllocAnyThread, MainThreadMarker};
use objc2_foundation::{NSArray, NSDictionary, NSNumber, NSString, NSUserDefaults};

const SHOWS_STATUS_ITEM: &str = "StatusItemEnabled";
const SUPPRESSES_BACKGROUND_ALERT: &str = "BackgroundAlertSuppressed";
const EXCLUDED_APPS: &str = "ExcludedApplications";
const DISABLED_APPS: &str = "DisabledApplications";

/// Shade's preferences, stored in the app's own defaults domain.
/// Keyboard shortcuts are kept separately, in a `ShortcutStore`.
#[derive(Clone)]
pub struct Settings {
    defaults: Retained<NSUserDefaults>,
}

impl Settings {
    pub fn new(_mtm: MainThreadMarker) -> Self {
        Self::with_defaults(NSUserDefaults::standardUserDefaults())
    }

    /// Settings in a domain other than the app's, for trying things out.
    pub fn in_suite(name: &str, _mtm: MainThreadMarker) -> Option<Self> {
        let defaults = NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&NSString::from_str(name)))?;
        Some(Self::with_defaults(defaults))
    }

    fn with_defaults(defaults: Retained<NSUserDefaults>) -> Self {
        let excluded = strings(&["com.adobe.Photoshop", "com.valvesoftware.steam"]);
        let disabled = strings(&[]);
        let registered: [(&str, &AnyObject); 4] = [
            (SHOWS_STATUS_ITEM, &NSNumber::new_bool(true)),
            (SUPPRESSES_BACKGROUND_ALERT, &NSNumber::new_bool(false)),
            (EXCLUDED_APPS, &excluded),
            (DISABLED_APPS, &disabled),
        ];
        let keys: Vec<_> = registered.iter().map(|(key, _)| NSString::from_str(key)).collect();
        let keys: Vec<&NSString> = keys.iter().map(|key| &**key).collect();
        let values: Vec<&AnyObject> = registered.iter().map(|(_, value)| *value).collect();
        // SAFETY: The values are property list objects.
        unsafe { defaults.registerDefaults(&NSDictionary::from_slices(&keys, &values)) };
        Self { defaults }
    }

    pub fn shows_status_item(&self) -> bool {
        self.defaults.boolForKey(&NSString::from_str(SHOWS_STATUS_ITEM))
    }

    pub fn set_shows_status_item(&self, shows: bool) {
        self.defaults.setBool_forKey(shows, &NSString::from_str(SHOWS_STATUS_ITEM));
    }

    /// Whether the user chose not to be warned again about running without a menu.
    pub fn suppresses_background_alert(&self) -> bool {
        self.defaults.boolForKey(&NSString::from_str(SUPPRESSES_BACKGROUND_ALERT))
    }

    pub fn set_suppresses_background_alert(&self, suppresses: bool) {
        self.defaults.setBool_forKey(suppresses, &NSString::from_str(SUPPRESSES_BACKGROUND_ALERT));
    }

    /// Bundle IDs of apps that need the keyboard for themselves. Has no UI; change it with
    /// `defaults write`.
    pub fn excluded_apps(&self) -> Vec<String> {
        self.string_array(EXCLUDED_APPS)
    }

    /// Bundle IDs of the apps the user disabled shortcuts for.
    pub fn disabled_apps(&self) -> Vec<String> {
        self.string_array(DISABLED_APPS)
    }

    pub fn set_disabled_apps(&self, apps: &[String]) {
        let apps: Vec<&str> = apps.iter().map(String::as_str).collect();
        // SAFETY: An array of strings is a property list object.
        unsafe { self.defaults.setObject_forKey(Some(&strings(&apps)), &NSString::from_str(DISABLED_APPS)) };
    }

    fn string_array(&self, key: &str) -> Vec<String> {
        let array = self.defaults.stringArrayForKey(&NSString::from_str(key));
        array.map_or(Vec::new(), |array| array.iter().map(|string| string.to_string()).collect())
    }
}

fn strings(strings: &[&str]) -> Retained<NSArray<NSString>> {
    let strings: Vec<_> = strings.iter().map(|string| NSString::from_str(string)).collect();
    NSArray::from_retained_slice(&strings)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Settings in a domain of their own, which is removed again when dropped.
    struct Scratch {
        settings: Settings,
        suite: Retained<NSString>,
    }

    impl Scratch {
        fn new(name: &str) -> Self {
            let suite = NSString::from_str(&format!("shade-tests-{name}-{}", std::process::id()));
            let defaults = NSUserDefaults::initWithSuiteName(NSUserDefaults::alloc(), Some(&suite)).unwrap();
            Self { settings: Settings::with_defaults(defaults), suite }
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            self.settings.defaults.removePersistentDomainForName(&self.suite);
        }
    }

    #[test]
    fn starts_with_the_registered_defaults() {
        let scratch = Scratch::new("defaults");
        assert!(scratch.settings.shows_status_item());
        assert!(!scratch.settings.suppresses_background_alert());
        assert_eq!(scratch.settings.excluded_apps(), ["com.adobe.Photoshop", "com.valvesoftware.steam"]);
        assert!(scratch.settings.disabled_apps().is_empty());
    }

    #[test]
    fn keeps_what_is_set() {
        let scratch = Scratch::new("set");
        scratch.settings.set_shows_status_item(false);
        scratch.settings.set_suppresses_background_alert(true);
        scratch.settings.set_disabled_apps(&["com.apple.finder".to_owned(), "com.apple.Terminal".to_owned()]);
        assert!(!scratch.settings.shows_status_item());
        assert!(scratch.settings.suppresses_background_alert());
        assert_eq!(scratch.settings.disabled_apps(), ["com.apple.finder", "com.apple.Terminal"]);

        // Values of the wrong type read as if there were none, as before.
        let key = NSString::from_str(EXCLUDED_APPS);
        unsafe { scratch.settings.defaults.setObject_forKey(Some(&NSString::from_str("Photoshop")), &key) };
        assert!(scratch.settings.excluded_apps().is_empty());
    }
}
