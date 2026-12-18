//! Reads JSON the way Foundation's `JSONDecoder` does, as far as shortcut files need it.
//!
//! People edit these files by hand, and Foundation is forgiving in ways that other JSON
//! readers aren't. To keep reading every file the Swift version of the store could read:
//!
//! - UTF-16 and UTF-32 are accepted, as are byte order marks.
//! - A comma may follow the last element of an object or an array.
//! - The first pass only looks at the structure. Strings and numbers aren't checked until
//!   their value is asked for, so a broken one in an entry that nobody reads does no harm.
//! - When a key occurs more than once, its first value counts.
//!
//! The structure follows `JSONScanner.swift` in swift-foundation.

use std::borrow::Cow;
use std::fmt;
use std::ops::Range;

/// Why a text isn't the JSON object that was expected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonError {
    /// The bytes aren't valid in the Unicode encoding they appear to be in.
    InvalidEncoding,
    UnexpectedEnd,
    UnexpectedCharacter {
        byte: u8,
        offset: usize,
    },
    /// Arrays and objects are nested more than 512 deep.
    TooDeep,
    InvalidString {
        offset: usize,
    },
    /// The text is valid JSON, but not an object.
    NotAnObject,
}

impl fmt::Display for JsonError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEncoding => write!(formatter, "the text isn't valid Unicode"),
            Self::UnexpectedEnd => write!(formatter, "the JSON ends unexpectedly"),
            Self::UnexpectedCharacter { byte, offset } => {
                write!(formatter, "unexpected character {:?} at byte {offset} of the JSON", char::from(*byte))
            }
            Self::TooDeep => write!(formatter, "the JSON is nested too deeply"),
            Self::InvalidString { offset } => write!(formatter, "invalid string at byte {offset} of the JSON"),
            Self::NotAnObject => write!(formatter, "the JSON isn't an object"),
        }
    }
}

impl std::error::Error for JsonError {}

/// The value of an entry in the top-level object.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    Null,
    /// `None` if the string turned out to be invalid when it was read.
    String(Option<String>),
    /// A number, a boolean, an array or an object.
    Other,
}

/// The entries of the object that `bytes` consists of, in the order they are written.
/// Of entries with the same key, only the first is returned.
pub(crate) fn read_object(bytes: &[u8]) -> Result<Vec<(String, Value)>, JsonError> {
    let text = utf8(bytes)?;
    let mut scanner = Scanner { bytes: &text, index: 0, depth: 0 };
    let value = scanner.scan_value()?;
    // Ensure only white space is remaining.
    if let Some(offset) = text[scanner.index..].iter().position(|byte| !is_whitespace(*byte)) {
        let offset = scanner.index + offset;
        return Err(JsonError::UnexpectedCharacter { byte: text[offset], offset });
    }
    let Scanned::Object(scanned) = value else { return Err(JsonError::NotAnObject) };

    let mut entries: Vec<(String, Value)> = Vec::with_capacity(scanned.len());
    for (key, value) in scanned {
        // A key that can't be read fails the whole object, unlike a value.
        let key = string_value(&text, key)?;
        if entries.iter().any(|(existing, _)| *existing == key) {
            continue;
        }
        let value = match value {
            Scanned::Null => Value::Null,
            Scanned::String(range) => Value::String(string_value(&text, range).ok()),
            Scanned::Object(_) | Scanned::Other => Value::Other,
        };
        entries.push((key, value));
    }
    Ok(entries)
}

// Encodings

