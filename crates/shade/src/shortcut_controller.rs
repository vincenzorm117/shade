use crate::settings::Settings;
use block2::RcBlock;
use hotkey_kit::{HotKeyCenter, KeyCombo, ShortcutStore};
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{
    NSRunningApplication, NSWorkspace, NSWorkspaceApplicationKey, NSWorkspaceDidActivateApplicationNotification,
};
use objc2_foundation::{
    NSBundle, NSNotification, NSSearchPathDirectory, NSSearchPathDomainMask, NSSearchPathForDirectoriesInDomains,
    NSTimer,
};
use shade_core::{AppExclusions, WindowAction};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::path::PathBuf;
use std::ptr::NonNull;
use std::rc::Rc;
use unified_log::Logger;

const PAUSE_DURATION: f64 = 60.0 * 60.0;

/// Owns the keyboard shortcuts: which are assigned, where they are saved and when they are active.
pub struct ShortcutController {
    shortcuts: RefCell<HashMap<WindowAction, KeyCombo>>,
    /// Whether the user turned shortcuts off for an hour.
    is_paused: Cell<bool>,
    exclusions: RefCell<AppExclusions>,
    hot_keys: RefCell<HotKeyCenter<WindowAction>>,
    store: ShortcutStore<WindowAction>,
    settings: Settings,
    pause_timer: RefCell<Option<Retained<NSTimer>>>,
    active_app_id: RefCell<Option<String>>,
    activation_observer: RefCell<Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>>,
    observers: RefCell<Vec<Rc<dyn Fn()>>>,
    log: Logger,
}

impl ShortcutController {
    pub fn default_shortcuts() -> HashMap<WindowAction, KeyCombo> {
        let combo = |action: WindowAction| KeyCombo::parse(action.default_shortcut()).map(|combo| (action, combo));
        WindowAction::ALL.into_iter().filter_map(combo).collect()
    }

    /// A controller for the shortcuts in `~/Library/Application Support/Shade/Shortcuts.json`.
    pub fn new(mtm: MainThreadMarker, settings: Settings, perform: impl Fn(WindowAction) + 'static) -> Rc<Self> {
        Self::with_file(mtm, settings, application_support_directory().join("Shade/Shortcuts.json"), perform)
    }

    /// A controller for the shortcuts in the file at `path`.
    pub fn with_file(
        mtm: MainThreadMarker,
        settings: Settings,
        path: PathBuf,
        perform: impl Fn(WindowAction) + 'static,
    ) -> Rc<Self> {
        let bundle_id = NSBundle::mainBundle().bundleIdentifier().map(|id| id.to_string());
        // Shade's own windows need the keyboard for recording shortcuts.
        let built_in = settings.excluded_apps().into_iter().chain(bundle_id.clone());
        let controller = Rc::new(Self {
            shortcuts: RefCell::default(),
            is_paused: Cell::new(false),
            exclusions: RefCell::new(AppExclusions::new(built_in, settings.disabled_apps())),
            hot_keys: RefCell::new(HotKeyCenter::new(mtm, perform)),
            store: ShortcutStore::new(path, |action| action.raw_value().to_owned(), WindowAction::from_raw_value),
            settings,
            pause_timer: RefCell::default(),
            active_app_id: RefCell::default(),
            activation_observer: RefCell::default(),
            observers: RefCell::default(),
            log: Logger::new(bundle_id.as_deref().unwrap_or("Shade"), "Shortcuts"),
        });

        let workspace = NSWorkspace::sharedWorkspace();
        *controller.active_app_id.borrow_mut() = workspace.frontmostApplication().and_then(|app| bundle_id_of(&app));
        controller.update_suspension();
        match controller.store.load(&Self::default_shortcuts()) {
            Ok(shortcuts) => controller.apply(shortcuts),
            Err(error) => {
                let path = controller.store.path().display();
                controller.log.error(&format!("Can't read {path}, using the defaults: {error}"));
                controller.apply(Self::default_shortcuts());
            }
        }

        let weak = Rc::downgrade(&controller);
        let observer = RcBlock::new(move |notification: NonNull<NSNotification>| {
            // SAFETY: The notification is valid for the duration of the call.
            let notification = unsafe { notification.as_ref() };
            if let Some(controller) = weak.upgrade() {
                controller.app_did_activate(notification);
            }
        });
        // SAFETY: Without a queue, the block runs where the notification is posted, which
        // for the workspace's notifications is the main thread.
        *controller.activation_observer.borrow_mut() = Some(unsafe {
            workspace.notificationCenter().addObserverForName_object_queue_usingBlock(
                Some(NSWorkspaceDidActivateApplicationNotification),
                None,
                None,
                &observer,
            )
        });
        controller
    }

    pub fn shortcuts(&self) -> HashMap<WindowAction, KeyCombo> {
        self.shortcuts.borrow().clone()
    }

    pub fn shortcut(&self, action: WindowAction) -> Option<KeyCombo> {
        self.shortcuts.borrow().get(&action).copied()
    }

