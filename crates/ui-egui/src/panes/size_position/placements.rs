//! What `shape.placement` answered for a selection.

use std::sync::Arc;

use serde_json::Value;

use super::{End, Place};

/// What `shape.placement` answered for a selection.
#[derive(Debug)]
pub(in crate::panes) struct Placements {
    pub(super) shapes: Vec<Place>,
}

/// What the window keeps of the last `shape.placement` it asked: for which revision, page and shapes, and the answer.
#[derive(Default)]
pub(crate) struct PlacementCache {
    /// The drawing's generation and revision, the page and the shapes the answer is for.
    pub(super) key: Option<(u64, u64, u32, Vec<u32>)>,
    pub(super) read: Option<Arc<Placements>>,
}

impl Placements {
    /// Reads the answer. `None` where it does not have the shape.
    pub(super) fn read(answer: &Value) -> Option<Placements> {
        let shapes = answer.get("shapes")?.as_array()?;
        let mut read = Vec::with_capacity(shapes.len());
        for s in shapes {
            read.push(Place {
                id: u32::try_from(s.get("id")?.as_u64()?).ok()?,
                name: s.get("name").and_then(Value::as_str).unwrap_or_default().to_owned(),
                one_d: s.get("one_d").and_then(Value::as_bool).unwrap_or(false),
                x: number(s, "x")?,
                y: number(s, "y")?,
                width: number(s, "width")?,
                height: number(s, "height")?,
                angle: number(s, "angle")?,
                pin_at: s.get("pin_at").and_then(Value::as_str).map(str::to_owned),
                begin: end_of(s.get("begin")),
                end: end_of(s.get("end")),
                length: number(s, "length"),
            });
        }
        Some(Placements { shapes: read })
    }
}

fn number(v: &Value, key: &str) -> Option<f64> {
    v.get(key).and_then(Value::as_f64).filter(|n| n.is_finite())
}

fn end_of(v: Option<&Value>) -> Option<End> {
    let v = v.filter(|v| v.is_object())?;
    let glued_to =
        v.get("glued").filter(|g| g.is_object()).map(|g| g.get("id").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()).unwrap_or(0));
    Some(End { x: number(v, "x")?, y: number(v, "y")?, glued_to })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/size_position/placements/tests.rs"]
mod tests;
