//! What a drawing holds that a LibreOffice save would drop, counted by shape.

use super::WHAT_A_SAVE_DOES;
use serde_json::{Value, json};

/// The `class` of the note in the save's `notes`.
pub(crate) const CLASS: &str = "libreoffice_would_drop";

/// What a drawing holds that a LibreOffice save would drop, counted by shape.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Found {
    /// Shapes with a formula that names another shape.
    pub cross_shape_formulas: u64,
    /// Shapes with shape data (`Property` rows, or `User` rows beside the route marker and the marker of doubled points).
    pub shape_data: u64,
    /// The steps the count took (the cost a test holds to the size of the drawing).
    pub steps: u64,
    /// The count stopped at the bound of steps: what was found stands.
    pub stopped: bool,
}

impl Found {
    /// Whether the drawing holds anything a LibreOffice save would drop.
    pub(crate) fn any(&self) -> bool {
        self.cross_shape_formulas > 0 || self.shape_data > 0
    }
}

/// A shape or two shapes, and the other counts, in words: "2 shapes with formulas that read other shapes, 1 shape with data rows".
fn parts(found: &Found) -> String {
    let one = |n: u64, singular: &str, plural: &str| format!("{n} {}", if n == 1 { singular } else { plural });
    let mut said: Vec<String> = Vec::new();
    if found.cross_shape_formulas > 0 {
        said.push(one(found.cross_shape_formulas, "shape with a formula that reads another shape", "shapes with formulas that read other shapes"));
    }
    if found.shape_data > 0 {
        said.push(one(found.shape_data, "shape with data rows", "shapes with data rows"));
    }
    said.join(", ")
}

/// The note for what was found, as the save reports it: `None` when the drawing holds nothing a LibreOffice save would drop.
pub(crate) fn note(found: &Found) -> Option<Value> {
    found.any().then(|| {
        let more = if found.stopped { " (and perhaps more: the drawing is too large to count it all)" } else { "" };
        json!({
            "class": CLASS,
            "words": format!("This drawing holds behaviour that a LibreOffice save would drop: {}{more}. {WHAT_A_SAVE_DOES}", parts(found)),
            "cross_shape_formulas": found.cross_shape_formulas,
            "shape_data": found.shape_data,
        })
    })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/note/found/tests.rs"]
mod tests;
