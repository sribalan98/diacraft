//! The fonts by their numbers: the table of 2003 wins over the one of 2002.

use std::collections::HashMap;
use std::sync::Arc;

use super::FontOf;

/// The cells whose 0 is no font, whatever the tables hold. In `Font` a 0 is the number of an entry like any other.
const ZERO_IS_NO_FONT: [&str; 3] = ["AsianFont", "ComplexScriptFont", "BulletFont"];

/// The fonts by their numbers: the table of 2003 wins over the one of 2002.
#[derive(Debug, Default)]
pub(crate) struct Fonts {
    pub(super) faces: HashMap<u32, Arc<str>>,
    pub(super) entries: HashMap<u32, Arc<str>>,
}

impl Fonts {
    /// The name the table gives the number `id` in the cell `cell`: `FaceNames` first, then `Fonts`. A 0 is looked up in `Font` only.
    pub(crate) fn named(&self, cell: &str, id: u32) -> Option<&Arc<str>> {
        if id == 0 && ZERO_IS_NO_FONT.contains(&cell) {
            return None;
        }
        self.faces.get(&id).or_else(|| self.entries.get(&id))
    }

    /// What `value` names in the cell `cell`.
    pub(crate) fn of(&self, cell: &str, value: &str) -> FontOf {
        let Ok(number) = value.trim().parse::<i64>() else { return FontOf::Text };
        let found = u32::try_from(number).ok().and_then(|id| self.named(cell, id));
        match (found, number) {
            (Some(name), _) => FontOf::Named(Arc::clone(name)),
            (None, 0) => FontOf::Zero,
            (None, _) => FontOf::Unknown,
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/vdx/src/tables/fonts/tests.rs"]
mod tests;
