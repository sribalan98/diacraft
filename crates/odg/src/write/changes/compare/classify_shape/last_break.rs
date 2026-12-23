//! The line break that ends the text of a shape of the file: whether the file's markup has a paragraph for it, and the edit of the paragraphs it has.

use super::super::Pair;
use super::memory_limit;
use crate::ext::fingerprint::text_fp;
use crate::ext::last_break;
use crate::write::paragraphs::text::{MEMORY_WORDS, TextEdit, text_edit_in_markup};
use crate::write::{WriteError, WriteWork};

/// Whether DiaCraft's data said the line break that ends the text the shape was read with: the characters of the markup are the text's without it.
fn was_in_data(pair: &Pair<'_>) -> bool {
    let markup = pair.natives.as_ref().and_then(|natives| natives.text);
    markup.is_some_and(|markup| last_break::shown(pair.base.shape.text.as_deref()).is_some_and(|shown| text_fp(&shown) == markup))
}

/// Whether DiaCraft's data says it after the save that makes the edit `text`.
pub(super) fn is_in_data(pair: &Pair<'_>, text: Option<&TextEdit>) -> bool {
    text.map_or_else(|| was_in_data(pair), |edit| edit.in_data)
}

/// The edit `asked` of the text, of the paragraphs that the markup has and is to have. `room` is what was left for the lists of paragraphs before `asked` was made, whose lists are let go.
pub(super) fn in_markup(
    pair: &Pair<'_>,
    asked: Option<TextEdit>,
    palette: &dyn Fn(i64) -> Option<String>,
    room: u64,
    work: &mut WriteWork,
) -> Result<Option<TextEdit>, WriteError> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let was = was_in_data(pair);
    if asked.is_none() || !(was || last_break::ends(d.text.as_deref())) {
        return Ok(asked);
    }
    drop(asked);
    work.memory_room = room;
    text_edit_in_markup(b, d, palette, (&mut work.cells_compared, &mut work.memory_room), was)
        .map_err(|words| if words == MEMORY_WORDS { memory_limit(work) } else { WriteError::Unsupported(words) })
}
