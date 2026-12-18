use super::PreferencesModel;
use super::footer::{Options, modifier_legend};
use super::shortcut_card::{Recorders, shortcut_card};
use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSLayoutConstraint, NSTextInputContextKeyboardSelectionDidChangeNotification, NSView};
use objc2_foundation::{NSArray, NSNotification, NSNotificationCenter};
use shade_core::Section;
use std::ptr::NonNull;
use std::rc::Rc;

const WIDTH: f64 = 660.0;
const SPACING: f64 = 16.0;
const MARGIN: f64 = 20.0;
const TOP_MARGIN: f64 = 8.0;
/// SwiftUI made this window a point taller than its content, which sat in the middle. This
/// keeps the window the size it was.
const VERTICAL_SLACK: f64 = 0.5;

/// The content of the preferences window, kept up to date with the model for as long as the
/// app runs.
pub fn preferences_view(mtm: MainThreadMarker, model: &Rc<PreferencesModel>) -> Retained<NSView> {
    let (left, mut recorders) = shortcut_card(mtm, model, &[Section::Placement, Section::Halves, Section::Corners]);
    let (right, more) =
        shortcut_card(mtm, model, &[Section::Displays, Section::Thirds, Section::Size, Section::History]);
    recorders.extend(more);
    let legend = modifier_legend(mtm);
    let options = Options::new(mtm, Rc::clone(model));
    let options_card = options.card();

    let view = NSView::new(mtm);
    legend.setTranslatesAutoresizingMaskIntoConstraints(false);
    for subview in [&**left as &NSView, &**right as &NSView, &**legend as &NSView, &**options_card as &NSView] {
        view.addSubview(subview);
    }
    NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
        view.widthAnchor().constraintEqualToConstant(WIDTH),
        // The cards share the width, and are as tall as the taller of them.
        left.leadingAnchor().constraintEqualToAnchor_constant(&view.leadingAnchor(), MARGIN),
        right.leadingAnchor().constraintEqualToAnchor_constant(&left.trailingAnchor(), SPACING),
        view.trailingAnchor().constraintEqualToAnchor_constant(&right.trailingAnchor(), MARGIN),
        left.widthAnchor().constraintEqualToAnchor(&right.widthAnchor()),
        left.topAnchor().constraintEqualToAnchor_constant(&view.topAnchor(), TOP_MARGIN + VERTICAL_SLACK),
        right.topAnchor().constraintEqualToAnchor(&left.topAnchor()),
        right.bottomAnchor().constraintEqualToAnchor(&left.bottomAnchor()),
        legend.topAnchor().constraintEqualToAnchor_constant(&left.bottomAnchor(), SPACING),
        legend.centerXAnchor().constraintEqualToAnchor(&view.centerXAnchor()),
        options_card.topAnchor().constraintEqualToAnchor_constant(&legend.bottomAnchor(), SPACING),
        options_card.leadingAnchor().constraintEqualToAnchor_constant(&view.leadingAnchor(), MARGIN),
        view.trailingAnchor().constraintEqualToAnchor_constant(&options_card.trailingAnchor(), MARGIN),
        view.bottomAnchor().constraintEqualToAnchor_constant(&options_card.bottomAnchor(), MARGIN + VERTICAL_SLACK),
    ]));

    keep_up_to_date(model, Rc::new(recorders), options);
    view
}

fn keep_up_to_date(model: &Rc<PreferencesModel>, recorders: Rc<Recorders>, options: Retained<Options>) {
    let shortcuts = Rc::clone(model.shortcuts());
    let shown = Rc::clone(&recorders);
    model.shortcuts().observe(move || {
        for (action, recorder) in shown.iter() {
            recorder.set_combo(shortcuts.shortcut(*action));
        }
    });

    model.observe(move || options.sync());

    // The keyboard layout determines how shortcuts are displayed.
    let layout_changed = RcBlock::new(move |_: NonNull<NSNotification>| {
        for (_, recorder) in recorders.iter() {
            recorder.reset();
        }
    });
    // SAFETY: Without a queue, the block runs where the notification is posted, which for
    // text input is the main thread. The observer stays for as long as the app runs.
    let observer = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSTextInputContextKeyboardSelectionDidChangeNotification),
            None,
            None,
            &layout_changed,
        )
    };
    std::mem::forget(observer);
}
