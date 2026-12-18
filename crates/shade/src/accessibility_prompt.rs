use crate::action_target::ActionTarget;
use crate::frosted_window::{frosted_window, present};
use crate::localization::localized;
use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2::{AllocAnyThread, MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{
    NSAccessibility, NSApplication, NSApplicationDidBecomeActiveNotification, NSBezelStyle, NSButton, NSColor,
    NSControlSize, NSDragOperation, NSDraggingContext, NSDraggingItem, NSDraggingSession, NSDraggingSource, NSEvent,
    NSFloatingWindowLevel, NSFont, NSFontDescriptorSymbolicTraits, NSFontTextStyle, NSFontTextStyleCallout,
    NSFontTextStyleTitle3, NSImageScaling, NSImageView, NSLayoutAttribute, NSLayoutConstraint, NSPasteboardWriting,
    NSScreen, NSStackView, NSTextAlignment, NSTextField, NSUserInterfaceLayoutOrientation, NSView, NSWindow,
};
use objc2_foundation::{
    NSArray, NSBundle, NSDictionary, NSEdgeInsets, NSNotification, NSNotificationCenter, NSOperationQueue, NSPoint,
    NSRect, NSString, NSTimer,
};
use std::cell::RefCell;
use std::ptr::NonNull;
use std::rc::Rc;
use window_kit::accessibility;

const WIDTH: f64 = 400.0;
const SIDE_MARGIN: f64 = 32.0;
const ICON_SIZE: f64 = 72.0;

/// Asks for the Accessibility permission and disappears by itself once it is granted.
pub struct AccessibilityPrompt {
    mtm: MainThreadMarker,
    shown: RefCell<Option<Shown>>,
}

/// What exists while the prompt is on screen.
struct Shown {
    window: Retained<NSWindow>,
    timer: Retained<NSTimer>,
    activation_observer: Retained<ProtocolObject<dyn NSObjectProtocol>>,
    /// The button's target, which the button doesn't keep alive.
    _open_settings: Retained<ActionTarget>,
}

impl AccessibilityPrompt {
    pub fn new(mtm: MainThreadMarker) -> Rc<Self> {
        Rc::new(Self { mtm, shown: RefCell::default() })
    }

    pub fn show_if_needed(self: &Rc<Self>) {
        if accessibility::is_trusted() || self.shown.borrow().is_some() {
            return;
        }
        let prompt = Rc::downgrade(self);
        let open_settings = ActionTarget::new(self.mtm, move || {
            if let Some(prompt) = prompt.upgrade() {
                prompt.open_settings();
            }
        });
        let window = frosted_window(self.mtm, "Shade", &prompt_view(self.mtm, &open_settings));
        // Stays above System Settings, so that the icon can be dragged into it.
        window.setLevel(NSFloatingWindowLevel);
        present(&window);

        let prompt = Rc::downgrade(self);
        let tick = RcBlock::new(move |_: NonNull<NSTimer>| {
            if let Some(prompt) = prompt.upgrade() {
                prompt.close_if_trusted();
            }
        });
        // SAFETY: The block isn't sendable, but the timer fires on the run loop it is
        // scheduled on, which is this thread's.
        let timer = unsafe { NSTimer::scheduledTimerWithTimeInterval_repeats_block(1.0, true, &tick) };

        let prompt = Rc::downgrade(self);
        let activated = RcBlock::new(move |_: NonNull<NSNotification>| {
            if let Some(prompt) = prompt.upgrade() {
                prompt.close_if_trusted();
            }
        });
        // SAFETY: The block isn't sendable, but it only runs on the main queue, which is the
        // thread it was made on.
        let activation_observer = unsafe {
            NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
                Some(NSApplicationDidBecomeActiveNotification),
                None,
                Some(&NSOperationQueue::mainQueue()),
                &activated,
            )
        };
        *self.shown.borrow_mut() = Some(Shown { window, timer, activation_observer, _open_settings: open_settings });
    }

    fn open_settings(&self) {
        accessibility::request_access();
        accessibility::open_settings();
        // Moves aside, so that it doesn't cover the list in System Settings.
        let Some(window) = self.shown.borrow().as_ref().map(|shown| shown.window.clone()) else { return };
        if let Some(screen) = window.screen().or_else(|| NSScreen::mainScreen(self.mtm)) {
            let visible = screen.visibleFrame();
            let middle = visible.origin.y + visible.size.height / 2.0;
            window.setFrameOrigin(NSPoint::new(visible.origin.x + 40.0, middle - window.frame().size.height / 2.0));
        }
    }

    fn close_if_trusted(&self) {
        if !accessibility::is_trusted() {
            return;
        }
        let Some(shown) = self.shown.take() else { return };
        shown.timer.invalidate();
        // SAFETY: The observer came from the notification center it is removed from.
        let _: () =
            unsafe { msg_send![&NSNotificationCenter::defaultCenter(), removeObserver: &*shown.activation_observer] };
        shown.window.close();
    }
}

