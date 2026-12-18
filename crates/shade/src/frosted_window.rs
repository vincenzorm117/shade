use objc2::rc::Retained;
use objc2::{MainThreadMarker, MainThreadOnly};
use objc2_app_kit::{
    NSApplication, NSBackingStoreType, NSColor, NSLayoutConstraint, NSView, NSVisualEffectBlendingMode,
    NSVisualEffectMaterial, NSVisualEffectState, NSVisualEffectView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSRect, NSString};

/// A titled window with a frosted, blurred background, sized to fit its content, which is
/// laid out below the title bar.
pub fn frosted_window(mtm: MainThreadMarker, title: &str, content: &NSView) -> Retained<NSWindow> {
    let style = NSWindowStyleMask::Titled | NSWindowStyleMask::Closable | NSWindowStyleMask::FullSizeContentView;
    // SAFETY: The window isn't released when closed, which is set right below.
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            NSRect::ZERO,
            style,
            NSBackingStoreType::Buffered,
            true,
        )
    };
    unsafe { window.setReleasedWhenClosed(false) };
    window.setTitle(&NSString::from_str(title));
    window.setTitlebarAppearsTransparent(true);
    window.setMovableByWindowBackground(true);
    window.setOpaque(false);
    window.setBackgroundColor(Some(&NSColor::clearColor()));

    // Blurs what is behind the window, and keeps doing so while the window is inactive.
    let background = NSVisualEffectView::new(mtm);
    background.setMaterial(NSVisualEffectMaterial::WindowBackground);
    background.setBlendingMode(NSVisualEffectBlendingMode::BehindWindow);
    background.setState(NSVisualEffectState::Active);
    content.setTranslatesAutoresizingMaskIntoConstraints(false);
    background.addSubview(content);
    // The safe area leaves out the title bar, which the background runs under.
    let safe_area = background.safeAreaLayoutGuide();
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
        content.leadingAnchor().constraintEqualToAnchor(&background.leadingAnchor()),
        content.trailingAnchor().constraintEqualToAnchor(&background.trailingAnchor()),
        content.topAnchor().constraintEqualToAnchor(&safe_area.topAnchor()),
        content.bottomAnchor().constraintEqualToAnchor(&background.bottomAnchor()),
    ]));
    window.setContentView(Some(&background));
    // The constraints give the window its size, as it can't be resized.
    window.layoutIfNeeded();
    window.center();
    window
}

/// Shows the window and brings the app, which normally stays in the background, to the front.
pub fn present(window: &NSWindow) {
    #[allow(deprecated)]
    NSApplication::sharedApplication(window.mtm()).activateIgnoringOtherApps(true);
    window.makeKeyAndOrderFront(None);
}
