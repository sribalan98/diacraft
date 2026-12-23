//! The faces of a table by their `ID`, made in one pass for a walk that looks many cells up: the face a `Font` cell's value names (the face whose `ID` the value is, else the face at that place of the table) in one probe a cell (a walk of the table for each cell, unpaid).

use super::face_number;
use diacraft_doc::Document;

/// The faces of a table by their `ID`, made in one pass for a walk that looks many cells up: the face a `Font` cell's value names (the face whose `ID` the value is, else the face at that place of the
/// table) in one probe a cell (a walk of the table for each cell, unpaid). The caller pays for the pass, a step for each face.
pub(crate) struct FaceTable<'d> {
    doc: &'d Document,
    /// The place of the first face of each `ID`.
    by_id: std::collections::HashMap<&'d str, usize>,
}

impl<'d> FaceTable<'d> {
    pub(crate) fn of(doc: &'d Document) -> FaceTable<'d> {
        let mut by_id = std::collections::HashMap::with_capacity(doc.fonts.len());
        for (at, face) in doc.fonts.iter().enumerate() {
            if let Some(id) = face.raw.get("ID") {
                by_id.entry(id).or_insert(at);
            }
        }
        crate::tally::io::face_probed(doc.fonts.len());
        FaceTable { doc, by_id }
    }

    /// The name in lower case of the face `text` names, or `None`.
    pub(crate) fn face_of(&self, text: &str) -> Option<String> {
        let n = face_number(text)?;
        crate::tally::io::face_probed(1);
        let id = format!("{n}");
        let face = self
            .by_id
            .get(id.as_str())
            .and_then(|at| self.doc.fonts.get(*at))
            .or_else(|| usize::try_from(n).ok().and_then(|at| self.doc.fonts.get(at)));
        face.map(|f| f.name_u.to_ascii_lowercase())
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/check/cells/face_table/tests.rs"]
mod tests;
