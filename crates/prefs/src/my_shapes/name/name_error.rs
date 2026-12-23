//! A name was refused.

use std::fmt;

/// What a refused name says.
pub const NAME_WORDS: &str = "A My Shapes name is a plain file name of at most 128 bytes ending in .diacraft-stencil, .vssx or .vssm.";

/// A name was refused. Its words are [`NAME_WORDS`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NameError;

impl fmt::Display for NameError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(NAME_WORDS)
    }
}

impl std::error::Error for NameError {}
