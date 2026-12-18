use crate::{KeyCombo, RecordingSession};
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AllocAnyThread, DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSAnimationContext, NSButton, NSColor, NSControlSize, NSEvent, NSFont, NSFontWeightRegular,
    NSGlassEffectView, NSImage, NSImageScaling, NSImageSymbolConfiguration, NSLayoutConstraint,
    NSLayoutConstraintOrientation, NSLayoutPriority, NSLineBreakMode, NSTextAlignment, NSTextField, NSTrackingArea,
    NSTrackingAreaOptions, NSView,
};
use objc2_foundation::{NSArray, NSObjectProtocol, NSRect, NSString};
use std::cell::{Cell, OnceCell};

/// Texts for the control's states, so that apps can localize them.
#[derive(Clone, Debug)]
pub struct Labels {
    pub click_to_record: String,
    pub enter_shortcut: String,
    pub stop_recording: String,
    pub use_existing: String,
    pub clear: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            click_to_record: "Click to record".to_owned(),
            enter_shortcut: "Enter shortcut".to_owned(),
            stop_recording: "Stop recording".to_owned(),
            use_existing: "Use existing".to_owned(),
            clear: "Clear shortcut".to_owned(),
        }
    }
}

/// The space on either side of the text, which the badge on the right fits into.
const TEXT_PADDING: f64 = 22.0;
const HEIGHT: f64 = 24.0;
const FONT_SIZE: f64 = 13.0;
/// How far the text may shrink before it is cut off.
const MINIMUM_SCALE_FACTOR: f64 = 0.8;

pub struct Ivars {
    session: RecordingSession,
    combo: Cell<Option<KeyCombo>>,
    labels: Labels,
    on_record: Box<dyn Fn(KeyCombo)>,
    on_clear: Box<dyn Fn()>,
    is_hovering_badge: Cell<bool>,
    views: OnceCell<Views>,
}

struct Views {
    glass: Retained<NSGlassEffectView>,
    text: Retained<NSTextField>,
    button: Retained<NSButton>,
    badge: Retained<NSButton>,
    hover_area: Retained<NSTrackingArea>,
    badge_hover_area: Retained<NSTrackingArea>,
}

define_class!(
    /// A Liquid Glass control that shows a shortcut and records a new one when clicked.
    ///
    /// Recording ends with Escape, a click elsewhere, the badge, or a usable key combo, which
    /// is passed to `on_record`. The control shows the combo it was last given with
    /// [`KeyComboRecorder::set_combo`], so `on_record` may reject a combo by not setting it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "HotKeyKitKeyComboRecorder"]
    #[ivars = Ivars]
    pub struct KeyComboRecorder;

    impl KeyComboRecorder {
        #[unsafe(method(startRecording:))]
        fn start_recording_action(&self, _sender: Option<&AnyObject>) {
            self.start_recording();
        }

        #[unsafe(method(badgePressed:))]
        fn badge_pressed(&self, _sender: Option<&AnyObject>) {
            let ivars = self.ivars();
            if ivars.session.is_recording() {
                ivars.session.stop();
            } else {
                (ivars.on_clear)();
            }
            ivars.is_hovering_badge.set(false);
            self.update();
        }

        #[unsafe(method(mouseEntered:))]
        fn mouse_entered(&self, event: &NSEvent) {
            self.hover_changed(event, true);
        }

        #[unsafe(method(mouseExited:))]
        fn mouse_exited(&self, event: &NSEvent) {
            self.hover_changed(event, false);
        }

        #[unsafe(method(layout))]
        fn layout(&self) {
            let _: () = unsafe { msg_send![super(self), layout] };
            self.fit();
        }

        /// A control that leaves its window stops recording, as its session would otherwise
        /// keep listening.
        #[unsafe(method(viewDidMoveToWindow))]
        fn view_did_move_to_window(&self) {
            let _: () = unsafe { msg_send![super(self), viewDidMoveToWindow] };
            if self.window().is_none() {
                self.ivars().session.stop();
            }
        }
    }

    unsafe impl NSObjectProtocol for KeyComboRecorder {}
);

