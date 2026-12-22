//! Doubling and halving connection points, a DiaCraft extra beyond the reference application (`docs/commands/draw.md`, "Connection points: double and
//! halve").
//!
//! `edges` reads a shape's outline into edges, the `Connection` rows on each and the room each has; [`query_edges`]
//! answers `shape.connection_edges`, with each point's generation from the marker ([`crate::draw::conn_marker`]). [`change_points`] doubles or halves
//! the points of the edges named ([`layout`]), brings every reference to a moved or removed row along (`conn_refs`), glues an end whose point went to
//! a successor (`edit`) and takes inherited rows as the shape's own (`local`), in one edit of a copy of the document. Lengths are worked
//! out in the shape's own frame, in drawing units, and told in paper inches. Every loop is charged to the call's [`OutlineWork`]: a shape that meets
//! a cap of its own is refused or listed `truncated`, and a call that spends one refuses that shape and every later one in words.

pub mod layout;

mod edges;
mod edit;
mod ends;
mod local;
mod lost;
mod query;
mod skip;

pub use query::{EdgeInfo, EdgesAnswer, MAX_SHAPES_PER_CALL, ShapeEdges, query_edges};
pub use skip::Skip;

pub use edges::{EdgeKind, MAX_ARC_CALLS, MAX_EDGES_PER_SHAPE, MAX_OUTLINE_STEPS, MAX_PATH_POINTS, OutlineWork, Spent};
pub use layout::{doubling_adds, fits};

pub(crate) use lost::{follow_rows, shapes_with_glued_points};

use std::collections::HashMap;

use diacraft_doc::{Document, ShapeRef};
use diacraft_geom::kurbo::Affine;

use self::edges::{OnEdges, Outline, PointRow};
use self::query::Query;
use crate::draw::Problem;
use crate::draw::conn_marker::Marker;
use crate::draw::conn_refs::{MAX_RENUMBERED_ENDS, ScanWork};

/// The most connection points a shape may hold after a doubling: what a snap reads of one shape and what a connector end looks at.
pub const MAX_POINTS_PER_SHAPE: u32 = 256;

/// The most `Connection` rows of one shape that are read, counted over the shape, its master and the styles before any is merged.
pub(crate) const MAX_CONNECTION_ROWS_READ: usize = 256;

/// The least and the most a call may ask the minimum distance between points to be, in paper inches (0.01 in to 2 in).
pub const MIN_MIN_GAP: f64 = 0.01;
pub const MAX_MIN_GAP: f64 = 2.0;

/// The minimum distance between points a doubling keeps when a call gives none, in paper inches: 3 mm.
pub const DEFAULT_MIN_GAP: f64 = 3.0 / 25.4;

/// The most steps a section may draw for a point on its curve to be written as a path formula.
pub const MAX_FOLLOW_STEPS: usize = 1_024;

/// The most steps of calc's budget a shape's path-form points may cost each time the shape's geometry or size changes: a tenth of calc's budget for one edit.
pub const MAX_FOLLOW_COST: u64 = 2_000_000;

/// The most `Connect` rows one call renumbers, over all its shapes. **The same number as the walk's own cap** ([`MAX_RENUMBERED_ENDS`]): the call's one counter is the walk's
/// (`ScanWork`), so the two cannot disagree about when a call has renumbered too many ends.
pub const MAX_REGLUED_ENDS: usize = MAX_RENUMBERED_ENDS;

/// The most rows one call writes, over all its shapes: each changed shape's whole own section counts (256 shapes of 256 points).
pub const MAX_ROWS_WRITTEN: usize = 65_536;

/// What a call does to the points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Double,
    Halve,
}

/// A call of [`change_points`].
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub ids: Vec<u32>,
    pub action: Action,
    /// One edge of the one shape named, by the number `shape.connection_edges` gives it.
    pub edge: Option<u32>,
    /// A place on the page in paper inches and how far from it an edge may be: the edge of the shapes named nearest it within that reach is the one changed.
    pub at: Option<((f64, f64), f64)>,
    /// The minimum distance between points a doubling keeps, in paper inches.
    pub min_gap: f64,
}

/// What a call did to one edge.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeChange {
    pub edge: u32,
    pub kind: EdgeKind,
    pub before: u32,
    pub after: u32,
    pub generation: u8,
}

/// An edge a doubling left as it was for want of room.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeSkipped {
    pub edge: u32,
    pub gap: f64,
    pub min_gap: f64,
}

/// What a call did to one shape.
#[derive(Clone, Debug, PartialEq)]
pub struct ShapeChange {
    pub id: u32,
    pub edges: Vec<EdgeChange>,
    pub skipped_edges: Vec<EdgeSkipped>,
    pub points_before: usize,
    pub points_after: usize,
    pub skipped: Option<String>,
}

/// An end of a connector that went to another point, or to the whole of the shape (`to` is `None`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EndReglued {
    pub connector: u32,
    pub begin: bool,
    pub shape: u32,
    pub from: u32,
    pub to: Option<u32>,
}

/// What [`change_points`] did.
#[derive(Clone, Debug)]
pub struct Answer {
    pub page: u32,
    pub action: Action,
    pub changed: bool,
    pub min_gap: f64,
    pub scale_note: Option<String>,
    pub shapes: Vec<ShapeChange>,
    pub reglued: Vec<EndReglued>,
    /// The formulas of other cells that named a row that moved or went and were written again (a connector's end cells and the marker are not counted).
    pub renumbered: usize,
    /// What reading the outlines cost.
    pub work: OutlineWork,
    /// What the walk of the page for references cost.
    pub scan: ScanWork,
    /// The most any shape's path-form points are charged, in calc's steps each time the shape is resized; at most [`MAX_FOLLOW_COST`].
    pub follow_cost: u64,
}

/// Everything read of one shape that a query tells and an edit works from.
struct Loaded {
    id: u32,
    at: ShapeRef,
    outline: Outline,
    rows: Vec<PointRow>,
    on: OnEdges,
    marker: Marker,
    /// The row each term of `marker` names, in the marker's order (`name_terms`).
    term_rows: Vec<Option<u32>>,
    /// The generation of each row a term of `marker` stands for (`name_terms`); every other row is an original.
    added: HashMap<u32, u8>,
    /// Frame to paper inches on the page.
    map: Affine,
    /// The rows the section holds counted over the shape, its master and the styles before any was merged.
    held: usize,
}

impl Loaded {
    /// The generation of the point on row `index`: 0 for an original.
    fn generation(&self, index: u32) -> u8 {
        self.added.get(&index).copied().unwrap_or(0)
    }

    /// The generations of the points of edge `edge`, in their order along it.
    fn generations(&self, edge: usize) -> Vec<u8> {
        self.on.edges.get(edge).map_or_else(Vec::new, |points| points.iter().map(|p| self.generation(p.index)).collect())
    }
}

/// Doubles or halves the connection points of the shapes the request names, on page `page`: see `docs/commands/draw.md`, "Connection points: double
/// and halve". A call that changes nothing is refused in words, and so is one that cannot be made whole: **the document is left as it was**.
pub fn change_points(doc: &mut Document, page: u32, request: &Request) -> Result<Answer, Problem> {
    edit::run(doc, page, request)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/tests.rs"]
mod tests;
