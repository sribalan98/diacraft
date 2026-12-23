//! What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.

/// What a shape's sheet changed that the file's own markup cannot say, so that DiaCraft's extension carries it: cells that are new or differ, and the
/// names of those the model lost; sections the same way; and whether the shape's names or its links to a master changed.
#[derive(Clone, Debug, Default)]
pub(crate) struct Tier2Delta {
    pub cells: diacraft_doc::Cells,
    pub removed_cells: Vec<String>,
    pub sections: Vec<std::sync::Arc<diacraft_doc::Section>>,
    pub removed_sections: Vec<diacraft_doc::SectionKey>,
    /// `Name`, `NameU`, `Master`, `MasterShape` or the flags of a rename differ from the baseline's.
    pub fields: bool,
    /// The name the element's `draw:name` is written with, for a shape the person renamed.
    pub draw_name: Option<std::sync::Arc<str>>,
    /// The inherited style cells (`F="Inh"`) among [`Tier2Delta::cells`] that the save also writes as attributes, fingerprinted by what it writes.
    pub inherited_written: Vec<diacraft_doc::CellName>,
    /// For a member of a turned or flipped group, the turn and flip cells among [`Tier2Delta::cells`] **as a read gives them**, in the group's frame. The data is written as the page
    /// shows them, and the check of the file made compares these.
    pub read_as: diacraft_doc::Cells,
}

impl Tier2Delta {
    pub(crate) fn is_empty(&self) -> bool {
        self.cells.is_empty() && self.removed_cells.is_empty() && self.sections.is_empty() && self.removed_sections.is_empty() && !self.fields
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/own/tier2_delta/tests.rs"]
mod tests;
