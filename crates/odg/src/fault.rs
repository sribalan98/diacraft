//! Faults a test asks for, as shipped: none.

use std::borrow::Cow;

/// Whether every list of tab stops hashes to 0.
pub(crate) fn collide() -> bool {
    false
}

/// Whether the next read of a first pass gives nothing.
pub(crate) fn refuse_next_formats() -> bool {
    false
}

/// Whether the next edit admission is refused.
pub(crate) fn refuse_next_edit() -> bool {
    false
}

/// Whether every attribute written is written again after it.
pub(crate) fn repeated() -> bool {
    false
}

/// Whether the declaration of a prefix of the writer's own is written twice.
pub(crate) fn declared_twice() -> bool {
    false
}

/// The text to write in place of `text`.
pub(crate) fn text(text: &str) -> Cow<'_, str> {
    Cow::Borrowed(text)
}

/// The attributes of a shape's data to write in place of `attrs`.
pub(crate) fn without_lost(attrs: Vec<(String, String)>) -> Vec<(String, String)> {
    attrs
}
