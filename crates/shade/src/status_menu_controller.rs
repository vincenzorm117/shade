use crate::localization::{localized, localized_title, localized_with, short_version};
use crate::shortcut_controller::ShortcutController;
use crate::status_icon::status_item_image;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSControlStateValueOff, NSControlStateValueOn, NSEventModifierFlags, NSMenu, NSMenuDelegate,
    NSMenuItem, NSSquareStatusItemLength, NSStatusBar, NSStatusItem, NSWorkspace,
};
use objc2_foundation::{NSArray, NSObject, NSObjectProtocol, NSString};
use shade_core::{Section, WindowAction};
use std::cell::RefCell;
use std::rc::Rc;

pub struct Ivars {
    shortcuts: Rc<ShortcutController>,
    perform: Box<dyn Fn(WindowAction)>,
    show_preferences: Box<dyn Fn()>,
    menu: Retained<NSMenu>,
    action_items: RefCell<Vec<(WindowAction, Retained<NSMenuItem>)>>,
    pause_item: Retained<NSMenuItem>,
    disable_for_app_item: Retained<NSMenuItem>,
    status_item: RefCell<Option<Retained<NSStatusItem>>>,
}

define_class!(
    /// The menu bar item and its menu.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeStatusMenuController"]
    #[ivars = Ivars]
    pub struct StatusMenuController;

    impl StatusMenuController {
        #[unsafe(method(performAction:))]
        fn perform_action(&self, sender: &NSMenuItem) {
            // An action item's tag is the action's place among all actions.
            let Some(action) = usize::try_from(sender.tag()).ok().and_then(|index| WindowAction::ALL.get(index)) else {
                return;
            };
            (self.ivars().perform)(*action);
        }

        #[unsafe(method(togglePause:))]
        fn toggle_pause(&self, _sender: Option<&AnyObject>) {
            self.ivars().shortcuts.toggle_pause();
        }

        #[unsafe(method(toggleDisabledForApp:))]
        fn toggle_disabled_for_app(&self, sender: &NSMenuItem) {
            let Some(id) = sender.representedObject().and_then(|id| id.downcast::<NSString>().ok()) else { return };
            self.ivars().shortcuts.toggle_disabled(&id.to_string());
        }

        #[unsafe(method(openPreferences:))]
        fn open_preferences(&self, _sender: Option<&AnyObject>) {
            (self.ivars().show_preferences)();
        }

        #[unsafe(method(showAbout:))]
        fn show_about(&self, _sender: Option<&AnyObject>) {
            let app = NSApplication::sharedApplication(self.mtm());
            #[allow(deprecated)]
            app.activateIgnoringOtherApps(true);
            app.orderFrontStandardAboutPanel(None);
        }
    }

    unsafe impl NSObjectProtocol for StatusMenuController {}

    unsafe impl NSMenuDelegate for StatusMenuController {
        /// Brings everything up to date right before the menu opens, including key names, which
        /// depend on the current keyboard layout.
        #[unsafe(method(menuNeedsUpdate:))]
        fn menu_needs_update(&self, _menu: &NSMenu) {
            let ivars = self.ivars();
            for (action, item) in ivars.action_items.borrow().iter() {
                let combo = ivars.shortcuts.shortcut(*action);
                let key_equivalent = combo.map_or(String::new(), |combo| combo.menu_key_equivalent(self.mtm()));
                item.setKeyEquivalent(&NSString::from_str(&key_equivalent));
                let flags = combo.map_or(0, |combo| combo.modifiers.event_flags());
                item.setKeyEquivalentModifierMask(NSEventModifierFlags(flags));
            }

            let state = |is_on: bool| if is_on { NSControlStateValueOn } else { NSControlStateValueOff };
            ivars.pause_item.setState(state(ivars.shortcuts.is_paused()));

            let app = NSWorkspace::sharedWorkspace().frontmostApplication();
            let id = app.as_ref().and_then(|app| app.bundleIdentifier());
            // SAFETY: The item's own action reads the object back as the string it is.
            unsafe { ivars.disable_for_app_item.setRepresentedObject(id.as_deref().map(|id| id as &AnyObject)) };
            let name = app.as_ref().and_then(|app| app.localizedName());
            let exclusions = ivars.shortcuts.exclusions();
            match (name, id.map(|id| id.to_string())) {
                (Some(name), Some(id)) if !exclusions.built_in().contains(&id) => {
                    ivars.disable_for_app_item.setHidden(false);
                    let title = localized_with("for %@", &name.to_string());
                    ivars.disable_for_app_item.setTitle(&NSString::from_str(&title));
                    ivars.disable_for_app_item.setState(state(exclusions.disabled_by_user().contains(&id)));
                }
                _ => ivars.disable_for_app_item.setHidden(true),
            }
        }
    }
);

