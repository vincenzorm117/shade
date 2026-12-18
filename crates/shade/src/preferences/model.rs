use crate::settings::Settings;
use crate::shortcut_controller::ShortcutController;
use crate::{alerts, login_item};
use hotkey_kit::{KeyCombo, system_hot_keys};
use objc2::MainThreadMarker;
use objc2_app_kit::NSAlert;
use shade_core::WindowAction;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// What the preferences window shows and does.
pub struct PreferencesModel {
    mtm: MainThreadMarker,
    shortcuts: Rc<ShortcutController>,
    settings: Settings,
    set_status_item_visible: Box<dyn Fn(bool)>,
    opens_at_login: Cell<bool>,
    shows_status_item: Cell<bool>,
    observers: RefCell<Vec<Rc<dyn Fn()>>>,
}

impl PreferencesModel {
    pub fn new(
        mtm: MainThreadMarker,
        shortcuts: Rc<ShortcutController>,
        settings: Settings,
        set_status_item_visible: impl Fn(bool) + 'static,
    ) -> Rc<Self> {
        let model = Rc::new(Self {
            mtm,
            shortcuts,
            shows_status_item: Cell::new(settings.shows_status_item()),
            settings,
            set_status_item_visible: Box::new(set_status_item_visible),
            opens_at_login: Cell::new(false),
            observers: RefCell::default(),
        });
        model.refresh();
        model
    }

    pub fn shortcuts(&self) -> &Rc<ShortcutController> {
        &self.shortcuts
    }

    pub fn opens_at_login(&self) -> bool {
        self.opens_at_login.get()
    }

    pub fn shows_status_item(&self) -> bool {
        self.shows_status_item.get()
    }

    /// Has `observer` called whenever the options may have changed.
    pub fn observe(&self, observer: impl Fn() + 'static) {
        self.observers.borrow_mut().push(Rc::new(observer));
    }

    fn notify(&self) {
        let observers = self.observers.borrow().clone();
        for observer in observers {
            observer();
        }
    }

    /// Picks up changes made elsewhere, such as in System Settings › Login Items.
    pub fn refresh(&self) {
        self.opens_at_login.set(login_item::is_enabled(self.mtm));
        self.notify();
    }

    // Shortcuts

    pub fn record(&self, combo: KeyCombo, action: WindowAction) {
        let is_taken =
            self.shortcuts.shortcuts().iter().any(|(other, assigned)| *other != action && *assigned == combo);
        if is_taken {
            alerts::shortcut_in_use(combo, self.mtm);
        } else if system_hot_keys::contains(combo) {
            alerts::shortcut_in_use_by_system(combo, self.mtm);
        } else {
            self.shortcuts.set_shortcut(Some(combo), action);
        }
    }

    pub fn restore_defaults(&self) {
        if alerts::confirm_restoring_defaults(self.mtm) {
            self.shortcuts.restore_defaults();
        }
    }

    // Options

    pub fn set_opens_at_login(&self, is_enabled: bool) {
        if let Err(error) = login_item::set_enabled(is_enabled, self.mtm) {
            NSAlert::alertWithError(&error, self.mtm).runModal();
        }
        self.refresh();
    }

    pub fn set_shows_status_item(&self, is_shown: bool) {
        if is_shown == self.shows_status_item.get() {
            return;
        }
        if !is_shown && !self.settings.suppresses_background_alert() {
            let answer = alerts::confirm_running_in_background(self.mtm);
            self.settings.set_suppresses_background_alert(answer.is_confirmed && answer.is_suppressed);
            if !answer.is_confirmed {
                // Lets the control go back to what is still true.
                return self.notify();
            }
        }
        self.shows_status_item.set(is_shown);
        self.settings.set_shows_status_item(is_shown);
        (self.set_status_item_visible)(is_shown);
        self.notify();
    }
}
