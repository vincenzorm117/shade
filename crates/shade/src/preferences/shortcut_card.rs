use super::PreferencesModel;
use super::card::CardView;
use crate::localization::{localized, localized_title};
use hotkey_kit::{KeyComboRecorder, Labels};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{
    NSAccessibility, NSAccessibilityGroupRole, NSBox, NSBoxType, NSGridCellPlacement, NSGridView,
    NSLayoutConstraintOrientation, NSTextField, NSView,
};
use objc2_foundation::{NSArray, NSRange, NSString};
use shade_core::{Section, WindowAction};
use std::rc::Rc;

/// The recorder for each action of a card.
pub type Recorders = Vec<(WindowAction, Retained<KeyComboRecorder>)>;

/// A column of actions with their shortcut recorders.
pub fn shortcut_card(
    mtm: MainThreadMarker,
    model: &Rc<PreferencesModel>,
    sections: &[Section],
) -> (Retained<CardView>, Recorders) {
    let grid = NSGridView::gridViewWithNumberOfColumns_rows(2, 0, mtm);
    grid.setColumnSpacing(12.0);
    grid.setRowSpacing(8.0);
    grid.columnAtIndex(0).setXPlacement(NSGridCellPlacement::Trailing);
    grid.columnAtIndex(1).setXPlacement(NSGridCellPlacement::Fill);
    grid.setYPlacement(NSGridCellPlacement::Center);

    let mut recorders = Recorders::new();
    for (index, section) in sections.iter().enumerate() {
        if index > 0 {
            let divider = NSBox::new(mtm);
            divider.setBoxType(NSBoxType::Separator);
            divider.setAlphaValue(0.6);
            let row = grid.addRowWithViews(&NSArray::from_slice(&[&**divider as &NSView]));
            grid.mergeCellsInHorizontalRange_verticalRange(
                NSRange::new(0, 2),
                NSRange::new(grid.numberOfRows() as usize - 1, 1),
            );
            row.cellAtIndex(0).setXPlacement(NSGridCellPlacement::Fill);
        }
        for action in section.actions() {
            let title = NSString::from_str(&localized_title(action));
            let label = NSTextField::labelWithString(&title, mtm);
            label.setMaximumNumberOfLines(1);
            // Titles are shown in full; the recorders take the room that is left.
            label.setContentCompressionResistancePriority_forOrientation(
                999.0,
                NSLayoutConstraintOrientation::Horizontal,
            );
            label.setContentHuggingPriority_forOrientation(999.0, NSLayoutConstraintOrientation::Horizontal);

            let recorder = recorder(mtm, model, action);
            recorder.setAccessibilityElement(true);
            // SAFETY: The constant is valid for as long as the framework is loaded.
            recorder.setAccessibilityRole(Some(unsafe { NSAccessibilityGroupRole }));
            recorder.setAccessibilityLabel(Some(&title));
            grid.addRowWithViews(&NSArray::from_slice(&[&**label as &NSView, &**recorder as &NSView]));
            recorders.push((action, recorder));
        }
    }
    (CardView::new(mtm, &grid), recorders)
}

fn recorder(mtm: MainThreadMarker, model: &Rc<PreferencesModel>, action: WindowAction) -> Retained<KeyComboRecorder> {
    let labels = Labels {
        click_to_record: localized("Click to record"),
        enter_shortcut: localized("Enter shortcut"),
        stop_recording: localized("Stop recording"),
        use_existing: localized("Use existing"),
        clear: localized("Clear shortcut"),
    };
    let (recording, clearing) = (Rc::clone(model), Rc::clone(model));
    KeyComboRecorder::new(
        mtm,
        model.shortcuts().shortcut(action),
        labels,
        move |combo| recording.record(combo, action),
        move || clearing.shortcuts().set_shortcut(None, action),
    )
}
