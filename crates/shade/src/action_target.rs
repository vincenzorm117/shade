use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_foundation::{NSObject, NSObjectProtocol};

define_class!(
    /// The target of a control whose action is a closure. Controls don't keep their targets
    /// alive, so whoever makes one has to.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeActionTarget"]
    #[ivars = Box<dyn Fn()>]
    pub struct ActionTarget;

    impl ActionTarget {
        #[unsafe(method(perform:))]
        fn perform(&self, _sender: Option<&AnyObject>) {
            (self.ivars())();
        }
    }

    unsafe impl NSObjectProtocol for ActionTarget {}
);

impl ActionTarget {
    /// The action to give the control.
    pub fn action() -> Sel {
        sel!(perform:)
    }

    pub fn new(mtm: MainThreadMarker, action: impl Fn() + 'static) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Box::new(action) as Box<dyn Fn()>);
        unsafe { msg_send![super(this), init] }
    }
}
