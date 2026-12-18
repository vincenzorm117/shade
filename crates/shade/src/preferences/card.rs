use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSColor, NSLayoutConstraint, NSView};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSArray, NSObjectProtocol, NSRect};
use objc2_quartz_core::kCACornerCurveContinuous;

pub const PADDING: f64 = 16.0;
const CORNER_RADIUS: f64 = 20.0;
const FILL_OPACITY: f64 = 0.7;
const DIVIDER_OPACITY: f64 = 0.6;

define_class!(
    /// A rounded, faintly filled area that groups what is in it.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeCardView"]
    pub struct CardView;

    impl CardView {
        #[unsafe(method(wantsUpdateLayer))]
        fn wants_update_layer(&self) -> bool {
            true
        }

        /// Called again when the appearance changes, which the fill depends on.
        #[unsafe(method(updateLayer))]
        fn update_layer(&self) {
            let Some(layer) = self.layer() else { return };
            // The color is see-through already, and here a little more so.
            let fill = NSColor::quinaryLabelColor().CGColor();
            let fill = CGColor::new_copy_with_alpha(Some(&fill), CGColor::alpha(Some(&fill)) * FILL_OPACITY);
            layer.setBackgroundColor(fill.as_deref());
            layer.setCornerRadius(CORNER_RADIUS);
            // SAFETY: The constant is valid for as long as the framework is loaded.
            layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
        }
    }

    unsafe impl NSObjectProtocol for CardView {}
);

define_class!(
    /// A faint line between the sections of a card.
    #[unsafe(super(NSView))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeDivider"]
    pub struct Divider;

    impl Divider {
        #[unsafe(method(wantsUpdateLayer))]
        fn wants_update_layer(&self) -> bool {
            true
        }

        #[unsafe(method(updateLayer))]
        fn update_layer(&self) {
            let Some(layer) = self.layer() else { return };
            let color = NSColor::separatorColor().CGColor();
            let color = CGColor::new_copy_with_alpha(Some(&color), CGColor::alpha(Some(&color)) * DIVIDER_OPACITY);
            layer.setBackgroundColor(color.as_deref());
        }
    }

    unsafe impl NSObjectProtocol for Divider {}
);

impl Divider {
    pub fn new(mtm: MainThreadMarker) -> Retained<Self> {
        let divider: Retained<Self> = unsafe { msg_send![Self::alloc(mtm), initWithFrame: NSRect::ZERO] };
        divider.setWantsLayer(true);
        divider.heightAnchor().constraintEqualToConstant(1.0).setActive(true);
        divider
    }
}

impl CardView {
    /// A card around `content`, which sits at its top and may be shorter than the card.
    pub fn new(mtm: MainThreadMarker, content: &NSView) -> Retained<Self> {
        let card: Retained<Self> = unsafe { msg_send![Self::alloc(mtm), initWithFrame: NSRect::ZERO] };
        card.setWantsLayer(true);
        card.setTranslatesAutoresizingMaskIntoConstraints(false);
        content.setTranslatesAutoresizingMaskIntoConstraints(false);
        card.addSubview(content);
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            content.leadingAnchor().constraintEqualToAnchor_constant(&card.leadingAnchor(), PADDING),
            card.trailingAnchor().constraintEqualToAnchor_constant(&content.trailingAnchor(), PADDING),
            content.topAnchor().constraintEqualToAnchor_constant(&card.topAnchor(), PADDING),
            card.bottomAnchor().constraintGreaterThanOrEqualToAnchor_constant(&content.bottomAnchor(), PADDING),
        ]));
        card
    }
}
