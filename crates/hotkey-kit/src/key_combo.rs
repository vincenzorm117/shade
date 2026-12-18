use crate::key;
use std::fmt;
use std::ops::{BitOr, BitOrAssign};
use std::str::FromStr;

/// A key plus modifiers, such as ⌥⌘←.
///
/// The textual form (`alt+cmd+left`) is stable and meant for settings files.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct KeyCombo {
    /// Virtual key code (`kVK_…`): a position on the keyboard, whatever the layout.
    pub key_code: u16,
    pub modifiers: Modifiers,
}

impl KeyCombo {
    pub const fn new(key_code: u16, modifiers: Modifiers) -> Self {
        Self { key_code, modifiers }
    }

    /// Whether this can be a global shortcut without getting in the way of typing:
    /// it needs a modifier unless the key is a function key.
    pub fn is_usable_as_shortcut(&self) -> bool {
        !self.modifiers.is_empty() || key::is_function_key(self.key_code)
    }
}

// Textual form

/// The text isn't a key combo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseKeyComboError(String);

impl fmt::Display for ParseKeyComboError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Not a key combo: {}", self.0)
    }
}

impl std::error::Error for ParseKeyComboError {}

impl FromStr for KeyCombo {
    type Err = ParseKeyComboError;

    /// Parses `alt+cmd+left`. Case and spaces around the parts don't matter.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::parse(text).ok_or_else(|| ParseKeyComboError(text.to_owned()))
    }
}

impl KeyCombo {
    /// Parses `alt+cmd+left`. Case and spaces around the parts don't matter.
    pub fn parse(text: &str) -> Option<Self> {
        // What Foundation trims as whitespace and newlines: Unicode's white space, and the
        // zero-width space.
        let is_space = |character: char| character.is_whitespace() || character == '\u{200B}';
        let mut parts: Vec<String> = text.split('+').map(|part| part.trim_matches(is_space).to_lowercase()).collect();
        let key_code = key::code_named(&parts.pop()?)?;
        let mut modifiers = Modifiers::NONE;
        for part in parts {
            modifiers |= Modifiers::ALL.iter().find(|each| each.names.contains(&part.as_str()))?.modifier;
        }
        Some(Self { key_code, modifiers })
    }
}

/// Writes the textual form, e.g. `alt+cmd+left`.
impl fmt::Display for KeyCombo {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for name in self.modifiers.names() {
            write!(formatter, "{name}+")?;
        }
        formatter.write_str(&key::name(self.key_code))
    }
}

/// A set of the four modifier keys.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Modifiers(u8);

struct Description {
    modifier: Modifiers,
    /// The key's `NSEvent.ModifierFlags`.
    flag: usize,
    /// The key's mask in Carbon: `controlKey`, `optionKey`, `shiftKey` or `cmdKey`.
    carbon_mask: u32,
    glyph: &'static str,
    /// The first name is used for writing; all are accepted for reading.
    names: &'static [&'static str],
}

impl Modifiers {
    pub const NONE: Modifiers = Modifiers(0);
    pub const CONTROL: Modifiers = Modifiers(1 << 0);
    pub const OPTION: Modifiers = Modifiers(1 << 1);
    pub const SHIFT: Modifiers = Modifiers(1 << 2);
    pub const COMMAND: Modifiers = Modifiers(1 << 3);

    /// Every modifier, in the order macOS displays them.
    const ALL: [Description; 4] = [
        Description {
            modifier: Self::CONTROL,
            flag: 1 << 18,
            carbon_mask: 4096,
            glyph: "⌃",
            names: &["ctrl", "control"],
        },
        Description {
            modifier: Self::OPTION, flag: 1 << 19, carbon_mask: 2048, glyph: "⌥", names: &["alt", "option"]
        },
        Description { modifier: Self::SHIFT, flag: 1 << 17, carbon_mask: 512, glyph: "⇧", names: &["shift"] },
        Description {
            modifier: Self::COMMAND,
            flag: 1 << 20,
            carbon_mask: 256,
            glyph: "⌘",
            names: &["cmd", "command"],
        },
    ];

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    pub const fn contains(self, other: Modifiers) -> bool {
        self.0 & other.0 == other.0
    }

