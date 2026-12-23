//! The shapes of one level that share a name: the first, and for a name that more than one shape holds, the first of each `ID`.

use std::collections::HashMap;

use diacraft_doc::ShapeList;

/// The shapes of one level that share a name: the first, and for a name that more than one shape holds, the first of each `ID`.
pub(crate) enum Places {
    One(u32),
    Many { first: u32, by_id: HashMap<u32, u32> },
}

impl Places {
    /// The place whose `ID` is `id`, or the first when there is no `ID`. `level` is the level the places are in.
    pub(crate) fn pick(&self, level: &ShapeList, id: Option<u32>) -> Option<u32> {
        match (self, id) {
            (Places::One(place), None) => Some(*place),
            (Places::Many { first, .. }, None) => Some(*first),
            (Places::One(place), Some(id)) => level.get(usize::try_from(*place).ok()?).filter(|s| s.id == id).map(|_| *place),
            (Places::Many { by_id, .. }, Some(id)) => by_id.get(&id).copied(),
        }
    }
}