impl KeyComboRecorder {
    pub fn new(
        mtm: MainThreadMarker,
        combo: Option<KeyCombo>,
        labels: Labels,
        on_record: impl Fn(KeyCombo) + 'static,
        on_clear: impl Fn() + 'static,
    ) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            session: RecordingSession::new(mtm),
            combo: Cell::new(combo),
            labels,
            on_record: Box::new(on_record),
            on_clear: Box::new(on_clear),
            is_hovering_badge: Cell::new(false),
            views: OnceCell::new(),
        });
        let this: Retained<Self> = unsafe { msg_send![super(this), initWithFrame: NSRect::ZERO] };
        this.build(mtm);

        // The session doesn't keep the control alive, and neither the other way around.
        let weak = objc2::rc::Weak::from_retained(&this);
        this.ivars().session.set_on_change(move || {
            if let Some(this) = weak.load() {
                this.update_animated();
            }
        });
        this.update();
        this
    }

    /// The shortcut that the control shows while it isn't recording.
    pub fn combo(&self) -> Option<KeyCombo> {
        self.ivars().combo.get()
    }

    pub fn set_combo(&self, combo: Option<KeyCombo>) {
        self.ivars().combo.set(combo);
        self.update();
    }

    /// The session that listens while the control records.
    pub fn session(&self) -> &RecordingSession {
        &self.ivars().session
    }

    /// Starts recording, as a click on the control does.
    pub fn start_recording(&self) {
        let this = self.retain();
        self.ivars().session.start(move |combo| (this.ivars().on_record)(combo));
    }

    /// What the control says right now: the shortcut, the modifiers held, or a hint.
    pub fn text(&self) -> String {
        let ivars = self.ivars();
        let labels = &ivars.labels;
        if !ivars.session.is_recording() {
            return match ivars.combo.get() {
                Some(combo) => combo.display_string(self.mtm()),
                None => labels.click_to_record.clone(),
            };
        }
        if !ivars.session.held_modifiers().is_empty() {
            return ivars.session.held_modifiers().glyphs();
        }
        if ivars.is_hovering_badge.get() {
            return if ivars.combo.get().is_none() {
                labels.stop_recording.clone()
            } else {
                labels.use_existing.clone()
            };
        }
        labels.enter_shortcut.clone()
    }

    /// What the badge at the trailing end does, or `None` while there is no badge.
    pub fn badge_label(&self) -> Option<&str> {
        let ivars = self.ivars();
        if !ivars.session.is_recording() {
            ivars.combo.get().map(|_| ivars.labels.clear.as_str())
        } else if ivars.combo.get().is_none() {
            Some(&ivars.labels.stop_recording)
        } else {
            Some(&ivars.labels.use_existing)
        }
    }

    /// Ends any recording and shows the shortcut afresh. Call this when the keyboard layout
    /// has changed, which determines how shortcuts are displayed.
    pub fn reset(&self) {
        self.ivars().session.stop();
        self.ivars().is_hovering_badge.set(false);
        self.update();
    }

    fn views(&self) -> &Views {
        self.ivars().views.get().expect("the views are built when the control is made")
    }

    // Building

    fn build(&self, mtm: MainThreadMarker) {
        let text = NSTextField::labelWithString(&NSString::new(), mtm);
        text.setAlignment(NSTextAlignment::Center);
        text.setLineBreakMode(NSLineBreakMode::ByTruncatingTail);
        text.setMaximumNumberOfLines(1);
        text.setFont(Some(&NSFont::systemFontOfSize(FONT_SIZE)));
        // The text gives way when there is little room, instead of making the control wider.
        text.setContentCompressionResistancePriority_forOrientation(250.0, NSLayoutConstraintOrientation::Horizontal);

        // An invisible button over all of the control, which starts recording.
        let button = unsafe {
            NSButton::buttonWithTitle_target_action(&NSString::new(), Some(self), Some(sel!(startRecording:)), mtm)
        };
        button.setBordered(false);
        button.setTransparent(true);

        let badge = unsafe {
            NSButton::buttonWithTitle_target_action(&NSString::new(), Some(self), Some(sel!(badgePressed:)), mtm)
        };
        badge.setBordered(false);
        badge.setImageScaling(NSImageScaling::ScaleNone);
        badge.setContentTintColor(Some(&NSColor::secondaryLabelColor()));
        badge.setControlSize(NSControlSize::Regular);

        let content = NSView::new(mtm);
        for view in [&**text as &NSView, &button, &badge] {
            view.setTranslatesAutoresizingMaskIntoConstraints(false);
            content.addSubview(view);
        }

        let glass = NSGlassEffectView::new(mtm);
        glass.setCornerRadius(HEIGHT / 2.0);
        glass.setContentView(Some(&content));
        glass.setTranslatesAutoresizingMaskIntoConstraints(false);
        // Glass that responds to being pressed came to AppKit with macOS 27.
        if glass.respondsToSelector(sel!(setEffectIsInteractive:)) {
            let _: () = unsafe { msg_send![&glass, setEffectIsInteractive: true] };
        }
        self.addSubview(&glass);

        let height = self.heightAnchor().constraintEqualToConstant(HEIGHT);
        // The control is as wide as its text asks for, unless its surroundings say otherwise.
        let leading =
            text.leadingAnchor().constraintGreaterThanOrEqualToAnchor_constant(&content.leadingAnchor(), TEXT_PADDING);
        leading.setPriority(NSLayoutPriority::from(251.0_f32));
        let trailing = content
            .trailingAnchor()
            .constraintGreaterThanOrEqualToAnchor_constant(&text.trailingAnchor(), TEXT_PADDING);
        trailing.setPriority(NSLayoutPriority::from(251.0_f32));
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            height,
            glass.leadingAnchor().constraintEqualToAnchor(&self.leadingAnchor()),
            glass.trailingAnchor().constraintEqualToAnchor(&self.trailingAnchor()),
            glass.topAnchor().constraintEqualToAnchor(&self.topAnchor()),
            glass.bottomAnchor().constraintEqualToAnchor(&self.bottomAnchor()),
            text.centerXAnchor().constraintEqualToAnchor(&content.centerXAnchor()),
            text.centerYAnchor().constraintEqualToAnchor(&content.centerYAnchor()),
            leading,
            trailing,
            button.leadingAnchor().constraintEqualToAnchor(&content.leadingAnchor()),
            button.trailingAnchor().constraintEqualToAnchor(&content.trailingAnchor()),
            button.topAnchor().constraintEqualToAnchor(&content.topAnchor()),
            button.bottomAnchor().constraintEqualToAnchor(&content.bottomAnchor()),
            badge.widthAnchor().constraintEqualToConstant(22.0),
            badge.heightAnchor().constraintEqualToConstant(HEIGHT),
            badge.trailingAnchor().constraintEqualToAnchor_constant(&content.trailingAnchor(), -2.0),
            badge.centerYAnchor().constraintEqualToAnchor(&content.centerYAnchor()),
        ]));
        self.setContentHuggingPriority_forOrientation(1.0, NSLayoutConstraintOrientation::Horizontal);

        let hover_area = self.track(self);
        let badge_hover_area = self.track(&badge);
        let views = Views { glass, text, button, badge, hover_area, badge_hover_area };
        assert!(self.ivars().views.set(views).is_ok(), "the views are only built once");
    }

    /// Has this control told when the pointer enters and leaves `view`.
    fn track(&self, view: &NSView) -> Retained<NSTrackingArea> {
        let options = NSTrackingAreaOptions::MouseEnteredAndExited
            | NSTrackingAreaOptions::ActiveAlways
            | NSTrackingAreaOptions::InVisibleRect;
        // SAFETY: The owner implements `mouseEntered:` and `mouseExited:`, and outlives the
        // views that hold the area.
        let area = unsafe {
            NSTrackingArea::initWithRect_options_owner_userInfo(
                NSTrackingArea::alloc(),
                NSRect::ZERO,
                options,
                Some(self),
                None,
            )
        };
        view.addTrackingArea(&area);
        area
    }

    // Updating

    fn hover_changed(&self, event: &NSEvent, is_inside: bool) {
        let Some(area) = event.trackingArea() else { return };
        let views = self.views();
        if area == views.badge_hover_area {
            self.ivars().is_hovering_badge.set(is_inside);
            self.update();
        } else if area == views.hover_area {
            self.ivars().session.set_pointer_inside(is_inside);
        }
    }

    fn is_placeholder(&self) -> bool {
        let ivars = self.ivars();
        if ivars.session.is_recording() {
            ivars.session.held_modifiers().is_empty()
        } else {
            ivars.combo.get().is_none()
        }
    }

    /// Brings the views up to date with the combo and the session.
    fn update(&self) {
        let ivars = self.ivars();
        let views = self.views();
        let is_recording = ivars.session.is_recording();
        let has_combo = ivars.combo.get().is_some();

        let text = NSString::from_str(&self.text());
        views.text.setStringValue(&text);
        let color = if self.is_placeholder() { NSColor::secondaryLabelColor() } else { NSColor::labelColor() };
        views.text.setTextColor(Some(&color));
        views.button.setAccessibilityLabel(Some(&text));

        let tint = is_recording.then(|| NSColor::controlAccentColor().colorWithAlphaComponent(0.35));
        views.glass.setTintColor(tint.as_deref());

        views.badge.setHidden(!(is_recording || has_combo));
        let symbol = if is_recording && has_combo { "arrow.uturn.backward.circle.fill" } else { "xmark.circle.fill" };
        let configuration =
            NSImageSymbolConfiguration::configurationWithPointSize_weight(FONT_SIZE, unsafe { NSFontWeightRegular })
                .configurationByApplyingConfiguration(
                    &NSImageSymbolConfiguration::configurationPreferringHierarchical(),
                );
        let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(&NSString::from_str(symbol), None)
            .and_then(|image| image.imageWithSymbolConfiguration(&configuration));
        views.badge.setImage(image.as_deref());
        let badge_label = NSString::from_str(self.badge_label().unwrap_or_default());
        views.badge.setToolTip(Some(&badge_label));
        views.badge.setAccessibilityLabel(Some(&badge_label));

        self.fit();
    }

    /// Like `update`, with the quick transition that starting and stopping a recording have.
    fn update_animated(&self) {
        let this = self.retain();
        NSAnimationContext::runAnimationGroup(&block2::RcBlock::new(
            move |context: std::ptr::NonNull<NSAnimationContext>| {
                // SAFETY: AppKit passes a valid context, which lives for the duration of the call.
                let context = unsafe { context.as_ref() };
                context.setDuration(0.2);
                context.setAllowsImplicitAnimation(true);
                this.update();
            },
        ));
    }

    /// Shrinks text that is too wide for the control, down to a point.
    fn fit(&self) {
        let Some(views) = self.ivars().views.get() else { return };
        let available = self.bounds().size.width - 2.0 * TEXT_PADDING;
        let font = NSFont::systemFontOfSize(FONT_SIZE);
        views.text.setFont(Some(&font));
        let wanted = views.text.intrinsicContentSize().width;
        if available > 0.0 && wanted > available {
            let scale = (available / wanted).max(MINIMUM_SCALE_FACTOR);
            views.text.setFont(Some(&NSFont::systemFontOfSize(FONT_SIZE * scale)));
        }
    }
}