fn prompt_view(mtm: MainThreadMarker, open_settings: &ActionTarget) -> Retained<NSView> {
    let icon = DragIcon::new(mtm);

    let title = text(mtm, &localized("Shade needs your permission to move windows"));
    // SAFETY: The constant is valid for as long as the framework is loaded.
    let title_font = font(unsafe { NSFontTextStyleTitle3 });
    let bold = title_font.fontDescriptor().fontDescriptorWithSymbolicTraits(NSFontDescriptorSymbolicTraits::TraitBold);
    title.setFont(NSFont::fontWithDescriptor_size(&bold, 0.0).as_deref());

    let explanation = text(
        mtm,
        &localized(
            "Turn on Shade under Privacy & Security › Accessibility in System Settings. Until then, its shortcuts can't do anything.",
        ),
    );
    explanation.setTextColor(Some(&NSColor::secondaryLabelColor()));

    // SAFETY: The target implements the action, and is kept alive with the window.
    let button = unsafe {
        NSButton::buttonWithTitle_target_action(
            &NSString::from_str(&localized("Open System Settings")),
            Some(open_settings),
            Some(ActionTarget::action()),
            mtm,
        )
    };
    button.setBezelStyle(NSBezelStyle::Glass);
    button.setBezelColor(Some(&NSColor::controlAccentColor()));
    button.setControlSize(NSControlSize::Large);
    // Return presses it.
    button.setKeyEquivalent(&NSString::from_str("\r"));

    let hint = text(
        mtm,
        &localized(
            "Or drag this icon into the Accessibility list. If Shade is already listed but still doesn't work, remove it with – and drag it in again.",
        ),
    );
    // SAFETY: As above.
    hint.setFont(Some(&font(unsafe { NSFontTextStyleCallout })));
    hint.setTextColor(Some(&NSColor::secondaryLabelColor()));

    let stack = NSStackView::new(mtm);
    stack.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
    stack.setAlignment(NSLayoutAttribute::CenterX);
    stack.setSpacing(14.0);
    stack.setEdgeInsets(NSEdgeInsets { top: 12.0, left: SIDE_MARGIN, bottom: 28.0, right: SIDE_MARGIN });
    for view in [&**icon as &NSView, &title, &explanation, &button, &hint] {
        stack.addArrangedSubview(view);
    }
    // The button keeps a little more distance from the text above it.
    stack.setCustomSpacing_afterView(18.0, &explanation);
    stack.widthAnchor().constraintEqualToConstant(WIDTH).setActive(true);
    Retained::into_super(stack)
}

/// A centered text that wraps within the prompt.
fn text(mtm: MainThreadMarker, text: &str) -> Retained<NSTextField> {
    let label = NSTextField::wrappingLabelWithString(&NSString::from_str(text), mtm);
    label.setAlignment(NSTextAlignment::Center);
    label.setSelectable(false);
    label.setPreferredMaxLayoutWidth(WIDTH - 2.0 * SIDE_MARGIN);
    label
}

fn font(style: &NSFontTextStyle) -> Retained<NSFont> {
    // SAFETY: No options are given.
    unsafe { NSFont::preferredFontForTextStyle_options(style, &NSDictionary::new()) }
}

define_class!(
    /// The app's icon. Dropping the app itself into the Accessibility list adds it there.
    #[unsafe(super(NSImageView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeDragIcon"]
    struct DragIcon;

    impl DragIcon {
        /// Dragging the icon mustn't move the window.
        #[unsafe(method(mouseDownCanMoveWindow))]
        fn mouse_down_can_move_window(&self) -> bool {
            false
        }

        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, _event: &NSEvent) {}

        #[unsafe(method(mouseDragged:))]
        fn mouse_dragged(&self, event: &NSEvent) {
            let url = NSBundle::mainBundle().bundleURL();
            let item = NSDraggingItem::initWithPasteboardWriter(
                NSDraggingItem::alloc(),
                ProtocolObject::<dyn NSPasteboardWriting>::from_ref(&*url),
            );
            // SAFETY: An image is one of the kinds of contents a dragging item takes.
            unsafe { item.setDraggingFrame_contents(self.bounds(), self.image().as_deref().map(|image| image as _)) };
            self.beginDraggingSessionWithItems_event_source(
                &NSArray::from_retained_slice(&[item]),
                event,
                ProtocolObject::from_ref(self),
            );
        }
    }

    unsafe impl NSObjectProtocol for DragIcon {}

    unsafe impl NSDraggingSource for DragIcon {
        #[unsafe(method(draggingSession:sourceOperationMaskForDraggingContext:))]
        fn source_operation_mask(&self, _session: &NSDraggingSession, _context: NSDraggingContext) -> NSDragOperation {
            NSDragOperation::Copy
        }
    }
);

impl DragIcon {
    fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let icon: Retained<Self> = unsafe { msg_send![Self::alloc(mtm), initWithFrame: NSRect::ZERO] };
        icon.setImage(NSApplication::sharedApplication(mtm).applicationIconImage().as_deref());
        icon.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
        icon.setToolTip(Some(&NSString::from_str(&localized("Drag Shade into the Accessibility list"))));
        icon.setAccessibilityElement(false);
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            icon.widthAnchor().constraintEqualToConstant(ICON_SIZE),
            icon.heightAnchor().constraintEqualToConstant(ICON_SIZE),
        ]));
        icon
    }
}
