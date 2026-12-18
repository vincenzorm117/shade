//! What is known about individual keys, independent of the keyboard layout.

use std::collections::HashMap;
use std::sync::LazyLock;

/// Virtual key codes: positions on the keyboard, named after what a US keyboard has there.
/// The values of the `kVK_…` constants in Carbon's `Events.h`.
#[rustfmt::skip]
pub mod code {
    pub const ANSI_A: u16 = 0x00; pub const ANSI_S: u16 = 0x01; pub const ANSI_D: u16 = 0x02;
    pub const ANSI_F: u16 = 0x03; pub const ANSI_H: u16 = 0x04; pub const ANSI_G: u16 = 0x05;
    pub const ANSI_Z: u16 = 0x06; pub const ANSI_X: u16 = 0x07; pub const ANSI_C: u16 = 0x08;
    pub const ANSI_V: u16 = 0x09; pub const ISO_SECTION: u16 = 0x0A; pub const ANSI_B: u16 = 0x0B;
    pub const ANSI_Q: u16 = 0x0C; pub const ANSI_W: u16 = 0x0D; pub const ANSI_E: u16 = 0x0E;
    pub const ANSI_R: u16 = 0x0F; pub const ANSI_Y: u16 = 0x10; pub const ANSI_T: u16 = 0x11;
    pub const ANSI_1: u16 = 0x12; pub const ANSI_2: u16 = 0x13; pub const ANSI_3: u16 = 0x14;
    pub const ANSI_4: u16 = 0x15; pub const ANSI_6: u16 = 0x16; pub const ANSI_5: u16 = 0x17;
    pub const ANSI_EQUAL: u16 = 0x18; pub const ANSI_9: u16 = 0x19; pub const ANSI_7: u16 = 0x1A;
    pub const ANSI_MINUS: u16 = 0x1B; pub const ANSI_8: u16 = 0x1C; pub const ANSI_0: u16 = 0x1D;
    pub const ANSI_RIGHT_BRACKET: u16 = 0x1E; pub const ANSI_O: u16 = 0x1F; pub const ANSI_U: u16 = 0x20;
    pub const ANSI_LEFT_BRACKET: u16 = 0x21; pub const ANSI_I: u16 = 0x22; pub const ANSI_P: u16 = 0x23;
    pub const RETURN: u16 = 0x24; pub const ANSI_L: u16 = 0x25; pub const ANSI_J: u16 = 0x26;
    pub const ANSI_QUOTE: u16 = 0x27; pub const ANSI_K: u16 = 0x28; pub const ANSI_SEMICOLON: u16 = 0x29;
    pub const ANSI_BACKSLASH: u16 = 0x2A; pub const ANSI_COMMA: u16 = 0x2B; pub const ANSI_SLASH: u16 = 0x2C;
    pub const ANSI_N: u16 = 0x2D; pub const ANSI_M: u16 = 0x2E; pub const ANSI_PERIOD: u16 = 0x2F;
    pub const TAB: u16 = 0x30; pub const SPACE: u16 = 0x31; pub const ANSI_GRAVE: u16 = 0x32;
    pub const DELETE: u16 = 0x33; pub const ESCAPE: u16 = 0x35; pub const COMMAND: u16 = 0x37;
    pub const F17: u16 = 0x40; pub const ANSI_KEYPAD_DECIMAL: u16 = 0x41;
    pub const ANSI_KEYPAD_MULTIPLY: u16 = 0x43; pub const ANSI_KEYPAD_PLUS: u16 = 0x45;
    pub const ANSI_KEYPAD_CLEAR: u16 = 0x47; pub const ANSI_KEYPAD_DIVIDE: u16 = 0x4B;
    pub const ANSI_KEYPAD_ENTER: u16 = 0x4C; pub const ANSI_KEYPAD_MINUS: u16 = 0x4E;
    pub const F18: u16 = 0x4F; pub const F19: u16 = 0x50; pub const ANSI_KEYPAD_EQUALS: u16 = 0x51;
    pub const ANSI_KEYPAD_0: u16 = 0x52; pub const ANSI_KEYPAD_1: u16 = 0x53; pub const ANSI_KEYPAD_2: u16 = 0x54;
    pub const ANSI_KEYPAD_3: u16 = 0x55; pub const ANSI_KEYPAD_4: u16 = 0x56; pub const ANSI_KEYPAD_5: u16 = 0x57;
    pub const ANSI_KEYPAD_6: u16 = 0x58; pub const ANSI_KEYPAD_7: u16 = 0x59; pub const F20: u16 = 0x5A;
    pub const ANSI_KEYPAD_8: u16 = 0x5B; pub const ANSI_KEYPAD_9: u16 = 0x5C;
    pub const F5: u16 = 0x60; pub const F6: u16 = 0x61; pub const F7: u16 = 0x62; pub const F3: u16 = 0x63;
    pub const F8: u16 = 0x64; pub const F9: u16 = 0x65; pub const F11: u16 = 0x67; pub const F13: u16 = 0x69;
    pub const F16: u16 = 0x6A; pub const F14: u16 = 0x6B; pub const F10: u16 = 0x6D; pub const F12: u16 = 0x6F;
    pub const F15: u16 = 0x71; pub const HELP: u16 = 0x72; pub const HOME: u16 = 0x73;
    pub const PAGE_UP: u16 = 0x74; pub const FORWARD_DELETE: u16 = 0x75; pub const F4: u16 = 0x76;
    pub const END: u16 = 0x77; pub const F2: u16 = 0x78; pub const PAGE_DOWN: u16 = 0x79; pub const F1: u16 = 0x7A;
    pub const LEFT_ARROW: u16 = 0x7B; pub const RIGHT_ARROW: u16 = 0x7C; pub const DOWN_ARROW: u16 = 0x7D;
    pub const UP_ARROW: u16 = 0x7E;
}