    pub fn insert(&mut self, other: Modifiers) {
        self.0 |= other.0;
    }

    /// From the raw value of `NSEvent.ModifierFlags`.
    /// Ignores flags other than the four modifiers, such as Caps Lock and Fn.
    pub fn from_event_flags(flags: usize) -> Self {
        Self::ALL.iter().filter(|each| flags & each.flag != 0).fold(Self::NONE, |all, each| all | each.modifier)
    }

    /// From a Carbon modifier mask, as hotkeys and system shortcuts use.
    pub fn from_carbon(mask: i64) -> Self {
        Self::ALL
            .iter()
            .filter(|each| mask & i64::from(each.carbon_mask) != 0)
            .fold(Self::NONE, |all, each| all | each.modifier)
    }

    fn included(self) -> impl Iterator<Item = &'static Description> {
        Self::ALL.iter().filter(move |each| self.contains(each.modifier))
    }

    /// The raw value of the matching `NSEvent.ModifierFlags`.
    pub fn event_flags(self) -> usize {
        self.included().fold(0, |flags, each| flags | each.flag)
    }

    pub fn carbon(self) -> u32 {
        self.included().fold(0, |mask, each| mask | each.carbon_mask)
    }

    /// For display, e.g. `⌃⌥`.
    pub fn glyphs(self) -> String {
        self.included().map(|each| each.glyph).collect()
    }

    pub(crate) fn names(self) -> Vec<&'static str> {
        self.included().map(|each| each.names[0]).collect()
    }
}

impl BitOr for Modifiers {
    type Output = Modifiers;

    fn bitor(self, other: Modifiers) -> Modifiers {
        Modifiers(self.0 | other.0)
    }
}

impl BitOrAssign for Modifiers {
    fn bitor_assign(&mut self, other: Modifiers) {
        self.insert(other);
    }
}

