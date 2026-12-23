//! The words of a picture. A frame's `draw:image` holds them: LibreOffice draws the paragraphs it finds there over the picture, and keeps them. DiaCraft's data on the frame says
//! that they are the shape's own (`words="image"`), so the words another program put in a picture stay that program's markup.
//!
//! **An object frame has no such place** (a chart, a table, an embedded file): a new one keeps its words in DiaCraft's data and the save says so, and a change of one in its file is refused in words.

use diacraft_doc::{RawNode, Shape, TextPart};

use super::frame::Editor;
use super::shapes::is_new_picture;
use crate::write::WriteError;
use crate::write::markup::scan::{ChildKind, Kid, ScanShape};
use crate::write::paragraphs::text::{Retexted, TextEdit};

/// The words of the refusal of a text put on an object frame of the file (or on a foreign shape that shows no picture).
pub(crate) const WORDS_OBJECT_FRAME: &str =
    "a text on an object frame (the file has no place for the words of an embedded object, and the reader reads none from it)";

/// The words of the refusal of a text on a picture that holds the words of another program.
pub(crate) const WORDS_TAKEN: &str =
    "a text on a picture whose image holds words another program wrote (the file has one place for the words of a picture, and they would be lost)";

/// The words of the refusal of a picture that is taken away or exchanged and holds the words of another program.
pub(crate) const WORDS_TAKEN_WITH_PICTURE: &str = "a picture taken off its shape, or another put in its place, whose image holds words another program wrote (DiaCraft does not show them, and they would be lost)";

/// The elements of a frame that make it an object frame, by their local names.
const OBJECT_ELEMENTS: [&str; 6] = ["object", "object-ole", "applet", "plugin", "floating-frame", "table"];

impl Editor<'_, '_> {
    /// The `draw:image` the frame `shape` shows, when it holds no paragraph: where its start tag is, where its content ends and where it ends.
    pub(crate) fn image_without_words(&self, shape: &ScanShape) -> Option<((usize, usize), usize, usize)> {
        let mut kids: Vec<Kid> = self.kids_of(shape).to_vec();
        keep_shown_image(&mut kids);
        if kids.iter().any(|kid| matches!(kid, Kid::Para { .. })) {
            return None;
        }
        let first = kids.iter().find_map(|kid| match *kid {
            Kid::Child { what: ChildKind::Image, open, close_start, end, .. } => Some(Some((open, close_start, end))),
            Kid::Child { what: ChildKind::TextBox | ChildKind::Object, .. } => Some(None),
            _ => None,
        });
        first.flatten()
    }

    /// The first words of a picture of the file: the paragraphs of the model in the `draw:image` that held none.
    pub(crate) fn first_words(
        &mut self,
        shape: &ScanShape,
        edit: &TextEdit,
        (open, close_start, end): ((usize, usize), usize, usize),
    ) -> Result<Retexted, WriteError> {
        let (paragraphs, done) = self.first_paragraphs(shape, edit)?;
        if close_start == end {
            let head = self.bytes.get(open.0.saturating_add(1)..open.1).unwrap_or_default();
            let length = head.iter().position(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')).unwrap_or(head.len());
            let name = String::from_utf8_lossy(head.get(..length).unwrap_or_default()).into_owned();
            self.splicer.replace(open.1.saturating_sub(2), open.1, format!(">{paragraphs}</{name}>"));
        } else {
            self.splicer.insert(close_start, paragraphs);
        }
        Ok(done)
    }
}

/// Whether the shape holds a text: characters, a field or a marker.
pub(crate) fn holds_text(shape: &Shape) -> bool {
    shape.text.as_ref().is_some_and(|text| !text.parts.is_empty())
}

/// Whether the text of the shape has a character that is seen.
pub(crate) fn holds_words(shape: &Shape) -> bool {
    shape.text.iter().flat_map(|text| text.parts.iter()).any(|part| match part {
        TextPart::Chars(chars) => !chars.trim().is_empty(),
        TextPart::Fld { text, .. } => !text.trim().is_empty(),
        _ => false,
    })
}

/// Whether the shape is a frame round an object: its element is among the children the shape keeps.
pub(crate) fn is_object_frame(shape: &Shape) -> bool {
    let local = |name: &str| name.split_once(':').map_or(name, |(_, local)| local).to_owned();
    shape.ext.get().is_some_and(|data| {
        data.odf.kept.kept.iter().any(|p| matches!(&p.node, RawNode::Element(e) if OBJECT_ELEMENTS.contains(&local(&e.name).as_str())))
    })
}

/// Whether the shape is a picture whose `draw:image` holds its text.
pub(crate) fn in_image(shape: &Shape) -> bool {
    is_new_picture(shape) && !is_object_frame(shape) && holds_text(shape)
}

/// Whether the image of the picture holds words of another program, which the shape keeps as markup. An element of another kind in the image takes no place from the shape's own.
pub(crate) fn holds_others_words(shape: &Shape) -> bool {
    let is_words = |name: &str| matches!(name.split_once(':').map_or(name, |(_, local)| local), "p" | "h" | "list");
    shape
        .foreign
        .as_deref()
        .and_then(|foreign| foreign.ext.get())
        .is_some_and(|held| held.odf.kept.iter().any(|placed| matches!(&placed.node, RawNode::Element(el) if is_words(&el.name))))
}

/// Why a change of the text of a foreign shape of the file has no place in it; `None` for a picture.
pub(crate) fn refused(old: &Shape, new: &Shape) -> Option<&'static str> {
    if [old, new].iter().any(|shape| !is_new_picture(shape) || is_object_frame(shape)) {
        Some(WORDS_OBJECT_FRAME)
    } else {
        [old, new].iter().any(|shape| holds_others_words(shape)).then_some(WORDS_TAKEN)
    }
}

/// Leaves of the kids of a frame those of the first text box or image, which is what the frame shows: another program may write the words in each rendition of the picture, and the reader takes the first.
/// The image after a text box is a rendition of its words.
pub(crate) fn keep_shown_image(kids: &mut Vec<Kid>) {
    let is_image = |kid: &Kid| matches!(kid, Kid::Child { what: ChildKind::Image, .. });
    let shown = kids.iter().position(|kid| matches!(kid, Kid::Child { what: ChildKind::TextBox | ChildKind::Image, .. }));
    let Some(at) = shown else { return };
    let of_an_image = kids.get(at).is_some_and(is_image);
    let ends = |kid: &Kid| is_image(kid) || (of_an_image && matches!(kid, Kid::Child { .. } | Kid::Alt { .. } | Kid::Glue { .. }));
    let after = kids.iter().skip(at.saturating_add(1)).position(ends);
    if let Some(after) = after {
        kids.truncate(at.saturating_add(1).saturating_add(after));
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/picture_words/tests.rs"]
mod tests;
