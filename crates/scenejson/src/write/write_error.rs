//! Why a scene is not written: the class of the reader's refusal of such a file, and the words.

use std::fmt;

/// Why a scene is not written: the class of the reader's refusal of such a file, and the words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteError {
    pub class: &'static str,
    pub words: String,
}
impl WriteError {
    pub(super) fn complex(words: String) -> Self {
        Self { class: "scenejson_too_complex", words }
    }
    pub(super) fn large(words: String) -> Self {
        Self { class: "scenejson_too_large", words }
    }
    pub(super) fn number() -> Self {
        Self { class: "scenejson_bad_number", words: "a shape stands at a place the file cannot say".to_owned() }
    }
    /// The reader's own refusal of what was written, or of what the writer holds so far.
    pub(super) fn read(refusal: crate::ImportError) -> Self {
        Self { class: refusal.class, words: refusal.words }
    }
    pub(super) fn memory() -> Self {
        Self { class: "scenejson_out_of_memory", words: "there is not enough memory to write the scene".to_owned() }
    }
}
impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.class, self.words)
    }
}
impl std::error::Error for WriteError {}
