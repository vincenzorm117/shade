use super::PreferencesModel;
use super::card::CardView;
use crate::localization::localized;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSAccessibility, NSBezelStyle, NSButton, NSColor, NSControlStateValueOff, NSControlStateValueOn, NSFont,
    NSFontTextStyleTitle3, NSLayoutAttribute, NSLayoutConstraint, NSPopUpButton, NSStackView, NSTextField,
    NSUserInterfaceLayoutOrientation, NSView,
};
use objc2_foundation::{NSArray, NSDictionary, NSObject, NSObjectProtocol, NSRect, NSString};
use std::cell::OnceCell;
use std::rc::Rc;

/// What the modifier symbols mean.
pub fn modifier_legend(mtm: MainThreadMarker) -> Retained<NSStackView> {
    let legend = NSStackView::new(mtm);
    legend.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
    legend.setSpacing(24.0);
    let modifiers = [
        ("⌘", localized("Command")),
        ("⌥", localized("Option")),
        ("⌃", localized("Control")),
        ("⇧", localized("Shift")),
    ];
    for (symbol, name) in modifiers {
        let symbol = NSTextField::labelWithString(&NSString::from_str(symbol), mtm);
        // SAFETY: The constant is valid for as long as the framework is loaded, and no options are given.
        let title = unsafe { NSFont::preferredFontForTextStyle_options(NSFontTextStyleTitle3, &NSDictionary::new()) };
        symbol.setFont(Some(&title));
        let name = NSTextField::labelWithString(&NSString::from_str(&name), mtm);
        name.setTextColor(Some(&NSColor::secondaryLabelColor()));

        let modifier = NSStackView::new(mtm);
        modifier.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
        modifier.setSpacing(6.0);
        modifier.setAlignment(NSLayoutAttribute::CenterY);
        modifier.addArrangedSubview(&symbol);
        modifier.addArrangedSubview(&name);
        legend.addArrangedSubview(&modifier);
    }
    legend
}

pub struct Ivars {
    model: Rc<PreferencesModel>,
    login_checkbox: OnceCell<Retained<NSButton>>,
    status_item_picker: OnceCell<Retained<NSPopUpButton>>,
}

/// The tags of the picker's choices.
const IN_MENU_BAR: isize = 1;
const IN_BACKGROUND: isize = 0;

define_class!(
    /// The app's options, and what their controls do.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "ShadeOptions"]
    #[ivars = Ivars]
    pub struct Options;

    impl Options {
        #[unsafe(method(toggleOpensAtLogin:))]
        fn toggle_opens_at_login(&self, sender: &NSButton) {
            self.ivars().model.set_opens_at_login(sender.state() == NSControlStateValueOn);
        }

        #[unsafe(method(pickStatusItem:))]
        fn pick_status_item(&self, sender: &NSPopUpButton) {
            self.ivars().model.set_shows_status_item(sender.selectedTag() == IN_MENU_BAR);
        }

        #[unsafe(method(restoreDefaults:))]
        fn restore_defaults(&self, _sender: Option<&AnyObject>) {
            self.ivars().model.restore_defaults();
        }
    }

    unsafe impl NSObjectProtocol for Options {}
);

impl Options {
    pub fn new(mtm: MainThreadMarker, model: Rc<PreferencesModel>) -> Retained<Self> {
        let this = Self::alloc(mtm).set_ivars(Ivars {
            model,
            login_checkbox: OnceCell::new(),
            status_item_picker: OnceCell::new(),
        });
        unsafe { msg_send![super(this), init] }
    }

    /// The card with the controls. Made once.
    pub fn card(&self) -> Retained<CardView> {
        let mtm = self.mtm();
        // SAFETY: This object implements the actions, for the controls that send them.
        let checkbox = unsafe {
            NSButton::checkboxWithTitle_target_action(
                &NSString::from_str(&localized("Launch Shade at login")),
                Some(self),
                Some(sel!(toggleOpensAtLogin:)),
                mtm,
            )
        };

        let picker_label = NSTextField::labelWithString(&NSString::from_str(&localized("Run Shade")), mtm);
        let picker = NSPopUpButton::initWithFrame_pullsDown(NSPopUpButton::alloc(mtm), NSRect::ZERO, false);
        let choices = [(localized("in the menu bar"), IN_MENU_BAR), (localized("in the background"), IN_BACKGROUND)];
        for (title, tag) in choices {
            picker.addItemWithTitle(&NSString::from_str(&title));
            if let Some(item) = picker.lastItem() {
                item.setTag(tag);
            }
        }
        // SAFETY: As above.
        unsafe {
            picker.setTarget(Some(self));
            picker.setAction(Some(sel!(pickStatusItem:)));
        }
        picker.setAccessibilityLabel(Some(&picker_label.stringValue()));
        let picker_row = NSStackView::new(mtm);
        picker_row.setOrientation(NSUserInterfaceLayoutOrientation::Horizontal);
        picker_row.setSpacing(8.0);
        picker_row.setAlignment(NSLayoutAttribute::FirstBaseline);
        picker_row.addArrangedSubview(&picker_label);
        picker_row.addArrangedSubview(&picker);

        let options = NSStackView::new(mtm);
        options.setOrientation(NSUserInterfaceLayoutOrientation::Vertical);
        options.setAlignment(NSLayoutAttribute::Leading);
        options.setSpacing(8.0);
        options.addArrangedSubview(&checkbox);
        options.addArrangedSubview(&picker_row);

        // SAFETY: As above.
        let restore = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(&localized("Restore Defaults…")),
                Some(self),
                Some(sel!(restoreDefaults:)),
                mtm,
            )
        };
        restore.setBezelStyle(NSBezelStyle::Glass);
        restore.setBezelColor(Some(&NSColor::controlAccentColor()));

        let content = NSView::new(mtm);
        for view in [&**options as &NSView, &**restore as &NSView] {
            view.setTranslatesAutoresizingMaskIntoConstraints(false);
            content.addSubview(view);
        }
        NSLayoutConstraint::activateConstraints(&NSArray::from_retained_slice(&[
            options.leadingAnchor().constraintEqualToAnchor(&content.leadingAnchor()),
            options.topAnchor().constraintEqualToAnchor(&content.topAnchor()),
            options.bottomAnchor().constraintEqualToAnchor(&content.bottomAnchor()),
            restore.trailingAnchor().constraintEqualToAnchor(&content.trailingAnchor()),
            restore.centerYAnchor().constraintEqualToAnchor(&content.centerYAnchor()),
            restore.leadingAnchor().constraintGreaterThanOrEqualToAnchor_constant(&options.trailingAnchor(), 12.0),
        ]));

        let ivars = self.ivars();
        assert!(ivars.login_checkbox.set(checkbox).is_ok(), "the card is made once");
        assert!(ivars.status_item_picker.set(picker).is_ok(), "the card is made once");
        self.sync();
        CardView::new(mtm, &content)
    }

    /// Has the controls show what the model says.
    pub fn sync(&self) {
        let ivars = self.ivars();
        if let Some(checkbox) = ivars.login_checkbox.get() {
            let state = if ivars.model.opens_at_login() { NSControlStateValueOn } else { NSControlStateValueOff };
            checkbox.setState(state);
        }
        if let Some(picker) = ivars.status_item_picker.get() {
            picker.selectItemWithTag(if ivars.model.shows_status_item() { IN_MENU_BAR } else { IN_BACKGROUND });
        }
    }
}