/// Converts JSON in any of the encodings of RFC 4627, with or without a byte order mark,
/// to UTF-8 without one. Text that is taken for UTF-8 is passed on unchecked.
fn utf8(bytes: &[u8]) -> Result<Cow<'_, [u8]>, JsonError> {
    #[derive(PartialEq)]
    enum Encoding {
        Utf8,
        Utf16 { is_big_endian: bool },
        Utf32 { is_big_endian: bool },
    }
    use Encoding::*;

    let byte = |index: usize| bytes.get(index).copied();
    // An explicit byte order mark comes first. Otherwise, as the first two characters of a
    // JSON text are always ASCII, the first four bytes show the encoding.
    let (encoding, mark_length) = match (byte(0), byte(1), byte(2), byte(3)) {
        (Some(0), Some(0), Some(0xFE), Some(0xFF)) => (Utf32 { is_big_endian: true }, 4),
        (Some(0xFE), Some(0xFF), Some(0), Some(0)) => (Utf32 { is_big_endian: false }, 4),
        (Some(0xFE), Some(0xFF), _, _) => (Utf16 { is_big_endian: true }, 2),
        (Some(0xFF), Some(0xFE), _, _) => (Utf16 { is_big_endian: false }, 2),
        (Some(0xEF), Some(0xBB), Some(0xBF), _) => (Utf8, 3),
        (Some(0), Some(0), Some(0), Some(1..)) => (Utf32 { is_big_endian: true }, 0),
        (Some(0), Some(1..), Some(0), Some(1..)) => (Utf16 { is_big_endian: true }, 0),
        (Some(1..), Some(0), Some(0), Some(0)) => (Utf32 { is_big_endian: false }, 0),
        (Some(1..), Some(0), Some(1..), Some(0)) => (Utf16 { is_big_endian: false }, 0),
        (Some(0), Some(1..), None, None) => (Utf16 { is_big_endian: true }, 0),
        (Some(1..), Some(0), None, None) => (Utf16 { is_big_endian: false }, 0),
        _ => (Utf8, 0),
    };
    let bytes = &bytes[mark_length..];
    let text: String = match encoding {
        Utf8 => return Ok(Cow::Borrowed(bytes)),
        // A last byte that is only half a code unit is ignored.
        Utf16 { is_big_endian } => {
            let units = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|unit| if is_big_endian { u16::from_be_bytes(*unit) } else { u16::from_le_bytes(*unit) });
            char::decode_utf16(units).collect::<Result<_, _>>().map_err(|_| JsonError::InvalidEncoding)?
        }
        Utf32 { is_big_endian } => bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|unit| {
                char::from_u32(if is_big_endian { u32::from_be_bytes(*unit) } else { u32::from_le_bytes(*unit) })
            })
            .collect::<Option<_>>()
            .ok_or(JsonError::InvalidEncoding)?,
    };
    Ok(Cow::Owned(text.into_bytes()))
}

// Structure

/// What the first pass found, with strings as the bytes between their quotes.
enum Scanned {
    Null,
    String(Range<usize>),
    Object(Vec<(Range<usize>, Scanned)>),
    /// A number, a boolean or an array.
    Other,
}

struct Scanner<'a> {
    bytes: &'a [u8],
    index: usize,
    depth: usize,
}

fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\r' | b'\n' | b'\t')
}