use code::*;

/// F1 to F20, in order.
const FUNCTION_KEY_CODES: [u16; 20] =
    [F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20];

pub fn is_function_key(code: u16) -> bool {
    FUNCTION_KEY_CODES.contains(&code)
}

/// A key that looks the same on every layout.
pub struct Special {
    pub name: String,
    pub glyph: String,
    /// What `NSMenuItem.keyEquivalent` expects for this key.
    pub menu_equivalent: String,
}

/// The characters AppKit uses for keys without one of their own (`NS…FunctionKey`).
#[rustfmt::skip]
mod function_key {
    pub const UP_ARROW: u32 = 0xF700; pub const DOWN_ARROW: u32 = 0xF701; pub const LEFT_ARROW: u32 = 0xF702;
    pub const RIGHT_ARROW: u32 = 0xF703; pub const F1: u32 = 0xF704; pub const DELETE: u32 = 0xF728;
    pub const HOME: u32 = 0xF729; pub const END: u32 = 0xF72B; pub const PAGE_UP: u32 = 0xF72C;
    pub const PAGE_DOWN: u32 = 0xF72D; pub const CLEAR_LINE: u32 = 0xF739; pub const HELP: u32 = 0xF746;
}

static SPECIAL: LazyLock<HashMap<u16, Special>> = LazyLock::new(|| {
    fn character(code: u32) -> String {
        char::from_u32(code).unwrap_or(' ').to_string()
    }
    fn special(name: &str, glyph: &str, menu_equivalent: String) -> Special {
        Special { name: name.to_owned(), glyph: glyph.to_owned(), menu_equivalent }
    }
    let mut keys = HashMap::from([
        (LEFT_ARROW, special("left", "←", character(function_key::LEFT_ARROW))),
        (RIGHT_ARROW, special("right", "→", character(function_key::RIGHT_ARROW))),
        (UP_ARROW, special("up", "↑", character(function_key::UP_ARROW))),
        (DOWN_ARROW, special("down", "↓", character(function_key::DOWN_ARROW))),
        (HOME, special("home", "↖", character(function_key::HOME))),
        (END, special("end", "↘", character(function_key::END))),
        (PAGE_UP, special("pageup", "⇞", character(function_key::PAGE_UP))),
        (PAGE_DOWN, special("pagedown", "⇟", character(function_key::PAGE_DOWN))),
        (HELP, special("help", "Help", character(function_key::HELP))),
        (FORWARD_DELETE, special("forwarddelete", "⌦", character(function_key::DELETE))),
        (DELETE, special("delete", "⌫", "\u{8}".to_owned())),
        (RETURN, special("return", "↩", "\r".to_owned())),
        (TAB, special("tab", "⇥", "\t".to_owned())),
        (SPACE, special("space", "Space", " ".to_owned())),
        (ESCAPE, special("escape", "⎋", "\u{1b}".to_owned())),
        (ANSI_KEYPAD_ENTER, special("keypadenter", "⌤", "\u{3}".to_owned())),
        (ANSI_KEYPAD_CLEAR, special("keypadclear", "⌧", character(function_key::CLEAR_LINE))),
    ]);
    let keypad = [
        (ANSI_KEYPAD_DECIMAL, "decimal", "."),
        (ANSI_KEYPAD_MULTIPLY, "multiply", "*"),
        (ANSI_KEYPAD_PLUS, "plus", "+"),
        (ANSI_KEYPAD_DIVIDE, "divide", "/"),
        (ANSI_KEYPAD_MINUS, "minus", "-"),
        (ANSI_KEYPAD_EQUALS, "equals", "="),
        (ANSI_KEYPAD_0, "0", "0"),
        (ANSI_KEYPAD_1, "1", "1"),
        (ANSI_KEYPAD_2, "2", "2"),
        (ANSI_KEYPAD_3, "3", "3"),
        (ANSI_KEYPAD_4, "4", "4"),
        (ANSI_KEYPAD_5, "5", "5"),
        (ANSI_KEYPAD_6, "6", "6"),
        (ANSI_KEYPAD_7, "7", "7"),
        (ANSI_KEYPAD_8, "8", "8"),
        (ANSI_KEYPAD_9, "9", "9"),
    ];
    for (code, name, symbol) in keypad {
        keys.insert(code, special(&format!("keypad{name}"), symbol, symbol.to_owned()));
    }
    for (number, code) in (1..).zip(FUNCTION_KEY_CODES) {
        let menu_equivalent = character(function_key::F1 + number - 1);
        keys.insert(code, special(&format!("f{number}"), &format!("F{number}"), menu_equivalent));
    }
    keys
});

