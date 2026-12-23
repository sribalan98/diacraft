//! Where an element stands in the text of a shape, as the reader reads a text (`read::elements::text`).

use crate::read::values::names::Ns;

/// Where an element stands in the text of a shape: what a paragraph in it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TextPlace {
    /// The shape's own element, or the `draw:text-box` or the `draw:image` of a frame: a paragraph in it is one of the text's. (Which image of a frame has the shape's words, and whether they are
    /// another program's, is `picture_words` to say.)
    Own,
    /// A list of the text, or an item of one: a paragraph in it is one of the text's.
    List,
    /// Anywhere else: a paragraph in it (a section's, a table's, a note's, another drawing object's) is none of the text's.
    Apart,
}

impl TextPlace {
    /// The place of the element `local` in `ns`, whose parent has the place `holder`. `shape` is whether it is a shape's own element.
    pub(super) fn of(holder: Option<TextPlace>, shape: bool, (ns, local): (Ns, &str)) -> TextPlace {
        match (holder, ns, local) {
            _ if shape => TextPlace::Own,
            (Some(TextPlace::Own), Ns::Draw, "text-box" | "image") => TextPlace::Own,
            (Some(TextPlace::Own | TextPlace::List), Ns::Text, "list" | "list-item" | "list-header") => TextPlace::List,
            _ => TextPlace::Apart,
        }
    }
}