impl StatusMenuController {
    pub fn new(
        mtm: MainThreadMarker,
        shortcuts: Rc<ShortcutController>,
        perform: impl Fn(WindowAction) + 'static,
        show_preferences: impl Fn() + 'static,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            shortcuts,
            perform: Box::new(perform),
            show_preferences: Box::new(show_preferences),
            menu: NSMenu::new(mtm),
            action_items: RefCell::default(),
            pause_item: NSMenuItem::new(mtm),
            disable_for_app_item: NSMenuItem::new(mtm),
            status_item: RefCell::default(),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), init] };
        this.build_menu();
        this
    }

    /// The menu that the menu bar item opens.
    pub fn menu(&self) -> &NSMenu {
        &self.ivars().menu
    }

    pub fn is_visible(&self) -> bool {
        self.ivars().status_item.borrow().is_some()
    }

    pub fn set_visible(&self, is_visible: bool) {
        if is_visible == self.is_visible() {
            return;
        }
        let ivars = self.ivars();
        if is_visible {
            let item = NSStatusBar::systemStatusBar().statusItemWithLength(NSSquareStatusItemLength);
            if let Some(button) = item.button(self.mtm()) {
                button.setImage(Some(&status_item_image()));
                button.setToolTip(Some(&NSString::from_str(&format!("Shade {}", short_version()))));
            }
            item.setMenu(Some(&ivars.menu));
            *ivars.status_item.borrow_mut() = Some(item);
        } else if let Some(item) = ivars.status_item.take() {
            NSStatusBar::systemStatusBar().removeStatusItem(&item);
        }
    }

    // Building

    fn build_menu(&self) {
        let mtm = self.mtm();
        let ivars = self.ivars();
        let menu = &ivars.menu;
        menu.setDelegate(Some(ProtocolObject::from_ref(self)));
        menu.addItem(&self.item(&localized("About Shade"), sel!(showAbout:)));
        menu.addItem(&NSMenuItem::separatorItem(mtm));

        let disable_item = NSMenuItem::new(mtm);
        disable_item.setTitle(&NSString::from_str(&localized("Disable")));
        disable_item.setSubmenu(Some(&self.build_disable_menu()));
        menu.addItem(&disable_item);
        menu.addItem(&NSMenuItem::separatorItem(mtm));

        menu.addItem(&self.item(&localized("Preferences…"), sel!(openPreferences:)));

        for section in Section::ALL {
            menu.addItem(&NSMenuItem::separatorItem(mtm));
            for action in section.actions() {
                let item = self.item(&localized_title(action), sel!(performAction:));
                let index = WindowAction::ALL.iter().position(|other| *other == action).expect("ALL has every action");
                item.setTag(index as isize);
                // Shortcuts are tied to physical keys, so macOS mustn't remap them.
                item.setAllowsAutomaticKeyEquivalentLocalization(false);
                item.setAllowsAutomaticKeyEquivalentMirroring(false);
                menu.addItem(&item);
                ivars.action_items.borrow_mut().push((action, item));
            }
        }
        menu.addItem(&NSMenuItem::separatorItem(mtm));

        let quit_item = self.item(&localized("Quit Shade"), sel!(terminate:));
        // SAFETY: The app implements `terminate:`.
        unsafe { quit_item.setTarget(Some(&NSApplication::sharedApplication(mtm))) };
        menu.addItem(&quit_item);
    }

    fn build_disable_menu(&self) -> Retained<NSMenu> {
        let ivars = self.ivars();
        let submenu = NSMenu::new(self.mtm());
        ivars.pause_item.setTitle(&NSString::from_str(&localized("for an hour")));
        // SAFETY: This object implements both actions, with the items as their senders.
        unsafe {
            ivars.pause_item.setAction(Some(sel!(togglePause:)));
            ivars.pause_item.setTarget(Some(self));
            ivars.disable_for_app_item.setAction(Some(sel!(toggleDisabledForApp:)));
            ivars.disable_for_app_item.setTarget(Some(self));
        }
        submenu.setItemArray(&NSArray::from_slice(&[&*ivars.pause_item, &*ivars.disable_for_app_item]));
        submenu
    }

    /// A menu item that sends `action` to this object.
    fn item(&self, title: &str, action: Sel) -> Retained<NSMenuItem> {
        // SAFETY: This object implements the actions that its items are given.
        unsafe {
            let item = NSMenuItem::initWithTitle_action_keyEquivalent(
                NSMenuItem::alloc(self.mtm()),
                &NSString::from_str(title),
                Some(action),
                &NSString::new(),
            );
            item.setTarget(Some(self));
            item
        }
    }
}
