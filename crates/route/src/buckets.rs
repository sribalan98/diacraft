//! The obstacles and the wires, in the buckets of a uniform grid (the layout of the engine's snap index: uniform cells, a list of big boxes every query looks at, and
//! each visit counted), and the bounded queries the search asks of them.
//!
//! Nothing here iterates a hash map: the buckets are a `BTreeMap`, so every answer is the same on every machine.

mod index;
mod leg;
mod obstacles;
mod wires;

pub use index::bucket_of;
pub use obstacles::{Obstacle, Obstacles, Query};
pub use wires::{Wire, Wires};

pub(crate) use leg::Leg;

/// The most bucket entries one query visits (a box in several buckets is an entry in each). A query that reaches it is cut, and says so.
pub const MAX_QUERY_VISITS: usize = 4_096;
/// The most entries the search's area query visits: it reads every box and leg of an area, at most 2,048 boxes and 4,096 legs, a few buckets each.
pub(crate) const MAX_AREA_VISITS: usize = 16_384;

/// The size of a bucket for boxes with these longer sides: twice the median, and never below a millionth.
fn cell_for(mut sides: Vec<f64>) -> f64 {
    sides.retain(|s| s.is_finite() && *s > 0.0);
    sides.sort_by(f64::total_cmp);
    let median = sides.get(sides.len() / 2).copied().unwrap_or(1.0);
    (2.0 * median).clamp(1.0e-6, 1.0e6)
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/route/src/buckets/kani_k9.rs"]
mod kani_k9;
