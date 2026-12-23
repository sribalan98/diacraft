//! **One read of the file a save made** ([`MadeFile`]), which the checks that hold the drawing read to the model share: a read is the dearest thing a save does.

use std::collections::HashMap;

use diacraft_doc::Document;

use crate::ext::fingerprint::Fp;
use crate::index::ShapeIndex;
use crate::limits::Limits;
use crate::write::{WriteError, WriteWork};

/// The bytes a save made, and what a read of them gives once a check has asked for it.
pub(crate) struct MadeFile<'b> {
    bytes: &'b [u8],
    read: Option<(Document, crate::ReadReport)>,
}

/// The fingerprint of the formatting of the text of each shape, by the place of its page in the model and its `ID`.
pub(crate) type Formats = HashMap<(usize, u32), Fp>;

impl<'b> MadeFile<'b> {
    pub(crate) fn of(bytes: &'b [u8]) -> MadeFile<'b> {
        MadeFile { bytes, read: None }
    }

    /// Whether the package is past the most a check reads: such a one is left unchecked (the writer builds no third model beside the caller's for a drawing near the reader's caps).
    pub(crate) fn is_past_the_most(&self) -> bool {
        self.bytes.len() > super::super::MOST_READ_BACK
    }

    /// The drawing and the report of a read of the file. The first check that asks has it read, charged to the bytes the save may scan before it starts; those after it are given the same.
    pub(crate) fn get(&mut self, limits: &Limits, work: &mut WriteWork) -> Result<&(Document, crate::ReadReport), WriteError> {
        let read = if let Some(read) = self.read.take() {
            read
        } else {
            work.charge_scan(self.bytes.len(), limits)?;
            work.read_back_bytes = work.read_back_bytes.saturating_add(self.bytes.len() as u64);
            crate::read::read(self.bytes, limits).map_err(|e| WriteError::SelfCheck(format!("the file made does not read again: {e}")))?
        };
        Ok(self.read.insert(read))
    }

    /// Leaves the formatting that the read gives the texts the model writer's first pass carried for its second ([`super::super::model`]), where a check had the file read.
    pub(crate) fn leave_formats(&self, model: &Document, work: &mut WriteWork) {
        if work.model_path
            && work.carried_texts > 0
            && work.formats.is_empty()
            && let Some((_, report)) = &self.read
        {
            work.formats_read = formats_in(&report.index, model);
        }
    }
}

/// The formatting of the texts a read gave, by the places of the pages of `model`. `None` when the read lacks one of its pages.
pub(crate) fn formats_in(index: &ShapeIndex, model: &Document) -> Option<Formats> {
    let mut out = Formats::new();
    for at in 0..index.pages() {
        let page = index.page(at)?;
        let Some(id) = page.page_id() else { continue };
        let Some(place) = model.pages.iter().position(|p| p.id == id) else { continue };
        for (shape, fp) in page.formats() {
            out.insert((place, shape), fp);
        }
    }
    Some(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/made_file/tests.rs"]
mod tests;
