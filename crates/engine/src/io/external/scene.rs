//! Pasted scene JSON: the text an editor's copy puts on the clipboard, read by the reader of its files and pasted as shapes.
//!
//! What is claimed ([`is_scene`], by the reader's own sniff, [`diacraft_scenejson::sniff`]), what is refused and the budgets ([`MAX_SCENE_BYTES`])
//! are in `docs/commands/clipboard.md`. Only the first page's shapes are pasted.

use diacraft_scenejson::ErrorKind;

use super::{Kind, Read, first_page, text};
use crate::drawiofile::what_changed;

/// The most bytes of a scene's text a paste reads: the reader's own cap on its input.
pub const MAX_SCENE_BYTES: usize = 64 << 20;

/// The note of a scene's page colour: a paste brings shapes alone, so the page it would have coloured is not there to speak of.
const PAGE_NOTE: &str = "page_background_approximated";

/// Whether `bytes`, the text of a clipboard format, is a scene, for the list of the formats that can be pasted.
pub fn is_scene(bytes: &[u8]) -> bool {
    bytes.len() <= Kind::Text.cap() && text::decode(bytes, "text").is_ok_and(|words| claimed(&words))
}

fn claimed(text: &str) -> bool {
    diacraft_scenejson::sniff(text.as_bytes()).is_some()
}

/// Reads `text`: `Ok(None)` when it is no scene (the caller takes it as what it is), else its shapes, nothing for a scene with none, or a refusal in words that
/// hold none of its content.
pub(super) fn read(text: &str) -> Result<Option<Read>, String> {
    if !claimed(text) {
        return Ok(None);
    }
    if text.len() > MAX_SCENE_BYTES {
        return Err(format!("the scene is larger than the {} MiB a paste takes", MAX_SCENE_BYTES / (1024 * 1024)));
    }
    let reservation = crate::memory::reserve_read_brief();
    let (doc, mut imported) = match crate::scenejsonfile::read_pasted(text.as_bytes(), reservation.bytes()) {
        Ok(Some(found)) => found,
        Ok(None) => return Ok(None),
        Err(e) if e.kind == ErrorKind::NotMine => return Ok(None),
        Err(e) => return Err(crate::text::shown(&format!("the scene on the clipboard cannot be pasted ({}): {}", e.class, e.words), 400)),
    };
    imported.notes.retain(|note| note.class.strip_prefix("scenejson_").unwrap_or(&note.class) != PAGE_NOTE);
    first_page::shapes(&doc, what_changed(&imported), "scene").map(Some)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/external/scene/tests.rs"]
mod tests;
