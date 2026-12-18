use crate::{KeyCombo, carbon};
use objc2::MainThreadMarker;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ffi::c_void;
use std::hash::Hash;
use std::ptr;
use std::rc::Rc;
use unified_log::Logger;

/// Global keyboard shortcuts, each identified by an app-defined `Id` (an enum works well).
///
/// ```no_run
/// # use hotkey_kit::{HotKeyCenter, KeyCombo};
/// # #[derive(Clone, PartialEq, Eq, Hash)] enum Action { Save }
/// # fn perform(_: Action) {}
/// # let mtm = objc2::MainThreadMarker::new().unwrap();
/// let mut hot_keys = HotKeyCenter::new(mtm, |action: Action| perform(action));
/// hot_keys.set(Action::Save, KeyCombo::parse("ctrl+alt+s"));
/// ```
///
/// Shortcuts stay registered for as long as the center exists, except while suspended.
/// Presses arrive on the main thread, where the center lives.
pub struct HotKeyCenter<Id> {
    on_press: Rc<dyn Fn(Id)>,
    combos: HashMap<Id, KeyCombo>,
    registrations: HashMap<Id, HotKeyRegistration>,
    is_suspended: bool,
}

impl<Id: Clone + Eq + Hash + 'static> HotKeyCenter<Id> {
    pub fn new(_mtm: MainThreadMarker, on_press: impl Fn(Id) + 'static) -> Self {
        Self { on_press: Rc::new(on_press), combos: HashMap::new(), registrations: HashMap::new(), is_suspended: false }
    }

    pub fn is_suspended(&self) -> bool {
        self.is_suspended
    }

    /// While suspended, no shortcut fires and the keys reach other apps as usual.
    pub fn set_suspended(&mut self, is_suspended: bool) {
        if is_suspended == self.is_suspended {
            return;
        }
        self.is_suspended = is_suspended;
        self.registrations.clear();
        if !is_suspended {
            for (id, combo) in self.combos.clone() {
                self.register(combo, id);
            }
        }
    }

    /// The shortcut for `id`.
    pub fn get(&self, id: &Id) -> Option<KeyCombo> {
        self.combos.get(id).copied()
    }

    /// Sets or clears the shortcut for `id`. Changes take effect immediately.
    pub fn set(&mut self, id: Id, combo: Option<KeyCombo>) {
        if self.get(&id) == combo {
            return;
        }
        self.registrations.remove(&id);
        match combo {
            Some(combo) => {
                self.combos.insert(id.clone(), combo);
                if !self.is_suspended {
                    self.register(combo, id);
                }
            }
            None => drop(self.combos.remove(&id)),
        }
    }

    /// The `Id` that `combo` is assigned to, if any.
    pub fn id_using(&self, combo: KeyCombo) -> Option<Id> {
        self.combos.iter().find(|(_, assigned)| **assigned == combo).map(|(id, _)| id.clone())
    }

    fn register(&mut self, combo: KeyCombo, id: Id) {
        let on_press = Rc::clone(&self.on_press);
        let pressed = id.clone();
        match HotKeyRegistration::new(combo, move || on_press(pressed.clone())) {
            Some(registration) => drop(self.registrations.insert(id, registration)),
            None => drop(self.registrations.remove(&id)),
        }
    }
}

/// One active system-wide hotkey. Unregisters itself when dropped.
struct HotKeyRegistration {
    number: u32,
    reference: carbon::EventHotKeyRef,
}

impl HotKeyRegistration {
    fn new(combo: KeyCombo, action: impl Fn() + 'static) -> Option<Self> {
        let number = dispatcher::add(Rc::new(action));
        let mut reference = ptr::null_mut();
        // SAFETY: `reference` is a valid place to store the result.
        let status = unsafe {
            carbon::RegisterEventHotKey(
                u32::from(combo.key_code),
                combo.modifiers.carbon(),
                carbon::EventHotKeyID { signature: dispatcher::SIGNATURE, id: number },
                carbon::GetEventDispatcherTarget(),
                carbon::kEventHotKeyNoOptions,
                &mut reference,
            )
        };
        if status != carbon::noErr || reference.is_null() {
            dispatcher::remove(number);
            Logger::new("HotKeyKit", "HotKeyCenter").error(&format!("Can't register {combo}: error {status}"));
            return None;
        }
        Some(Self { number, reference })
    }
}

impl Drop for HotKeyRegistration {
    fn drop(&mut self) {
        // SAFETY: The reference came from `RegisterEventHotKey` and is used once.
        unsafe { carbon::UnregisterEventHotKey(self.reference) };
        dispatcher::remove(self.number);
    }
}

/// Receives hotkey events from Carbon and runs the matching action.
mod dispatcher {
    use super::*;

    /// `"HKIT"`
    pub(super) const SIGNATURE: u32 = 0x484B_4954;

    #[derive(Default)]
    struct Dispatcher {
        actions: RefCell<HashMap<u32, Rc<dyn Fn()>>>,
        last_number: Cell<u32>,
        is_installed: Cell<bool>,
    }

    thread_local! {
        /// Only the main thread's is ever used, as centers can't be made elsewhere.
        static SHARED: Dispatcher = Dispatcher::default();
    }

    pub(super) fn add(action: Rc<dyn Fn()>) -> u32 {
        SHARED.with(|shared| {
            if !shared.is_installed.replace(true) {
                install();
            }
            shared.last_number.set(shared.last_number.get() + 1);
            shared.actions.borrow_mut().insert(shared.last_number.get(), action);
            shared.last_number.get()
        })
    }

    pub(super) fn remove(number: u32) {
        // The action may be the one that is running, so it is dropped after the borrow ends.
        let action = SHARED.with(|shared| shared.actions.borrow_mut().remove(&number));
        drop(action);
    }

    fn install() {
        let event_type =
            carbon::EventTypeSpec { eventClass: carbon::kEventClassKeyboard, eventKind: carbon::kEventHotKeyPressed };
        // SAFETY: The handler has the signature Carbon expects, and the list has one entry.
        unsafe {
            carbon::InstallEventHandler(
                carbon::GetEventDispatcherTarget(),
                handle,
                1,
                &event_type,
                ptr::null_mut(),
                ptr::null_mut(),
            );
        }
    }

    extern "C" fn handle(_call: carbon::EventHandlerCallRef, event: carbon::EventRef, _data: *mut c_void) -> i32 {
        let mut id = carbon::EventHotKeyID::default();
        // SAFETY: `id` is of the type and size that the function is told.
        let status = unsafe {
            carbon::GetEventParameter(
                event,
                carbon::kEventParamDirectObject,
                carbon::typeEventHotKeyID,
                ptr::null_mut(),
                size_of::<carbon::EventHotKeyID>() as _,
                ptr::null_mut(),
                (&raw mut id).cast(),
            )
        };
        if status != carbon::noErr || id.signature != SIGNATURE {
            return carbon::eventNotHandledErr;
        }
        // Carbon delivers application events on the main thread. The action is taken out
        // before it runs, as it may add or remove hotkeys itself.
        let number = id.id;
        let Some(action) = SHARED.with(|shared| shared.actions.borrow().get(&number).cloned()) else {
            return carbon::eventNotHandledErr;
        };
        action();
        carbon::noErr
    }
}
