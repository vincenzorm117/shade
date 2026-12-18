use crate::KeyCombo;
use crate::json::{self, JsonError, Value};
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::io;
use std::path::{Path, PathBuf};

/// Saves shortcuts to a JSON file that people can read and edit:
///
/// ```json
/// { "Save" : "ctrl+alt+s", "Quit" : null }
/// ```
///
/// `null` means the shortcut was cleared on purpose. An `Id` missing from the file has no
/// saved choice, so the app's default applies.
pub struct ShortcutStore<Id> {
    path: PathBuf,
    name: fn(&Id) -> String,
    id_named: fn(&str) -> Option<Id>,
}

/// Why the shortcuts file couldn't be loaded.
#[derive(Debug)]
pub enum LoadError {
    Read(io::Error),
    Json(JsonError),
}

impl fmt::Display for LoadError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(error) => error.fmt(formatter),
            Self::Json(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for LoadError {}

impl<Id: Clone + Eq + Hash> ShortcutStore<Id> {
    /// A store for the file at `path`, where the shortcut for an `Id` is saved under
    /// `name(id)`. `id_named` does the opposite, and returns `None` for unknown names.
    pub fn new(path: impl Into<PathBuf>, name: fn(&Id) -> String, id_named: fn(&str) -> Option<Id>) -> Self {
        Self { path: path.into(), name, id_named }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The shortcuts to use: saved choices where there are any, `defaults` for the rest.
    /// Entries that can't be understood are ignored. Fails if the file exists but isn't
    /// valid JSON.
    pub fn load(&self, defaults: &HashMap<Id, KeyCombo>) -> Result<HashMap<Id, KeyCombo>, LoadError> {
        let data = match std::fs::read(&self.path) {
            Ok(data) => data,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(defaults.clone()),
            Err(error) => return Err(LoadError::Read(error)),
        };
        let mut shortcuts = defaults.clone();
        for (name, value) in json::read_object(&data).map_err(LoadError::Json)? {
            let Some(id) = (self.id_named)(&name) else { continue };
            match value {
                Value::Null => drop(shortcuts.remove(&id)),
                Value::String(Some(text)) => {
                    if let Some(combo) = KeyCombo::parse(&text) {
                        shortcuts.insert(id, combo);
                    }
                }
                Value::String(None) | Value::Other => {}
            }
        }
        Ok(shortcuts)
    }

    /// Saves the choice for every one of `ids`. Those without a shortcut are saved as cleared.
    pub fn save(&self, shortcuts: &HashMap<Id, KeyCombo>, ids: impl IntoIterator<Item = Id>) -> io::Result<()> {
        let mut entries: Vec<(String, Option<String>)> =
            ids.into_iter().map(|id| ((self.name)(&id), shortcuts.get(&id).map(KeyCombo::to_string))).collect();
        entries.sort();
        entries.dedup_by(|a, b| a.0 == b.0);

        // The format of Foundation's JSONEncoder with pretty printing and sorted keys.
        let mut text = String::from("{\n");
        for (index, (name, combo)) in entries.iter().enumerate() {
            text.push_str("  ");
            write_string(&mut text, name);
            text.push_str(" : ");
            match combo {
                Some(combo) => write_string(&mut text, combo),
                None => text.push_str("null"),
            }
            text.push_str(if index + 1 < entries.len() { ",\n" } else { "\n" });
        }
        if entries.is_empty() {
            text.push('\n');
        }
        text.push('}');

        // Write through symlinks, so that the file can live in a dotfiles repository.
        let target = resolving_symlinks(&self.path);
        if let Some(folder) = target.parent() {
            std::fs::create_dir_all(folder)?;
        }
        write_atomically(&target, text.as_bytes())
    }
}

/// Writes `text` as a JSON string, escaping what Foundation escapes. Slashes aren't.
fn write_string(output: &mut String, text: &str) {
    use fmt::Write;
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{08}' => output.push_str("\\b"),
            '\u{0C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            '\0'..'\u{20}' => write!(output, "\\u{:04x}", u32::from(character)).unwrap(),
            _ => output.push(character),
        }
    }
    output.push('"');
}

/// The file that `path` leads to once every symbolic link on the way is followed.
/// Parts that don't exist yet are kept as they are.
fn resolving_symlinks(path: &Path) -> PathBuf {
    use std::path::Component;
    let mut remaining = path.to_owned();
    // Guards against links that lead in circles.
    let mut links_left = 64;
    'walk: loop {
        let mut resolved = PathBuf::new();
        let mut components = remaining.components();
        while let Some(component) = components.next() {
            match component {
                Component::CurDir => {}
                Component::ParentDir if resolved.file_name().is_some() => drop(resolved.pop()),
                _ => {
                    let candidate = resolved.join(component);
                    if links_left > 0
                        && let Ok(destination) = std::fs::read_link(&candidate)
                    {
                        links_left -= 1;
                        // A relative destination starts from the link's folder; an absolute
                        // one replaces everything before it. Then the walk starts over.
                        remaining = resolved.join(destination).join(components.as_path());
                        continue 'walk;
                    }
                    resolved = candidate;
                }
            }
        }
        return resolved;
    }
}

/// Replaces the file in one step, so that it is never seen half written.
fn write_atomically(target: &Path, data: &[u8]) -> io::Result<()> {
    let mut name = std::ffi::OsString::from(".");
    name.push(target.file_name().ok_or(io::ErrorKind::InvalidInput)?);
    name.push(format!(".{}.tmp", std::process::id()));
    let temporary = target.with_file_name(name);
    std::fs::write(&temporary, data).and_then(|()| std::fs::rename(&temporary, target)).inspect_err(|_| {
        let _ = std::fs::remove_file(&temporary);
    })
}