pub fn special(code: u16) -> Option<&'static Special> {
    SPECIAL.get(&code)
}

/// Names of the remaining keys, after their position on a US keyboard.
#[rustfmt::skip]
const ANSI_NAMES: [(u16, &str); 47] = [
    (ANSI_A, "a"), (ANSI_B, "b"), (ANSI_C, "c"), (ANSI_D, "d"), (ANSI_E, "e"),
    (ANSI_F, "f"), (ANSI_G, "g"), (ANSI_H, "h"), (ANSI_I, "i"), (ANSI_J, "j"),
    (ANSI_K, "k"), (ANSI_L, "l"), (ANSI_M, "m"), (ANSI_N, "n"), (ANSI_O, "o"),
    (ANSI_P, "p"), (ANSI_Q, "q"), (ANSI_R, "r"), (ANSI_S, "s"), (ANSI_T, "t"),
    (ANSI_U, "u"), (ANSI_V, "v"), (ANSI_W, "w"), (ANSI_X, "x"), (ANSI_Y, "y"),
    (ANSI_Z, "z"),
    (ANSI_0, "0"), (ANSI_1, "1"), (ANSI_2, "2"), (ANSI_3, "3"), (ANSI_4, "4"),
    (ANSI_5, "5"), (ANSI_6, "6"), (ANSI_7, "7"), (ANSI_8, "8"), (ANSI_9, "9"),
    (ANSI_EQUAL, "="), (ANSI_MINUS, "-"), (ANSI_LEFT_BRACKET, "["),
    (ANSI_RIGHT_BRACKET, "]"), (ANSI_QUOTE, "'"), (ANSI_SEMICOLON, ";"),
    (ANSI_BACKSLASH, "\\"), (ANSI_COMMA, ","), (ANSI_SLASH, "/"),
    (ANSI_PERIOD, "."), (ANSI_GRAVE, "`"),
];

