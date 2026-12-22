//! The answer of a comparison.

use serde_json::{Value, json};

use super::{Counts, Item, Kind};

/// The answer of a comparison.
#[derive(Clone, Debug, PartialEq)]
pub struct Answer {
    pub this: Counts,
    pub other: Counts,
    pub this_is_newer: bool,
    /// Nothing differs.
    pub same: bool,
    /// Every change walked, listed or not.
    pub total: usize,
    /// The changes of each kind that was found, in the order of the table.
    pub counts: Vec<(Kind, usize)>,
    pub items: Vec<Item>,
    /// The list or the walk was cut at a limit.
    pub cut: bool,
    pub notes: Vec<String>,
}

impl Answer {
    /// The answer of `drawing.compare`: `{this, other, this_is, same, total, counts, items, cut, notes}`.
    pub fn to_json(&self) -> Value {
        let side = |c: &Counts| json!({ "name": c.name, "pages": c.pages, "shapes": c.shapes });
        let mut counts = serde_json::Map::new();
        for (kind, n) in &self.counts {
            counts.insert(kind.id().to_owned(), json!(n));
        }
        json!({
            "this": side(&self.this),
            "other": side(&self.other),
            "this_is": if self.this_is_newer { "newer" } else { "older" },
            "same": self.same,
            "total": self.total,
            "counts": Value::Object(counts),
            "items": self.items.iter().map(Item::to_json).collect::<Vec<_>>(),
            "cut": self.cut,
            "notes": self.notes,
        })
    }
}
