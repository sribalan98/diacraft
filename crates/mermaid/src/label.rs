//! Labels: how the text of a node, a link or a subgraph is written, and the text it shows.

mod lines;
mod markdown;
mod written;

use diacraft_container::entity::decode_reference;

use crate::cursor::Cursor;
use crate::limits::MAX_ENTITY_BYTES;

use lines::Lines;
pub(crate) use written::Written;

/// An entity code: the character it is, `None` for a name that is not read, and how many bytes it is long.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Entity {
    shown: Option<char>,
    length: usize,
}

/// The entity code at byte `at` of `raw`: a `#`, a decimal number or a name, and a `;`. `None` for another `#`.
fn entity(raw: &str, at: usize) -> Option<Entity> {
    let code = raw.get(at..)?;
    let after = code.strip_prefix('#')?;
    let body = after.bytes().take(MAX_ENTITY_BYTES).take_while(|byte| byte.is_ascii_alphanumeric() || *byte == b'_').count();
    if body == 0 || after.as_bytes().get(body) != Some(&b';') {
        return None;
    }
    let name = after.get(..body)?;
    let is_number = name.bytes().all(|byte| byte.is_ascii_digit());
    // A number's `#` is part of what the shared decoder reads.
    let shown = decode_reference(if is_number { code.get(..body.saturating_add(1))? } else { name });
    Some(Entity { shown, length: body.saturating_add(2) })
}

/// Takes from `cursor` the text up to the first character that `is_end` holds for and that is in no entity code: the `;` of a code ends no statement.
pub(crate) fn take_text<'a>(cursor: &mut Cursor<'a>, is_end: impl Fn(char) -> bool) -> &'a str {
    let raw = cursor.rest();
    let mut at = 0_usize;
    while let Some(next) = raw.get(at..).and_then(|rest| rest.chars().next()).filter(|next| !is_end(*next)) {
        at = at.saturating_add(entity(raw, at).map_or(next.len_utf8(), |code| code.length));
    }
    cursor.take(at)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/label/tests.rs"]
mod tests;
