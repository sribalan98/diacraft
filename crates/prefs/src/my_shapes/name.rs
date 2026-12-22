//! The name of a file of My Shapes: a plain file name that cannot leave its folder.

mod name_error;

pub use name_error::{NAME_WORDS, NameError};

use std::fmt;

/// The longest name, in bytes.
pub const MAX_NAME_BYTES: usize = 128;

/// The types a My Shapes file may have, each with its dot.
pub const TYPES: [&str; 3] = [".diacraft-stencil", ".vssx", ".vssm"];

/// The type a stencil is given when its name says none: DiaCraft's own, which a Save dialog offers first for a new stencil.
pub const DEFAULT_TYPE: &str = ".diacraft-stencil";

/// The name of the folder, which a person sees in their Documents folder.
pub const FOLDER_NAME: &str = "My Shapes";

/// The characters no name holds besides the control characters: a folder separator, and what a system keeps for a drive, a stream or a wildcard.
const REFUSED: [char; 9] = ['/', '\\', ':', '*', '?', '"', '<', '>', '|'];

/// The names a Windows system keeps for its devices, with or without a type after them.
const DEVICES: [&str; 22] = [
    "con", "prn", "aux", "nul", "com1", "com2", "com3", "com4", "com5", "com6", "com7", "com8", "com9", "lpt1", "lpt2", "lpt3", "lpt4", "lpt5",
    "lpt6", "lpt7", "lpt8", "lpt9",
];

/// A name that passed the rule: at most [`MAX_NAME_BYTES`] bytes, no folder separator, no control character, no `..`, a stem and then one of the [`TYPES`].
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct MyShapesName(String);

impl MyShapesName {
    /// `text` as a name.
    ///
    /// # Errors
    /// [`NameError`]: it is empty or longer than [`MAX_NAME_BYTES`], holds a control character or one of `/ \ : * ? " < > |`, holds `..`, begins with a dot or ends with a space or a
    /// dot, has no stem or only white space for one, is the name of a device, or does not end in a type of [`TYPES`].
    pub fn parse(text: &str) -> Result<MyShapesName, NameError> {
        if text.is_empty() || text.len() > MAX_NAME_BYTES {
            return Err(NameError);
        }
        if text.chars().any(|c| c.is_control() || REFUSED.contains(&c)) || text.contains("..") || text.starts_with('.') || text.ends_with([' ', '.'])
        {
            return Err(NameError);
        }
        let kind = type_of(text).ok_or(NameError)?;
        let stem = text.get(..text.len() - kind.len()).ok_or(NameError)?;
        if stem.trim().is_empty() || stem.ends_with(' ') {
            return Err(NameError);
        }
        let first = stem.split('.').next().unwrap_or(stem).to_ascii_lowercase();
        if DEVICES.contains(&first.trim_end()) {
            return Err(NameError);
        }
        Ok(MyShapesName(text.to_owned()))
    }

    /// `text` as a name, with [`DEFAULT_TYPE`] added when it ends in no type: what a person types to make a stencil.
    ///
    /// # Errors
    /// As [`MyShapesName::parse`], for the name that results.
    pub fn with_default_type(text: &str) -> Result<MyShapesName, NameError> {
        if type_of(text).is_some() { MyShapesName::parse(text) } else { MyShapesName::parse(&format!("{text}{DEFAULT_TYPE}")) }
    }

    /// The whole name, with its type.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The name without its type: what a person calls the stencil.
    pub fn stem(&self) -> &str {
        let kind = type_of(&self.0).map_or(0, str::len);
        self.0.get(..self.0.len() - kind).unwrap_or(&self.0)
    }

    /// The type of the file, with its dot, as [`TYPES`] spells it.
    pub fn kind(&self) -> &'static str {
        type_of(&self.0).unwrap_or(DEFAULT_TYPE)
    }
}

impl fmt::Display for MyShapesName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The type `name` ends in, with its dot as [`TYPES`] spells it, whatever the case it is written in.
fn type_of(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    TYPES.iter().copied().find(|t| lower.ends_with(t))
}
