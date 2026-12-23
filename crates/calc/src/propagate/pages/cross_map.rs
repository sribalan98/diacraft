//! What the sheets that name a page read of it, for one commit: the cells of the page, each with the cells of other pages that read it, and the readers that find no sheet.

use std::collections::{HashMap, HashSet};

use diacraft_doc::SheetRef;

use crate::eval::Evaluator;
use crate::propagate::affected::{Found, Key, MasterCross, Reader, classify_sheet};
use crate::propagate::changes::SectionFormulas;

use super::Target;

/// What the sheets that name a page read of it, for one commit: the cells of the page, each with the cells of other pages that read it, and the readers that find no sheet.
#[derive(Debug, Default)]
pub(crate) struct CrossMap {
    /// The readers of a cell of the page, by the cell, as the page's own graph holds them.
    pub(crate) cross: HashMap<Key, Vec<Reader>>,
    /// The readers in those sheets whose reference found no sheet: a shape that was taken out may have been the one they named.
    pub(crate) dangling: Vec<Reader>,
    /// Every reader of either kind, in the order the sheets were classified (a set of readers in an order that does not depend on how a map is laid out).
    readers: Vec<Reader>,
}

impl CrossMap {
    /// Classifies `sheets` (the sheets that name `target`: a page, the document's sheet, the styles or the masters) and keeps what they read of it.
    pub(crate) fn make(ev: &mut Evaluator<'_, '_>, sheets: &[SheetRef], target: Target, formulas: &mut SectionFormulas) -> CrossMap {
        let mut map = CrossMap::default();
        let mut memo = MasterCross::default();
        for sheet in sheets {
            let Some(data) = ev.res.sheet(sheet) else { continue };
            let mut found = Found::default();
            classify_sheet(ev, sheet, data, &mut memo, formulas, &mut found);
            for (key, reader, _) in found.cross {
                if Target::of(&key.0) == target {
                    map.readers.push(reader.clone());
                    map.cross.entry(key).or_default().push(reader);
                }
            }
            for (reader, ..) in found.dangling {
                map.readers.push(reader.clone());
                map.dangling.push(reader);
            }
        }
        map
    }

    /// Every reader the map holds, each once, in the order they were found.
    pub(crate) fn every_reader(&self) -> Vec<Reader> {
        let mut known: HashSet<&Reader> = HashSet::new();
        let mut out: Vec<Reader> = Vec::new();
        for reader in &self.readers {
            if known.insert(reader) {
                out.push(reader.clone());
            }
        }
        out
    }
}
