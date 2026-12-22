//! The places and links of the shapes of one master: what an instance, or a member of one, stands for.

use std::collections::HashMap;

use diacraft_doc::{Document, Links, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, ShapeList};

/// The places and links of the shapes of one master: what an instance, or a member of one, stands for.
#[derive(Default)]
pub(super) struct MasterIndex {
    /// The first top-level shape that is not deleted: what an instance of the master stands for.
    pub(super) first: Option<(Vec<u32>, Links)>,
    /// Every shape by `ID` (the first of an `ID` met): what a member names by `MasterShape`.
    pub(super) by_id: HashMap<u32, (Vec<u32>, Links)>,
}

impl MasterIndex {
    /// One pass over the master's shapes with a stack, no deeper than the model allows (a master past the cap of shapes is indexed as far as the cap).
    pub(super) fn of(doc: &Document, id: u32) -> MasterIndex {
        let mut index = MasterIndex::default();
        let Some(master) = doc.master(id) else { return index };
        index.first = master.shapes.iter().enumerate().find(|(_, s)| !s.del).and_then(|(k, s)| Some((vec![u32::try_from(k).ok()?], s.sheet.links)));
        let mut seen = 0_usize;
        let mut stack: Vec<(&ShapeList, Vec<u32>)> = vec![(&master.shapes, Vec::new())];
        while let Some((list, prefix)) = stack.pop() {
            for (k, shape) in list.iter().enumerate() {
                seen = seen.saturating_add(1);
                if seen > MAX_SHAPES_PER_PAGE {
                    return index;
                }
                let Ok(k) = u32::try_from(k) else { return index };
                let mut path = prefix.clone();
                path.push(k);
                if !shape.children.is_empty() && path.len() < MAX_SHAPE_DEPTH {
                    stack.push((&shape.children, path.clone()));
                }
                index.by_id.entry(shape.id).or_insert((path, shape.sheet.links));
            }
        }
        index
    }
}
