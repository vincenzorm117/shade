//! Checks the app's translations, which only fail at run time otherwise.

use objc2_foundation::{NSDictionary, NSString};
use shade_core::WindowAction;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const LANGUAGES: [&str; 5] = ["es", "fi", "fr", "it", "pt"];

fn strings(language: &str) -> BTreeMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("resources/{language}.lproj/Localizable.strings"));
    let path = NSString::from_str(path.to_str().unwrap());
    // Read the way the app's bundle reads them.
    // SAFETY: A strings file only has strings for its keys and values.
    #[allow(deprecated)]
    let list = unsafe { NSDictionary::<NSString, NSString>::dictionaryWithContentsOfFile(&path) };
    let list = list.unwrap_or_else(|| panic!("{language} isn't a list of strings"));
    let (keys, values) = list.to_vecs();
    keys.iter().zip(&values).map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

#[test]
fn translations_are_complete() {
    let english = strings("en");
    assert!(!english.is_empty());
    for language in LANGUAGES {
        let translated = strings(language);
        let keys = |strings: &BTreeMap<String, String>| strings.keys().cloned().collect::<BTreeSet<_>>();
        assert_eq!(keys(&translated), keys(&english), "{language}");
        for (key, value) in translated {
            assert!(!value.is_empty(), "{key} in {language}");
            assert_eq!(value.contains("%@"), key.contains("%@"), "placeholder in {key} in {language}");
        }
    }
}

#[test]
fn every_string_in_the_app_is_listed() {
    let english = strings("en");
    for action in WindowAction::ALL {
        assert!(english.contains_key(action.title()), "{}", action.title());
    }

    let mut files = Vec::new();
    rust_files(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut files);
    let mut found = 0;
    for file in files {
        let code = fs::read_to_string(&file).unwrap();
        for key in localized_keys(&code) {
            assert!(english.contains_key(&key), "{key} in {}", file.display());
            found += 1;
        }
    }
    // Makes sure that the search itself works.
    assert!(found >= 30, "only {found} strings found");
}

fn rust_files(directory: &Path, files: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, files);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
}

/// The string literals that `code` passes to `localized` or `localized_with`.
fn localized_keys(code: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for call in ["localized(", "localized_with("] {
        for (start, _) in code.match_indices(call) {
            // Not the end of a longer name, such as `is_localized(`.
            let before = code[..start].chars().next_back();
            if before.is_some_and(|character| character.is_alphanumeric() || character == '_') {
                continue;
            }
            let Some(literal) = code[start + call.len()..].trim_start().strip_prefix('"') else { continue };
            keys.push(unescaped_up_to_quote(literal));
        }
    }
    keys
}

/// The text of a string literal, given what follows its opening quote.
fn unescaped_up_to_quote(literal: &str) -> String {
    let mut text = String::new();
    let mut characters = literal.chars();
    while let Some(character) = characters.next() {
        match character {
            '"' => break,
            '\\' => text.extend(characters.next()),
            _ => text.push(character),
        }
    }
    text
}

#[test]
fn finds_the_keys_in_code() {
    let code = r#"
        let a = localized("Quit Shade");
        let b = localized_with("for %@", &name);
        let c = localized(
            "A long text, with \"quotes\".",
        );
        let d = localized(action.title());
        let e = is_localized("no");
    "#;
    assert_eq!(localized_keys(code).len(), 3);
    assert!(localized_keys(code).contains(&"A long text, with \"quotes\".".to_owned()));
    assert!(localized_keys(code).contains(&"for %@".to_owned()));
}