impl Scanner<'_> {
    const MAXIMUM_DEPTH: usize = 512;

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.index).copied()
    }

    fn unexpected(&self) -> JsonError {
        match self.peek() {
            Some(byte) => JsonError::UnexpectedCharacter { byte, offset: self.index },
            None => JsonError::UnexpectedEnd,
        }
    }

    /// Skips white space and returns the byte after it, without consuming it.
    fn consume_whitespace(&mut self) -> Result<u8, JsonError> {
        while let Some(byte) = self.peek() {
            if !is_whitespace(byte) {
                return Ok(byte);
            }
            self.index += 1;
        }
        Err(JsonError::UnexpectedEnd)
    }

    fn scan_value(&mut self) -> Result<Scanned, JsonError> {
        match self.consume_whitespace()? {
            b'"' => self.scan_string().map(Scanned::String),
            b'{' => self.scan_object(),
            b'[' => self.scan_array(),
            b't' => self.expect("true").map(|()| Scanned::Other),
            b'f' => self.expect("false").map(|()| Scanned::Other),
            b'n' => self.expect("null").map(|()| Scanned::Null),
            b'-' | b'0'..=b'9' => {
                self.skip_number();
                Ok(Scanned::Other)
            }
            _ => Err(self.unexpected()),
        }
    }

    fn expect(&mut self, word: &str) -> Result<(), JsonError> {
        let rest = &self.bytes[self.index..];
        if rest.len() < word.len() {
            return Err(JsonError::UnexpectedEnd);
        }
        if let Some(mismatch) = word.bytes().zip(rest).position(|(expected, byte)| expected != *byte) {
            self.index += mismatch;
            return Err(self.unexpected());
        }
        self.index += word.len();
        Ok(())
    }

    /// Whether these characters make up a number is only checked when the number is read,
    /// which shortcut files never do.
    fn skip_number(&mut self) {
        self.index += 1;
        while matches!(self.peek(), Some(b'0'..=b'9' | b'.' | b'+' | b'-' | b'e' | b'E')) {
            self.index += 1;
        }
    }

    fn enter(&mut self) -> Result<(), JsonError> {
        if self.depth >= Self::MAXIMUM_DEPTH {
            return Err(JsonError::TooDeep);
        }
        self.depth += 1;
        Ok(())
    }

    fn scan_array(&mut self) -> Result<Scanned, JsonError> {
        self.index += 1;
        self.enter()?;
        if self.consume_whitespace()? == b']' {
            self.index += 1;
        } else {
            loop {
                self.scan_value()?;
                match self.consume_whitespace()? {
                    b']' => break self.index += 1,
                    b',' => {
                        self.index += 1;
                        // Foundation supports trailing commas.
                        if self.consume_whitespace()? == b']' {
                            break self.index += 1;
                        }
                    }
                    _ => return Err(self.unexpected()),
                }
            }
        }
        self.depth -= 1;
        Ok(Scanned::Other)
    }

    fn scan_object(&mut self) -> Result<Scanned, JsonError> {
        self.index += 1;
        self.enter()?;
        let mut entries = Vec::new();
        if self.consume_whitespace()? == b'}' {
            self.index += 1;
        } else {
            loop {
                let key = self.scan_string()?;
                if self.consume_whitespace()? != b':' {
                    return Err(self.unexpected());
                }
                self.index += 1;
                entries.push((key, self.scan_value()?));
                match self.consume_whitespace()? {
                    b'}' => break self.index += 1,
                    b',' => {
                        self.index += 1;
                        // Foundation supports trailing commas.
                        if self.consume_whitespace()? == b'}' {
                            break self.index += 1;
                        }
                    }
                    _ => return Err(self.unexpected()),
                }
            }
        }
        self.depth -= 1;
        Ok(Scanned::Object(entries))
    }

    /// Finds the end of a string and returns the range between its quotes.
    /// What is in the string is left for [`string_value`] to check.
    fn scan_string(&mut self) -> Result<Range<usize>, JsonError> {
        if self.peek() != Some(b'"') {
            return Err(self.unexpected());
        }
        self.index += 1;
        let start = self.index;
        loop {
            match self.peek().ok_or(JsonError::UnexpectedEnd)? {
                b'"' => {
                    self.index += 1;
                    return Ok(start..self.index - 1);
                }
                b'\\' => {
                    self.index += 1;
                    let escaped = self.peek().ok_or(JsonError::UnexpectedEnd)?;
                    self.index += 1;
                    if escaped == b'u' {
                        // Just make sure that the string doesn't end prematurely.
                        let digits = self.bytes.get(self.index..self.index + 4).ok_or(JsonError::UnexpectedEnd)?;
                        if digits.contains(&b'"') {
                            return Err(JsonError::InvalidString { offset: self.index });
                        }
                        self.index += 4;
                    }
                }
                _ => self.index += 1,
            }
        }
    }
}

// Strings