impl fmt::Debug for Modifiers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Modifiers({})", self.names().join("+"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::key::code;
    use serde_json::Value;

    fn fixture() -> Value {
        serde_json::from_str(include_str!("../tests/fixtures/keys.json")).unwrap()
    }

    #[test]
    fn modifiers_convert_between_systems() {
        let all = Modifiers::CONTROL | Modifiers::OPTION | Modifiers::SHIFT | Modifiers::COMMAND;
        assert_eq!(all.event_flags(), 1 << 18 | 1 << 19 | 1 << 17 | 1 << 20);
        assert_eq!(all.carbon(), 4096 | 2048 | 512 | 256);
        assert_eq!(Modifiers::from_carbon(4096 | 256), Modifiers::CONTROL | Modifiers::COMMAND);
        // Command with Caps Lock, Fn and the numeric pad flag.
        assert_eq!(Modifiers::from_event_flags(1 << 20 | 1 << 16 | 1 << 23 | 1 << 21), Modifiers::COMMAND);
    }

    #[test]
    fn modifiers_convert_as_in_swift() {
        let fixture = fixture();
        let sets = fixture["modifiers"].as_array().unwrap();
        assert_eq!(sets.len(), 16);
        for set in sets {
            let modifiers = Modifiers::from_bits(set["raw"].as_u64().unwrap() as u8);
            assert_eq!(u64::from(modifiers.carbon()), set["carbon"].as_u64().unwrap());
            assert_eq!(modifiers.event_flags() as u64, set["eventFlags"].as_u64().unwrap());
            assert_eq!(modifiers.glyphs(), set["glyphs"].as_str().unwrap());
            let names: Vec<&str> = set["names"].as_array().unwrap().iter().map(|name| name.as_str().unwrap()).collect();
            assert_eq!(modifiers.names(), names);
        }
        for case in fixture["carbonMasks"].as_array().unwrap() {
            let modifiers = Modifiers::from_carbon(case["mask"].as_i64().unwrap());
            assert_eq!(u64::from(modifiers.bits()), case["raw"].as_u64().unwrap(), "{case}");
        }
        for case in fixture["eventFlags"].as_array().unwrap() {
            let modifiers = Modifiers::from_event_flags(case["flags"].as_u64().unwrap() as usize);
            assert_eq!(u64::from(modifiers.bits()), case["raw"].as_u64().unwrap(), "{case}");
        }
    }

    #[test]
    fn shortcuts_need_a_modifier_or_a_function_key() {
        assert!(KeyCombo::parse("cmd+c").unwrap().is_usable_as_shortcut());
        assert!(KeyCombo::parse("f12").unwrap().is_usable_as_shortcut());
        assert!(!KeyCombo::parse("c").unwrap().is_usable_as_shortcut());
        assert!(!KeyCombo::parse("left").unwrap().is_usable_as_shortcut());
    }

    #[test]
    fn text_round_trips() {
        let all = Modifiers::CONTROL | Modifiers::OPTION | Modifiers::SHIFT | Modifiers::COMMAND;
        let cases = [
            ("alt+cmd+left", code::LEFT_ARROW, Modifiers::OPTION | Modifiers::COMMAND),
            ("ctrl+alt+shift+cmd+z", code::ANSI_Z, all),
            ("f5", code::F5, Modifiers::NONE),
            ("cmd+=", code::ANSI_EQUAL, Modifiers::COMMAND),
            ("ctrl+keypadplus", code::ANSI_KEYPAD_PLUS, Modifiers::CONTROL),
            ("ctrl+key#10", code::ISO_SECTION, Modifiers::CONTROL),
        ];
        for (text, key_code, modifiers) in cases {
            let combo = KeyCombo::parse(text).unwrap();
            assert_eq!(combo, KeyCombo::new(key_code, modifiers));
            assert_eq!(combo.to_string(), text);
        }
    }

    #[test]
    fn every_key_code_round_trips() {
        for key_code in 0..=127 {
            let combo = KeyCombo::new(key_code, Modifiers::COMMAND);
            assert_eq!(KeyCombo::parse(&combo.to_string()), Some(combo));
        }
    }

    #[test]
    fn parsing_accepts_aliases_case_and_spaces() {
        assert_eq!(KeyCombo::parse(" Command + OPTION + Left "), KeyCombo::parse("alt+cmd+left"));
        assert_eq!(KeyCombo::parse("control+c"), KeyCombo::parse("ctrl+c"));
    }

    #[test]
    fn parsing_rejects_nonsense() {
        for text in ["", "cmd+", "cmd+nope", "hyper+c", "+", "key#70000"] {
            assert_eq!(KeyCombo::parse(text), None, "{text}");
            assert_eq!(text.parse::<KeyCombo>(), Err(ParseKeyComboError(text.to_owned())));
        }
        assert_eq!("alt+cmd+left".parse(), Ok(KeyCombo::parse("alt+cmd+left").unwrap()));
    }

    #[test]
    fn texts_parse_and_are_written_as_in_swift() {
        let fixture = fixture();
        let cases = fixture["parsed"].as_array().unwrap();
        assert_eq!(cases.len(), 299);
        for case in cases {
            let text = case["text"].as_str().unwrap();
            let Some(combo) = KeyCombo::parse(text) else {
                assert!(case.get("keyCode").is_none(), "{text:?} is a combo in Swift");
                continue;
            };
            assert_eq!(Some(u64::from(combo.key_code)), case["keyCode"].as_u64(), "key of {text:?}");
            assert_eq!(Some(u64::from(combo.modifiers.bits())), case["modifiers"].as_u64(), "modifiers of {text:?}");
            assert_eq!(Some(combo.to_string().as_str()), case["description"].as_str(), "{text:?}");
            assert_eq!(Some(combo.is_usable_as_shortcut()), case["isUsableAsShortcut"].as_bool(), "{text:?}");
        }
    }
}
