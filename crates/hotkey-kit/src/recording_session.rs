use crate::{KeyCombo, Modifiers, Outcome, RecorderEvent, RecordingState, system_hot_keys};
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, NSObjectProtocol, ProtocolObject};
use objc2::{MainThreadMarker, msg_send};
use objc2_app_kit::{NSBeep, NSEvent, NSEventMask, NSEventType, NSWindowDidResignKeyNotification};
use objc2_foundation::{NSNotification, NSNotificationCenter, NSOperationQueue};
use std::cell::{Cell, RefCell};
use std::ptr::{self, NonNull};
use std::rc::{Rc, Weak};

impl KeyCombo {
    /// The key and the modifiers of a key event.
    pub fn from_event(event: &NSEvent) -> Self {
        Self::new(event.keyCode(), Modifiers::from_event_flags(event.modifierFlags().0))
    }
}

impl RecorderEvent {
    /// What a key, modifier or mouse button event means to a recorder.
    pub fn from_event(event: &NSEvent) -> Self {
        let event_type = event.r#type();
        if event_type == NSEventType::FlagsChanged {
            Self::FlagsChanged(Modifiers::from_event_flags(event.modifierFlags().0))
        } else if event_type == NSEventType::KeyDown {
            Self::KeyDown(KeyCombo::from_event(event))
        } else {
            Self::MouseDown
        }
    }
}

/// Listens to the keyboard while a recorder is active. System shortcuts are off meanwhile.
#[derive(Clone)]
pub struct RecordingSession {
    shared: Rc<Shared>,
}

type OnRecord = Box<dyn Fn(KeyCombo)>;

struct Shared {
    state: Cell<RecordingState>,
    on_record: RefCell<Option<OnRecord>>,
    on_change: RefCell<Option<Rc<dyn Fn()>>>,
    monitor: RefCell<Option<Retained<AnyObject>>>,
    resign_observer: RefCell<Option<Retained<ProtocolObject<dyn NSObjectProtocol>>>>,
}

impl RecordingSession {
    pub fn new(_mtm: MainThreadMarker) -> Self {
        Self {
            shared: Rc::new(Shared {
                state: Cell::default(),
                on_record: RefCell::default(),
                on_change: RefCell::default(),
                monitor: RefCell::default(),
                resign_observer: RefCell::default(),
            }),
        }
    }

    pub fn is_recording(&self) -> bool {
        self.shared.state.get().is_recording()
    }

    pub fn held_modifiers(&self) -> Modifiers {
        self.shared.state.get().held_modifiers()
    }

    /// Clicks inside are left to the control's own buttons; clicks elsewhere end the recording.
    pub fn set_pointer_inside(&self, is_inside: bool) {
        let mut state = self.shared.state.get();
        state.is_pointer_inside = is_inside;
        self.shared.state.set(state);
    }

    /// Has `on_change` called whenever [`Self::is_recording`] or [`Self::held_modifiers`]
    /// may have changed.
    pub fn set_on_change(&self, on_change: impl Fn() + 'static) {
        *self.shared.on_change.borrow_mut() = Some(Rc::new(on_change));
    }

    /// Starts recording. `on_record` gets the combo that ends it, if it ends with one.
    pub fn start(&self, on_record: impl Fn(KeyCombo) + 'static) {
        let mut state = self.shared.state.get();
        if !state.start() {
            return;
        }
        self.shared.state.set(state);
        *self.shared.on_record.borrow_mut() = Some(Box::new(on_record));
        system_hot_keys::pause();

        let mask =
            NSEventMask::KeyDown | NSEventMask::FlagsChanged | NSEventMask::LeftMouseDown | NSEventMask::RightMouseDown;
        let session = Rc::downgrade(&self.shared);
        let handler = RcBlock::new(move |event: NonNull<NSEvent>| -> *mut NSEvent {
            // SAFETY: AppKit passes a valid event, which lives for the duration of the call.
            let is_consumed = Self::upgrade(&session).is_some_and(|session| session.handle(unsafe { event.as_ref() }));
            if is_consumed { ptr::null_mut() } else { event.as_ptr() }
        });
        // SAFETY: The handler returns the event it was given, or null.
        *self.shared.monitor.borrow_mut() =
            unsafe { NSEvent::addLocalMonitorForEventsMatchingMask_handler(mask, &handler) };

        let session = Rc::downgrade(&self.shared);
        let observer = RcBlock::new(move |_: NonNull<NSNotification>| {
            if let Some(session) = Self::upgrade(&session) {
                session.stop();
            }
        });
        // SAFETY: The name is a valid constant. The block isn't sendable, but it only runs on
        // the main queue, which is the thread it was made on.
        *self.shared.resign_observer.borrow_mut() = Some(unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSWindowDidResignKeyNotification),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &observer,
            )
        });
        self.notify();
    }

    pub fn stop(&self) {
        let mut state = self.shared.state.get();
        if !state.stop() {
            return;
        }
        self.shared.state.set(state);
        self.end();
        self.notify();
    }

    /// Returns whether the event was meant for the recorder.
    pub fn handle(&self, event: &NSEvent) -> bool {
        let mut state = self.shared.state.get();
        let was_recording = state.is_recording();
        let (is_consumed, outcome) = state.handle(RecorderEvent::from_event(event));
        self.shared.state.set(state);

        let on_record = if was_recording && !state.is_recording() { self.end() } else { None };
        match outcome {
            Outcome::Recorded(combo) => {
                if let Some(on_record) = on_record {
                    on_record(combo);
                }
            }
            Outcome::Rejected => NSBeep(),
            Outcome::None => {}
        }
        self.notify();
        is_consumed
    }

    /// Stops listening after the state has left recording. Returns what was to be called
    /// with the result.
    fn end(&self) -> Option<OnRecord> {
        self.shared.stop_listening();
        self.shared.on_record.take()
    }

    fn notify(&self) {
        let on_change = self.shared.on_change.borrow().clone();
        if let Some(on_change) = on_change {
            on_change();
        }
    }

    fn upgrade(shared: &Weak<Shared>) -> Option<Self> {
        shared.upgrade().map(|shared| Self { shared })
    }
}

impl Shared {
    fn stop_listening(&self) {
        if let Some(monitor) = self.monitor.take() {
            // SAFETY: The monitor came from `addLocalMonitorForEventsMatchingMask`.
            unsafe { NSEvent::removeMonitor(&monitor) };
        }
        if let Some(observer) = self.resign_observer.take() {
            // SAFETY: The observer came from the notification center it is removed from.
            let _: () = unsafe { msg_send![&NSNotificationCenter::defaultCenter(), removeObserver: &*observer] };
        }
        system_hot_keys::resume();
    }
}

impl Drop for Shared {
    /// A session that goes away while recording stops listening, as if it had been stopped.
    fn drop(&mut self) {
        if self.state.get().is_recording() {
            self.stop_listening();
        }
    }
}