    pub fn is_paused(&self) -> bool {
        self.is_paused.get()
    }

    pub fn exclusions(&self) -> AppExclusions {
        self.exclusions.borrow().clone()
    }

    /// Has `observer` called whenever the shortcuts or the pause have changed.
    pub fn observe(&self, observer: impl Fn() + 'static) {
        self.observers.borrow_mut().push(Rc::new(observer));
    }

    fn notify(&self) {
        let observers = self.observers.borrow().clone();
        for observer in observers {
            observer();
        }
    }

    // Assigning

    pub fn set_shortcut(&self, combo: Option<KeyCombo>, action: WindowAction) {
        let mut updated = self.shortcuts();
        match combo {
            Some(combo) => drop(updated.insert(action, combo)),
            None => drop(updated.remove(&action)),
        }
        self.apply(updated);
        self.save();
    }

    pub fn restore_defaults(&self) {
        self.apply(Self::default_shortcuts());
        self.save();
    }

    fn apply(&self, updated: HashMap<WindowAction, KeyCombo>) {
        {
            let mut hot_keys = self.hot_keys.borrow_mut();
            // Clear first, so that a combo moving between actions is never registered twice.
            for action in WindowAction::ALL {
                if hot_keys.get(&action) != updated.get(&action).copied() {
                    hot_keys.set(action, None);
                }
            }
            for action in WindowAction::ALL {
                hot_keys.set(action, updated.get(&action).copied());
            }
        }
        *self.shortcuts.borrow_mut() = updated;
        self.notify();
    }

    fn save(&self) {
        if let Err(error) = self.store.save(&self.shortcuts.borrow(), WindowAction::ALL) {
            self.log.error(&format!("Can't save shortcuts: {error}"));
        }
    }

    // Turning off

    pub fn toggle_pause(self: &Rc<Self>) {
        if let Some(timer) = self.pause_timer.take() {
            timer.invalidate();
        }
        self.is_paused.set(!self.is_paused.get());
        if self.is_paused.get() {
            let weak = Rc::downgrade(self);
            let pause_did_end = RcBlock::new(move |_: NonNull<NSTimer>| {
                if let Some(controller) = weak.upgrade().filter(|controller| controller.is_paused.get()) {
                    controller.toggle_pause();
                }
            });
            // SAFETY: The block isn't sendable, but the timer fires on the run loop it is
            // scheduled on, which is this thread's.
            *self.pause_timer.borrow_mut() = Some(unsafe {
                NSTimer::scheduledTimerWithTimeInterval_repeats_block(PAUSE_DURATION, false, &pause_did_end)
            });
        }
        self.update_suspension();
        self.notify();
    }

    pub fn toggle_disabled(&self, app_id: &str) {
        self.exclusions.borrow_mut().toggle_disabled(app_id);
        // The set is ordered, so the apps are saved sorted.
        let disabled: Vec<String> = self.exclusions.borrow().disabled_by_user().iter().cloned().collect();
        self.settings.set_disabled_apps(&disabled);
        self.update_suspension();
    }

    fn app_did_activate(&self, notification: &NSNotification) {
        let app = notification
            .userInfo()
            // SAFETY: The key is a valid constant.
            .and_then(|info| info.objectForKey(unsafe { NSWorkspaceApplicationKey }))
            .and_then(|app| app.downcast::<NSRunningApplication>().ok());
        *self.active_app_id.borrow_mut() = app.and_then(|app| bundle_id_of(&app));
        self.update_suspension();
    }

    fn update_suspension(&self) {
        let is_allowed = self.exclusions.borrow().allows_shortcuts(self.active_app_id.borrow().as_deref());
        self.hot_keys.borrow_mut().set_suspended(self.is_paused.get() || !is_allowed);
    }
}

impl Drop for ShortcutController {
    fn drop(&mut self) {
        if let Some(timer) = self.pause_timer.take() {
            timer.invalidate();
        }
        if let Some(observer) = self.activation_observer.take() {
            let center = NSWorkspace::sharedWorkspace().notificationCenter();
            // SAFETY: The observer came from the notification center it is removed from.
            let _: () = unsafe { msg_send![&center, removeObserver: &*observer] };
        }
    }
}

fn bundle_id_of(app: &NSRunningApplication) -> Option<String> {
    app.bundleIdentifier().map(|id| id.to_string())
}

/// `~/Library/Application Support`
fn application_support_directory() -> PathBuf {
    let directories = NSSearchPathForDirectoriesInDomains(
        NSSearchPathDirectory::ApplicationSupportDirectory,
        NSSearchPathDomainMask::UserDomainMask,
        true,
    );
    PathBuf::from(directories.firstObject().expect("every user has an Application Support folder").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_action_has_a_usable_default() {
        let defaults = ShortcutController::default_shortcuts();
        for action in WindowAction::ALL {
            assert!(defaults.get(&action).is_some_and(KeyCombo::is_usable_as_shortcut), "{action:?}");
        }
        assert!(application_support_directory().ends_with("Library/Application Support"));
    }
}
