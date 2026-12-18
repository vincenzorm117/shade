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
}
