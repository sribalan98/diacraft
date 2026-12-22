//! Where a connector end would go if the button were released now.

use serde_json::json;

use crate::edit::geom::P;
use crate::edit::inch;

/// Where a connector end would go if the button were released now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::edit) enum Target {
    /// Nowhere: the end stays free at this place.
    Free(P),
    /// Glued to a shape; the engine takes the point nearest the other end.
    Shape(u32),
    /// Glued to one connection point.
    Point { id: u32, index: u32, at: P },
    /// Glued to a place on a connector or a line: the point of its path nearest the pointer, within reach (the project rule). The engine adds a connection point
    /// there, or takes the one the line has there.
    Along { id: u32, at: P },
}

impl Target {
    /// The end as `connector.add` and `connector.reconnect` take it, and as `shape.draw` takes the connection point of a `begin` or an `end`.
    pub(in crate::edit) fn param(self) -> serde_json::Value {
        match self {
            Target::Free(p) => json!({"x": inch(p.0), "y": inch(p.1)}),
            Target::Shape(id) => json!({"id": id}),
            Target::Point { id, index, .. } => json!({"id": id, "point": index}),
            Target::Along { id, at } => json!({"id": id, "x": inch(at.0), "y": inch(at.1)}),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/edit/drags/gesture/target/tests.rs"]
mod tests;
