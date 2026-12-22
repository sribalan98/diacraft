//! A file of the settings: its kind and a plain name ending in the kind's extension.

use super::{FileKind, PrefsError};
use crate::shown;

/// The most characters of a file's name before its extension.
pub const MAX_STEM_CHARS: usize = 64;

/// The most bytes of a whole file name (what common file systems allow).
const MAX_NAME_BYTES: usize = 255;

/// The device names Windows will not make a file of.
const RESERVED: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5",
    "LPT6", "LPT7", "LPT8", "LPT9",
];

/// A file of the settings: its kind and a plain name ending in the kind's extension.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FileName {
    kind: FileKind,
    stem: String,
}

impl FileName {
    /// `name` as a file of `kind`: a plain name of at most 64 characters before the extension, which is the kind's (`.dic`, `.tsv`, in any case). A name with a path in it
    /// (`/`, `\`, `:`), a character a file system will not take or a control character, a leading dot or space, a trailing dot or space, a Windows device name, or a wrong
    /// extension is refused.
    pub fn new(kind: FileKind, name: &str) -> Result<FileName, PrefsError> {
        let refuse = |why: &str| PrefsError::Refused(format!("`{}` is not a name for a {} file: {why}", shown(name, 40), kind.what()));
        if name.len() > MAX_NAME_BYTES {
            return Err(refuse("it is too long"));
        }
        let Some((stem, extension)) = name.rsplit_once('.') else {
            return Err(refuse(&format!("it must end in .{}", kind.extension())));
        };
        if !extension.eq_ignore_ascii_case(kind.extension()) {
            return Err(refuse(&format!("it must end in .{}", kind.extension())));
        }
        if stem.is_empty() || stem.chars().count() > MAX_STEM_CHARS {
            return Err(refuse(&format!("the name before the dot is 1 to {MAX_STEM_CHARS} characters")));
        }
        if stem.starts_with(['.', ' ']) || stem.ends_with(['.', ' ']) {
            return Err(refuse("it cannot begin or end with a dot or a space"));
        }
        if stem.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')) {
            return Err(refuse("it has a character a file name cannot have"));
        }
        let device = stem.split('.').next().unwrap_or_default().to_ascii_uppercase();
        if RESERVED.contains(&device.as_str()) {
            return Err(refuse("it is the name of a device"));
        }
        Ok(FileName { kind, stem: stem.to_owned() })
    }

    /// The name `key` gives (`dictionaries/Custom.dic`), when it is one.
    pub fn from_key(key: &str) -> Option<FileName> {
        let (folder, name) = key.split_once('/')?;
        FileName::new(FileKind::of_folder(folder)?, name).ok()
    }

    pub fn kind(&self) -> FileKind {
        self.kind
    }

    /// The name before the extension.
    pub fn stem(&self) -> &str {
        &self.stem
    }

    /// The file's name, with the extension in lower case: `Custom.dic`.
    pub fn file(&self) -> String {
        format!("{}.{}", self.stem, self.kind.extension())
    }

    /// The name by which the settings and the browser's storage know it: `dictionaries/Custom.dic`.
    pub fn key(&self) -> String {
        format!("{}/{}", self.kind.folder(), self.file())
    }
}
