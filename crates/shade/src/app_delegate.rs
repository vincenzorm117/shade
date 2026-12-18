use crate::accessibility_prompt::AccessibilityPrompt;
use crate::localization::localized;
use crate::preferences::{PreferencesModel, PreferencesWindowController};
use crate::settings::Settings;
use crate::shortcut_controller::ShortcutController;
use crate::status_menu_controller::StatusMenuController;
use crate::window_controller::WindowController;
use objc2::rc::{Retained, Weak};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSApplicationDelegate, NSMenu, NSMenuItem};
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol, NSString};
use std::cell::OnceCell;
use std::rc::Rc;

pub struct Ivars {
    settings: Settings,
    windows: Rc<WindowController>,
    accessibility_prompt: Rc<AccessibilityPrompt>,
    status_menu: OnceCell<Retained<StatusMenuController>>,
    preferences: OnceCell<PreferencesWindowController>,
}

define_class!(
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeAppDelegate"]
    #[ivars = Ivars]
    pub struct AppDelegate;

    unsafe impl NSObjectProtocol for AppDelegate {}

    unsafe impl NSApplicationDelegate for AppDelegate {
        #[unsafe(method(applicationDidFinishLaunching:))]
        fn application_did_finish_launching(&self, _notification: &NSNotification) {
            let mtm = self.mtm();
            let ivars = self.ivars();
            let windows = Rc::clone(&ivars.windows);
            let shortcuts = ShortcutController::new(mtm, ivars.settings.clone(), move |action| windows.perform(action));
            let windows = Rc::clone(&ivars.windows);
            let this = Weak::from_retained(&self.retain());
            let status_menu = StatusMenuController::new(
                mtm,
                Rc::clone(&shortcuts),
                move |action| windows.perform(action),
                move || {
                    if let Some(preferences) = this.load().as_deref().and_then(|this| this.ivars().preferences.get()) {
                        preferences.show();
                    }
                },
            );
            status_menu.set_visible(ivars.settings.shows_status_item());

            let menu = status_menu.clone();
            let model = PreferencesModel::new(mtm, shortcuts, ivars.settings.clone(), move |is_visible| {
                menu.set_visible(is_visible)
            });
            let preferences = PreferencesWindowController::new(mtm, model);
            assert!(ivars.status_menu.set(status_menu).is_ok(), "the app finishes launching once");
            assert!(ivars.preferences.set(preferences).is_ok(), "the app finishes launching once");
            NSApplication::sharedApplication(mtm).setMainMenu(Some(&main_menu(mtm)));
            ivars.accessibility_prompt.show_if_needed();
        }

        /// Opening Shade again is the way back in when it runs without a menu.
        #[unsafe(method(applicationShouldHandleReopen:hasVisibleWindows:))]
        fn application_should_handle_reopen(&self, _sender: &NSApplication, _has_visible_windows: bool) -> bool {
            let ivars = self.ivars();
            if let Some(preferences) = ivars.preferences.get() {
                preferences.show();
            }
            ivars.accessibility_prompt.show_if_needed();
            false
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            settings: Settings::new(mtm),
            windows: Rc::new(WindowController::new(mtm)),
            accessibility_prompt: AccessibilityPrompt::new(mtm),
            status_menu: OnceCell::new(),
            preferences: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }
}

/// Never visible, as Shade has no menu bar of its own, but makes ⌘W work in its windows.
fn main_menu(mtm: MainThreadMarker) -> Retained<NSMenu> {
    let window_menu = NSMenu::new(mtm);
    // SAFETY: Without a target, the action goes to the key window, which implements it.
    unsafe {
        window_menu.addItemWithTitle_action_keyEquivalent(
            &NSString::from_str(&localized("Close")),
            Some(sel!(performClose:)),
            &NSString::from_str("w"),
        );
    }
    let main = NSMenu::new(mtm);
    for submenu in [NSMenu::new(mtm), window_menu] {
        let item = NSMenuItem::new(mtm);
        item.setSubmenu(Some(&submenu));
        main.addItem(&item);
    }
    main
}
