//! The outline the reader makes of the one a save writes.

use std::sync::Arc;

use diacraft_doc::{Cells, Section, SectionKey, Sheet};

use super::{Frame, Native, markup_says_all, unlike_section};
use crate::ext::section_twins;

/// Puts into the rebuilt sheet the outline the reader makes of the one written: the model's sections where it reads them back, and a section that is not the model's
/// where it does not. A picture frame has none: nothing is rebuilt.
pub(super) fn put_outline(p: &mut Sheet, m: &Sheet, n: &Native<'_>) {
    let geometry_key = |ix: u32| SectionKey::new("Geometry", Some(ix));
    // The reader numbers the sections it makes, so two of one number are none of them.
    let outline: Vec<Arc<Section>> = m.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect();
    let twins = section_twins::any(&outline);
    if n.picture {
    } else if n.geometry && !twins {
        for s in &outline {
            if !markup_says_all(s) {
                p.sections.push(Arc::new(unlike_section(&SectionKey::new("Geometry", s.ix))));
                continue;
            }
            // A segment's outline reads back as rows through its points and no flag of the section's own: one that holds a flag
            // (`NoFill` 1, as `connector.add` writes) is not what the reader gives, and is carried.
            if matches!(n.frame, Frame::OneD) && !s.cells.is_empty() {
                let mut rows = Section::clone(s);
                rows.cells = Cells::new();
                p.sections.push(Arc::new(rows));
            } else {
                p.sections.push(Arc::clone(s));
            }
        }
    } else {
        // The reader rebuilds a section for each subpath of the outline that was written in place of the rows (a placeholder rectangle is one), and none is the model's.
        for ix in 0..if twins { outline.len() } else { n.outline_sections.max(1) } {
            let Ok(ix) = u32::try_from(ix) else { break };
            p.sections.push(Arc::new(unlike_section(&geometry_key(ix))));
        }
    }
}
