//! A shape's tier 2.

use super::names::Gone;
use crate::ext::line_place::LinePlace;
use crate::ext::payload::Glue;
use diacraft_doc::{Cells, Section, ShapeType, Text};
use std::sync::Arc;

/// A shape's tier 2.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Tier2 {
    pub id: Option<u32>,
    pub name: Option<String>,
    pub name_u: Option<String>,
    pub master: Option<u32>,
    pub master_shape: Option<u32>,
    /// The kind of the shape, when it is not the one the reader gives (`Shape`): only `Guide`, which has no element of its own in ODF.
    pub kind: Option<ShapeType>,
    /// The cells of the shape's own sheet that replace what the reader rebuilt, and are in the model.
    pub cells: Cells,
    /// Optional group-relative positions of the native output, kept verbatim when the style is refreshed.
    pub member_positions: Option<String>,
    /// The pin and the turn of a line or a connector in a group, where its ends do not say them ([`crate::ext::line_place`]).
    pub line_place: Option<LinePlace>,
    /// The sections that replace what the reader rebuilt, whole, in the order written.
    pub sections: Vec<Arc<Section>>,
    /// The shape's whole text, when it is not what the reader rebuilt.
    pub text: Option<Text>,
    /// The shape is a picture whose text is in the `draw:image` of its frame.
    pub image_words: bool,
    /// The text ends in a line break that the markup has no paragraph for ([`crate::ext::last_break`]), whether or not the whole text is carried.
    pub text_end: bool,
    /// The shell of the shape's VSDX data (`shell::shape_shell`): its attributes and elements, `Data1` to `Data3`, its deleted flag, its kind, and its slots.
    pub vsdx: Option<Arc<diacraft_doc::Shape>>,
    /// The foreign data of the shape beyond its picture (`shell::foreign_shell`).
    pub foreign: Option<diacraft_doc::ForeignData>,
    /// What the element the shape was read from held and the stand-in custom shape written for it takes nowhere (a callout's point, a 3-D scene's camera, lights and solids, a
    /// frame's image map or contour): attributes and children, read back beside the element's own kept markup (`shell::markup_shell`).
    pub markup: Option<diacraft_doc::Kept>,
    /// The glue of the ends of a segment the file holds as a polyline or a path: at most one for each end.
    pub connects: Vec<Glue>,
    /// What the reader rebuilt and the model does not have.
    pub gone: Vec<Gone>,
    /// The record of an extrusion made from values the shape takes from its theme, master or style sheet (`extrusion::Record`, `shape-effects.md`), as the attribute has it.
    pub inherited_extrusion: Option<String>,
    /// The fingerprints of the outputs of the items above (tier 3), by the local name of the attribute (`fp-text`, `fp-s-Geometry-0`), each as the file has
    /// it: a value that is no fingerprint is kept as it is, so that a save that changes nothing writes the same attribute.
    pub fps: std::collections::BTreeMap<String, String>,
}

impl Tier2 {
    /// The sections a text's markers name: `Character`, `Paragraph` and `Field`.
    pub(crate) const TEXT_ROWS: [&'static str; 3] = ["Character", "Paragraph", "Field"];

    /// Whether it carries the rows of the shape's text (a `Character`, `Paragraph` or `Field` section, or the removal of one) **without the text itself**: a text the file says in its
    /// characters whose formatting the markup cannot say whole, so its rows ride over what the markup gives. They are the text's formatting, and are judged by its fingerprint (`fp-format`).
    pub(crate) fn carries_text_rows(&self) -> bool {
        self.sections.iter().any(|s| Tier2::TEXT_ROWS.contains(&s.name.as_str()))
            || self.gone.iter().any(|g| matches!(g, super::super::names::Gone::Section(k) if Tier2::TEXT_ROWS.contains(&k.name.as_str())))
    }

    /// Whether it carries nothing beside the id: no cell, section, text, name, master or removal.
    pub(crate) fn holds_nothing_but_id(&self) -> bool {
        self.name.is_none()
            && self.name_u.is_none()
            && self.master.is_none()
            && self.master_shape.is_none()
            && self.kind.is_none()
            && self.cells.is_empty()
            && self.sections.is_empty()
            && self.text.is_none()
            && self.vsdx.is_none()
            && self.foreign.is_none()
            && self.markup.is_none()
            && self.inherited_extrusion.is_none()
            && self.connects.is_empty()
            && self.line_place.is_none()
            && !self.image_words
            && !self.text_end
            && self.gone.is_empty()
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/payload/tier2/tests.rs"]
mod tests;