fn ansi_name(code: u16) -> Option<&'static str> {
    ANSI_NAMES.iter().find(|(candidate, _)| *candidate == code).map(|(_, name)| *name)
}

static CODES_BY_NAME: LazyLock<HashMap<&'static str, u16>> = LazyLock::new(|| {
    let special = SPECIAL.iter().map(|(code, key)| (key.name.as_str(), *code));
    special.chain(ANSI_NAMES.iter().map(|(code, name)| (*name, *code))).collect()
});

/// Keys without a name, such as those found only on ISO and JIS keyboards, are written by number.
const NUMBER_PREFIX: &str = "key#";

pub fn name(code: u16) -> String {
    match (special(code), ansi_name(code)) {
        (Some(special), _) => special.name.clone(),
        (None, Some(name)) => name.to_owned(),
        (None, None) => format!("{NUMBER_PREFIX}{code}"),
    }
}

pub fn code_named(name: &str) -> Option<u16> {
    if let Some(code) = CODES_BY_NAME.get(name) {
        return Some(*code);
    }
    parse_number(name.strip_prefix(NUMBER_PREFIX)?)
}

/// Reads a number as Swift's `UInt16(_:)` does: ASCII digits after an optional sign, where
/// a minus sign is only fine in front of zero.
fn parse_number(text: &str) -> Option<u16> {
    let (is_negative, digits) = match text.as_bytes().first()? {
        b'-' => (true, &text[1..]),
        b'+' => (false, &text[1..]),
        _ => (false, text),
    };
    if digits.is_empty() || !digits.bytes().all(|digit| digit.is_ascii_digit()) {
        return None;
    }
    let number: u16 = digits.parse().ok()?;
    (!is_negative || number == 0).then_some(number)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    #[test]
    fn keys_are_named_and_shown_as_in_swift() {
        let fixture: Value = serde_json::from_str(include_str!("../tests/fixtures/keys.json")).unwrap();
        let keys = fixture["keys"].as_array().unwrap();
        assert_eq!(keys.len(), 203);
        for key in keys {
            let code = u16::try_from(key["code"].as_u64().unwrap()).unwrap();
            assert_eq!(name(code), key["name"].as_str().unwrap(), "name of {code}");
            assert_eq!(is_function_key(code), key["isFunctionKey"].as_bool().unwrap(), "{code}");
            assert_eq!(special(code).map(|key| key.glyph.as_str()), key["glyph"].as_str(), "glyph of {code}");
            assert_eq!(
                special(code).map(|key| key.menu_equivalent.as_str()),
                key["menuEquivalent"].as_str(),
                "menu equivalent of {code}"
            );
            assert_eq!(code_named(&name(code)), Some(code));
        }
    }

    #[test]
    fn numbers_are_read_as_in_swift() {
        assert_eq!(code_named("key#10"), Some(10));
        assert_eq!(code_named("key#007"), Some(7));
        assert_eq!(code_named("key#+7"), Some(7));
        assert_eq!(code_named("key#-0"), Some(0));
        assert_eq!(code_named("key#65535"), Some(65535));
        for text in ["key#", "key#-1", "key#65536", "key#1e2", "key# 5", "key#٣", "key#+", "key#-", "KEY#5"] {
            assert_eq!(code_named(text), None, "{text}");
        }
    }
}