/// The text of the string whose content is at `range`, which [`Scanner::scan_string`] found.
fn string_value(bytes: &[u8], range: Range<usize>) -> Result<String, JsonError> {
    let invalid = |offset: usize| JsonError::InvalidString { offset };
    let mut output = String::with_capacity(range.len());
    let mut index = range.start;
    let mut chunk_start = index;
    let append_chunk = |output: &mut String, chunk: Range<usize>| -> Result<(), JsonError> {
        output.push_str(std::str::from_utf8(&bytes[chunk.clone()]).map_err(|_| invalid(chunk.start))?);
        Ok(())
    };
    // The scanner made sure that four bytes follow every `\u`.
    let hex = |index: usize| -> Result<u16, JsonError> {
        let digits = std::str::from_utf8(&bytes[index..index + 4]).map_err(|_| invalid(index))?;
        if !digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            return Err(invalid(index));
        }
        u16::from_str_radix(digits, 16).map_err(|_| invalid(index))
    };

    while index < range.end {
        match bytes[index] {
            b'\\' => {
                append_chunk(&mut output, chunk_start..index)?;
                index += 1;
                let character = match bytes[index] {
                    b'"' => '"',
                    b'\\' => '\\',
                    b'/' => '/',
                    b'b' => '\u{08}',
                    b'f' => '\u{0C}',
                    b'n' => '\n',
                    b'r' => '\r',
                    b't' => '\t',
                    b'u' => {
                        let unit = hex(index + 1)?;
                        index += 4;
                        if (0xD800..0xDC00).contains(&unit) {
                            // A lead surrogate must be followed by a trail surrogate.
                            if bytes.get(index + 1..index + 3) != Some(b"\\u") {
                                return Err(invalid(index + 1));
                            }
                            let trail = hex(index + 3)?;
                            index += 6;
                            let pair = char::decode_utf16([unit, trail]).next();
                            pair.and_then(Result::ok).ok_or(invalid(index))?
                        } else {
                            char::from_u32(u32::from(unit)).ok_or(invalid(index))?
                        }
                    }
                    _ => return Err(invalid(index)),
                };
                output.push(character);
                index += 1;
                chunk_start = index;
            }
            // Control characters must be escaped.
            0x00..0x20 => return Err(invalid(index)),
            _ => index += 1,
        }
    }
    append_chunk(&mut output, chunk_start..index)?;
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entries(text: &str) -> Result<Vec<(String, Value)>, JsonError> {
        read_object(text.as_bytes())
    }

    fn string(text: &str) -> Value {
        Value::String(Some(text.to_owned()))
    }

    #[test]
    fn entries_are_read_in_order() {
        assert_eq!(
            entries(r#" { "a" : "x", "b": null, "c": 1.5e3, "d": [true, {"e": false}], "f": {} } "#),
            Ok(vec![
                ("a".to_owned(), string("x")),
                ("b".to_owned(), Value::Null),
                ("c".to_owned(), Value::Other),
                ("d".to_owned(), Value::Other),
                ("f".to_owned(), Value::Other),
            ])
        );
        assert_eq!(entries("{}"), Ok(vec![]));
    }

    #[test]
    fn escapes_are_resolved() {
        assert_eq!(
            entries(r#"{"\u0041\n": "\"\\\/\b\f\n\r\t\u00e9\uD83D\uDE00\u0000"}"#),
            Ok(vec![("A\n".to_owned(), string("\"\\/\u{8}\u{c}\n\r\té😀\0"))])
        );
    }

    #[test]
    fn the_first_of_equal_keys_counts() {
        assert_eq!(entries(r#"{"a": "x", "a": "y", "\u0061": null}"#), Ok(vec![("a".to_owned(), string("x"))]));
    }

    #[test]
    fn trailing_commas_are_fine() {
        assert_eq!(entries(r#"{"a": [1, 2,], }"#), Ok(vec![("a".to_owned(), Value::Other)]));
        assert!(entries(r#"{"a": 1,,}"#).is_err());
        assert!(entries("{,}").is_err());
    }

    #[test]
    fn broken_values_only_spoil_themselves() {
        assert_eq!(
            entries(
                "{\"a\": \"\\q\", \"b\": \"\\uD800\", \"c\": \"\t\", \"d\": 1.2.3, \"e\": [\"\\q\"], \"f\": \"x\"}"
            ),
            Ok(vec![
                ("a".to_owned(), Value::String(None)),
                ("b".to_owned(), Value::String(None)),
                ("c".to_owned(), Value::String(None)),
                ("d".to_owned(), Value::Other),
                ("e".to_owned(), Value::Other),
                ("f".to_owned(), string("x")),
            ])
        );
    }

    #[test]
    fn broken_keys_spoil_everything() {
        assert_eq!(entries(r#"{"a": 1, "\q": 2}"#), Err(JsonError::InvalidString { offset: 11 }));
    }

    #[test]
    fn other_values_and_broken_structure_are_errors() {
        assert_eq!(entries("[]"), Err(JsonError::NotAnObject));
        assert_eq!(entries("null"), Err(JsonError::NotAnObject));
        assert_eq!(entries(""), Err(JsonError::UnexpectedEnd));
        assert_eq!(entries("{"), Err(JsonError::UnexpectedEnd));
        assert_eq!(entries("{} x"), Err(JsonError::UnexpectedCharacter { byte: b'x', offset: 3 }));
        assert_eq!(entries(r#"{"a": nul}"#), Err(JsonError::UnexpectedCharacter { byte: b'}', offset: 9 }));
        assert_eq!(entries("{'a': 1}"), Err(JsonError::UnexpectedCharacter { byte: b'\'', offset: 1 }));
    }

    #[test]
    fn other_encodings_are_converted() {
        let utf16: Vec<u8> = "{\"a\": \"é\"}".encode_utf16().flat_map(u16::to_le_bytes).collect();
        assert_eq!(read_object(&utf16), Ok(vec![("a".to_owned(), string("é"))]));
        let with_mark = [&[0xEF, 0xBB, 0xBF], "{}".as_bytes()].concat();
        assert_eq!(read_object(&with_mark), Ok(vec![]));
        assert_eq!(read_object(&[0x7B, 0x00, 0x20, 0x00, 0x00, 0xD8]), Err(JsonError::InvalidEncoding));
    }
}
