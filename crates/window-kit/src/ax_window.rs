use crate::MovableWindow;
use geometry::{Point, Rect, Size};
use objc2_app_kit::NSRunningApplication;
use objc2_application_services::{AXError, AXUIElement, AXValue, AXValueType};
use objc2_core_foundation::{CFRetained, CFString, CFType, CGPoint, CGSize};
use std::ffi::c_void;
use std::ptr::{self, NonNull};

/// Another app's window, controlled through the Accessibility API.
/// The app using this must be trusted for Accessibility (see [`crate::accessibility`]).
#[derive(Clone)]
pub struct AXWindow {
    element: CFRetained<AXUIElement>,
}

// The names behind the `kAX…` macros of the Accessibility headers.
const FOCUSED_WINDOW_ATTRIBUTE: &str = "AXFocusedWindow";
const POSITION_ATTRIBUTE: &str = "AXPosition";
const SIZE_ATTRIBUTE: &str = "AXSize";
const ROLE_ATTRIBUTE: &str = "AXRole";
const SUBROLE_ATTRIBUTE: &str = "AXSubrole";
const SHEET_ROLE: &str = "AXSheet";
const SYSTEM_DIALOG_SUBROLE: &str = "AXSystemDialog";

impl AXWindow {
    /// The focused window of `app`, or `None` if it has none or can't be reached.
    pub fn focused_in(app: &NSRunningApplication) -> Option<Self> {
        // SAFETY: Any process ID is fine; one without an app gives an element that answers nothing.
        let application = unsafe { AXUIElement::new_application(app.processIdentifier()) };
        let value = copy_attribute(FOCUSED_WINDOW_ATTRIBUTE, &application)?;
        Some(Self { element: value.downcast::<AXUIElement>().ok()? })
    }

    pub fn is_sheet(&self) -> bool {
        self.string(ROLE_ATTRIBUTE).as_deref() == Some(SHEET_ROLE)
    }

    pub fn is_system_dialog(&self) -> bool {
        self.string(SUBROLE_ATTRIBUTE).as_deref() == Some(SYSTEM_DIALOG_SUBROLE)
    }

    // Attributes

    fn string(&self, attribute: &'static str) -> Option<String> {
        Some(copy_attribute(attribute, &self.element)?.downcast_ref::<CFString>()?.to_string())
    }

    /// Reads an attribute whose value is a `T` wrapped as `kind`.
    fn read<T: Default>(&self, attribute: &'static str, kind: AXValueType) -> Option<T> {
        let value = copy_attribute(attribute, &self.element)?;
        let value = value.downcast_ref::<AXValue>()?;
        let mut result = T::default();
        // SAFETY: The callers pair each `kind` with the type it stands for, and the value is
        // only copied if it is of that kind.
        let is_read = unsafe { value.value(kind, NonNull::from(&mut result).cast::<c_void>()) };
        is_read.then_some(result)
    }

    /// Sets an attribute to `new_value`, a `T` wrapped as `kind`.
    fn write<T>(&self, attribute: &'static str, kind: AXValueType, mut new_value: T) {
        // SAFETY: The callers pair each `kind` with the type it stands for.
        let Some(value) = (unsafe { AXValue::new(kind, NonNull::from(&mut new_value).cast::<c_void>()) }) else {
            return;
        };
        // SAFETY: Position and size take the kinds of value the callers pass.
        unsafe { self.element.set_attribute_value(&CFString::from_static_str(attribute), &value) };
    }
}

impl MovableWindow for AXWindow {
    fn frame(&self) -> Option<Rect> {
        let origin: CGPoint = self.read(POSITION_ATTRIBUTE, AXValueType::CGPoint)?;
        let size: CGSize = self.read(SIZE_ATTRIBUTE, AXValueType::CGSize)?;
        Some(Rect { origin: Point::new(origin.x, origin.y), size: Size::new(size.width, size.height) })
    }

    fn request_frame(&self, frame: Rect) {
        let size = CGSize { width: frame.size.width, height: frame.size.height };
        let origin = CGPoint { x: frame.origin.x, y: frame.origin.y };
        // Size goes first so the window fits where it is headed, and again at the end because
        // an app may have limited it to the space available at the old position.
        self.write(SIZE_ATTRIBUTE, AXValueType::CGSize, size);
        self.write(POSITION_ATTRIBUTE, AXValueType::CGPoint, origin);
        self.write(SIZE_ATTRIBUTE, AXValueType::CGSize, size);
    }
}

fn copy_attribute(name: &'static str, element: &AXUIElement) -> Option<CFRetained<CFType>> {
    let mut value: *const CFType = ptr::null();
    // SAFETY: `value` is a valid place to store the result.
    let error = unsafe { element.copy_attribute_value(&CFString::from_static_str(name), NonNull::from(&mut value)) };
    if error != AXError::Success {
        return None;
    }
    // SAFETY: On success the function stores an object that the caller owns, or nothing.
    NonNull::new(value.cast_mut()).map(|value| unsafe { CFRetained::from_raw(value) })
}
