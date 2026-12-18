use std::collections::BTreeSet;

/// The apps in which shortcuts are turned off, identified by bundle ID.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppExclusions {
    built_in: BTreeSet<String>,
    disabled_by_user: BTreeSet<String>,
}

impl AppExclusions {
    pub fn new(
        built_in: impl IntoIterator<Item = impl Into<String>>,
        disabled_by_user: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        Self {
            built_in: built_in.into_iter().map(Into::into).collect(),
            disabled_by_user: disabled_by_user.into_iter().map(Into::into).collect(),
        }
    }

    /// Apps that never get shortcuts. The user can't change these from the menu.
    pub fn built_in(&self) -> &BTreeSet<String> {
        &self.built_in
    }

    /// Apps the user has disabled shortcuts for, in alphabetical order.
    pub fn disabled_by_user(&self) -> &BTreeSet<String> {
        &self.disabled_by_user
    }

    pub fn allows_shortcuts(&self, bundle_id: Option<&str>) -> bool {
        let Some(bundle_id) = bundle_id else { return true };
        !self.built_in.contains(bundle_id) && !self.disabled_by_user.contains(bundle_id)
    }

    pub fn toggle_disabled(&mut self, bundle_id: &str) {
        if !self.disabled_by_user.remove(bundle_id) {
            self.disabled_by_user.insert(bundle_id.to_owned());
        }
    }
}
