use crate::{KeyCombo, carbon, key};
use objc2::MainThreadMarker;
use objc2_core_foundation::{CFData, CFRetained, CFType};
use std::ptr::NonNull;

impl KeyCombo {
    /// For display, e.g. `⌥⌘←`. Letters follow the current keyboard layout.
    pub fn display_string(&self, mtm: MainThreadMarker) -> String {
        self.modifiers.glyphs() + &self.key_glyph(mtm)
    }

    fn key_glyph(&self, mtm: MainThreadMarker) -> String {
        match key::special(self.key_code) {
            Some(special) => special.glyph.clone(),
            None => character(self.key_code, mtm).map_or("?".to_owned(), |character| character.to_uppercase()),
        }
    }

    /// The value for `NSMenuItem.keyEquivalent`. Pair it with `modifiers.event_flags()`.
    pub fn menu_key_equivalent(&self, mtm: MainThreadMarker) -> String {
        match key::special(self.key_code) {
            Some(special) => special.menu_equivalent.clone(),
            None => character(self.key_code, mtm).map_or(String::new(), |character| character.to_lowercase()),
        }
    }
}

/// The character a key types without modifiers on the current keyboard layout, or `None`
/// if it types none. Text Input Sources may only be used on the main thread.
fn character(key_code: u16, _mtm: MainThreadMarker) -> Option<String> {
    let sources =
        [carbon::TISCopyCurrentKeyboardLayoutInputSource, carbon::TISCopyCurrentASCIICapableKeyboardLayoutInputSource];
    for copy_source in sources {
        // SAFETY: Called on the main thread. The source belongs to the caller, so it is
        // released when `source` goes.
        let source = unsafe { copy_source() };
        let Some(source) = NonNull::new(source.cast::<CFType>()).map(|source| unsafe { CFRetained::from_raw(source) })
        else {
            continue;
        };
        // SAFETY: The source is valid, and the key names a property that is data.
        let property = unsafe {
            carbon::TISGetInputSourceProperty(
                CFRetained::as_ptr(&source).as_ptr().cast(),
                carbon::kTISPropertyUnicodeKeyLayoutData,
            )
        };
        // SAFETY: The property stays valid for as long as its source.
        let Some(layout) = (unsafe { property.cast::<CFData>().as_ref() }) else { continue };
        return translate(key_code, layout);
    }
    None
}

fn translate(key_code: u16, layout: &CFData) -> Option<String> {
    if layout.is_empty() {
        return None;
    }
    let mut dead_key_state = 0;
    let mut length = 0;
    let mut characters = [0u16; 4];
    // SAFETY: The data of this property is a `UCKeyboardLayout`, and the other pointers are
    // to variables of the sizes the function is told.
    let status = unsafe {
        carbon::UCKeyTranslate(
            layout.byte_ptr().cast(),
            key_code,
            carbon::kUCKeyActionDisplay,
            0,
            u32::from(carbon::LMGetKbdType()),
            carbon::kUCKeyTranslateNoDeadKeysMask,
            &mut dead_key_state,
            characters.len() as _,
            &mut length,
            characters.as_mut_ptr(),
        )
    };
    if status != carbon::noErr || length == 0 {
        return None;
    }
    let text = String::from_utf16_lossy(&characters[..(length as usize).min(characters.len())]);
    let text = text.trim_matches(is_control_character);
    (!text.is_empty()).then(|| text.to_owned())
}

/// What Foundation's `CharacterSet.controlCharacters` holds: the Unicode categories Cc and Cf.
fn is_control_character(character: char) -> bool {
    const FORMAT_CHARACTERS: [(u32, u32); 21] = [
        (0x00AD, 0x00AD),
        (0x0600, 0x0605),
        (0x061C, 0x061C),
        (0x06DD, 0x06DD),
        (0x070F, 0x070F),
        (0x0890, 0x0891),
        (0x08E2, 0x08E2),
        (0x180E, 0x180E),
        (0x200B, 0x200F),
        (0x202A, 0x202E),
        (0x2060, 0x2064),
        (0x2066, 0x206F),
        (0xFEFF, 0xFEFF),
        (0xFFF9, 0xFFFB),
        (0x110BD, 0x110BD),
        (0x110CD, 0x110CD),
        (0x13430, 0x1343F),
        (0x1BCA0, 0x1BCA3),
        (0x1D173, 0x1D17A),
        (0xE0001, 0xE0001),
        (0xE0020, 0xE007F),
    ];
    let code = u32::from(character);
    character.is_control() || FORMAT_CHARACTERS.iter().any(|(first, last)| (*first..=*last).contains(&code))
}

#[cfg(test)]
mod tests {
    use super::is_control_character;

    #[test]
    fn control_and_format_characters_are_trimmed() {
        for character in ['\0', '\r', '\u{7F}', '\u{9F}', '\u{AD}', '\u{200B}', '\u{FEFF}', '\u{E007F}'] {
            assert!(is_control_character(character), "{character:?}");
        }
        for character in ['a', ' ', '\u{A0}', 'é', '\u{2028}', '←'] {
            assert!(!is_control_character(character), "{character:?}");
        }
    }
}
