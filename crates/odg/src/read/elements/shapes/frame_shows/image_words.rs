//! The words inside the `draw:image` of a picture frame: the shape's own where DiaCraft's data on the frame says so, and the markup of another program elsewhere.

use diacraft_container::xml::El;
use diacraft_doc::{ForeignData, RawNode};

use super::{element_cost, raw_element_in};
use crate::error::OdgError;
use crate::ext::names::{WORDS, WORDS_IMAGE};
use crate::read::Reader;
use crate::read::elements::text;
use crate::read::values::names::{Names, Ns};

/// Whether the attributes of DiaCraft's data on the style of a frame say that the words of its image are the shape's.
pub(super) fn are_the_shapes(pairs: &[(String, String)]) -> bool {
    pairs.iter().any(|(local, value)| local == WORDS && value == WORDS_IMAGE)
}

/// **What a picture frame's `draw:image` holds besides its picture**: its paragraphs, the words LibreOffice draws on a picture, and another program's elements. They
/// are kept whole on the picture's foreign data, in order, for a model writer to write back inside the `draw:image` they were in, **when one of them says anything**: LibreOffice writes an empty
/// `text:p` in every image, and an image of empty paragraphs keeps nothing. Each is charged by its nodes before it is kept. With `own_words` the paragraphs are the shape's text, which is read as any
/// text is, and are not kept here.
pub(super) fn keep_in_image<'t>(
    r: &mut Reader,
    names: &mut Names<'t>,
    image: &'t El,
    foreign: &mut ForeignData,
    own_words: bool,
) -> Result<(), OdgError> {
    let mut found: Vec<(&'static str, &'t El)> = Vec::new();
    let mut says = false;
    for child in image.elements() {
        let mark = names.enter(child);
        let is_text = text::is_text(names, child);
        if !names.is(child, Ns::Office, "binary-data") && !(own_words && is_text) {
            says |= !(is_text && child.attrs.is_empty() && child.children.is_empty());
            found.push((if is_text { "picture_text" } else { "frame_image_child" }, child));
        }
        names.leave(mark);
    }
    for (word, child) in found.into_iter().filter(|_| says) {
        r.keep(word);
        r.take_items(element_cost(child))?;
        let made = raw_element_in(r, names, child)?;
        foreign.ext.make_mut().odf.kept.push(0, RawNode::Element(made));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/image_words/tests.rs"]
mod tests;
