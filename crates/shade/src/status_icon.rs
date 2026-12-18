use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::Bool;
use objc2_app_kit::{NSBezierPath, NSColor, NSImage};
use objc2_foundation::{NSInsetRect, NSRect, NSSize, NSString};

/// The menu bar icon: a window with its left half filled. A template, so it adapts to the menu bar.
pub fn status_item_image() -> Retained<NSImage> {
    let draw = RcBlock::new(|bounds: NSRect| -> Bool {
        let frame = NSInsetRect(bounds, 1.75, 3.25);
        let outline = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(frame, 3.0, 3.0);
        outline.setLineWidth(1.5);
        NSColor::blackColor().setStroke();
        outline.stroke();

        let inner = NSInsetRect(frame, 2.0, 2.0);
        let pane = NSRect::new(inner.origin, NSSize::new((inner.size.width / 2.0).floor(), inner.size.height));
        NSColor::blackColor().setFill();
        NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(pane, 1.25, 1.25).fill();
        Bool::YES
    });
    let image = NSImage::imageWithSize_flipped_drawingHandler(NSSize::new(18.0, 18.0), false, &draw);
    image.setTemplate(true);
    image.setAccessibilityDescription(Some(&NSString::from_str("Shade")));
    image
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_a_template_of_menu_bar_size() {
        let image = status_item_image();
        assert!(image.isTemplate());
        assert_eq!(image.size(), NSSize::new(18.0, 18.0));
        assert_eq!(image.accessibilityDescription().unwrap().to_string(), "Shade");
    }
}
