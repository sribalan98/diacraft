//! The scene of one search: what the clearance is, which obstacles are none, where each end leaves from, the grid's lines, and the two questions the search asks of the
//! buckets when it reaches an edge: whether it is blocked, and what the wires along it cost. The grid itself is never built.

mod clean;
mod sc;

pub(crate) use clean::Clean;
pub(crate) use sc::{Edge, Leave, Sc, Spent};

use crate::geom::EPS;

/// The lines of an axis: sorted, and those closer than [`EPS`] merged into one, whose place is the first pinned line of the group (an end's own) or else the first.
pub(crate) fn merged(mut raw: Vec<(f64, bool)>) -> Vec<f64> {
    raw.retain(|(v, _)| v.is_finite());
    raw.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(&(first, _)) = raw.get(i) {
        let mut pinned = None;
        let mut j = i;
        while let Some(&(v, p)) = raw.get(j) {
            if v - first > EPS {
                break;
            }
            if p && pinned.is_none() {
                pinned = Some(v);
            }
            j += 1;
        }
        out.push(pinned.unwrap_or(first));
        i = j;
    }
    out
}

/// The index of the line at `v` (within [`EPS`]), when there is one.
pub(crate) fn find(lines: &[f64], v: f64) -> Option<usize> {
    let i = lines.partition_point(|l| *l < v - EPS);
    lines.get(i).filter(|l| (**l - v).abs() <= EPS).map(|_| i)
}
