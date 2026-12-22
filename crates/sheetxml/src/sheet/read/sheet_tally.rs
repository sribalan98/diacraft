//! What reading a sheet has met of its sections so far: the numbers a later section needs from the earlier ones, kept as counters so that a sheet of 8,192 sections is not 8,192 scans of the sections before it (a sheet of 1,024, with 7,500 shapes like it, took 7 seconds).

use std::collections::HashSet;

use diacraft_doc::{CellName, Section};

/// What reading a sheet has met of its sections so far: the numbers a later section needs from the earlier ones, kept as counters so that a
/// sheet of 8,192 sections is not 8,192 scans of the sections before it (a sheet of 1,024, with 7,500 shapes like it, took 7 seconds).
#[derive(Default)]
pub struct SheetTally {
    /// The bytes charged for what the sheet's children built and the sheet still holds (their cells, and their sections' places in it, net of what was given back for a section
    /// or a cell that was shared): what a sheet that turns out to be a copy of another gives back ([`SheetReader::share_sheet`](super::SheetReader::share_sheet)).
    pub(super) bytes: u64,
    /// `Geometry` sections so far.
    pub(super) geometry: usize,
    /// The `IX` of the last `Geometry` section.
    pub(super) last_geometry_ix: Option<u32>,
    /// The names of the sections other than `Geometry` so far.
    pub(super) names: HashSet<String>,
    /// The names of the cells directly under the sheet, in the order of the file: the order the sheet is written back in ([`SheetReader::note_sheet`](super::SheetReader::note_sheet)).
    pub(super) order: Vec<CellName>,
}

impl SheetTally {
    pub(super) fn note(&mut self, section: &Section) {
        if section.name == "Geometry" {
            self.geometry += 1;
            self.last_geometry_ix = section.ix;
        } else {
            self.names.insert(section.name.as_str().to_owned());
        }
    }
}
