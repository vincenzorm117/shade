use crate::settings::Settings;
use crate::shortcut_controller::ShortcutController;
use crate::status_menu_controller::StatusMenuController;
use crate::window_controller::WindowController;
use objc2::rc::Retained;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::NSApplicationDelegate;
use objc2_foundation::{NSNotification, NSObject, NSObjectProtocol};
use std::cell::OnceCell;
use std::rc::Rc;

pub struct Ivars {
    settings: Settings,
    windows: Rc<WindowController>,
    status_menu: OnceCell<Retained<StatusMenuController>>,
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
            let status_menu = StatusMenuController::new(mtm, shortcuts, move |action| windows.perform(action), || {});
            status_menu.set_visible(ivars.settings.shows_status_item());
            assert!(ivars.status_menu.set(status_menu).is_ok(), "the app finishes launching once");
        }
    }
);

impl AppDelegate {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            settings: Settings::new(mtm),
            windows: Rc::new(WindowController::new(mtm)),
            status_menu: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }
}
