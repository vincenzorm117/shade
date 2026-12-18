use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send};
use objc2_app_kit::{NSColor, NSLayoutConstraint, NSView};
use objc2_foundation::{NSArray, NSObjectProtocol, NSRect};
use objc2_quartz_core::kCACornerCurveContinuous;

pub const PADDING: f64 = 16.0;
const CORNER_RADIUS: f64 = 20.0;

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
            let fill = NSColor::quinaryLabelColor().colorWithAlphaComponent(0.7);
            layer.setBackgroundColor(Some(&fill.CGColor()));
            layer.setCornerRadius(CORNER_RADIUS);
            // SAFETY: The constant is valid for as long as the framework is loaded.
            layer.setCornerCurve(unsafe { kCACornerCurveContinuous });
        }
    }

    unsafe impl NSObjectProtocol for CardView {}
);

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
