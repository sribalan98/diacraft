//! Probes of the cloud import keys for the tests of the family: what a key maps to by a size.

use super::{KeyRow, MM_PER_INCH, rows_of};

/// What the import key `name` maps to: `Some(Some(id))` for a generic master, `Some(None)` for a reference master DiaCraft does not build, and `None` when the
/// name is no key. A key that names two kinds is told apart by `size_in`, the drawing's master's size in inches: the row of the nearest size; with no size, the
/// first row. The lookup of the family's tests: a drawing's master is linked by `super::master_of`, which holds it to its size.
pub(crate) fn target_of(name: &str, size_in: Option<(f64, f64)>) -> Option<Option<&'static str>> {
    let found = rows_of(name)?;
    let first = found.first()?;
    if found.iter().all(|row| row.target == first.target) {
        return Some(first.target);
    }
    let Some((w, h)) = size_in.filter(|(w, h)| w.is_finite() && h.is_finite()) else { return Some(first.target) };
    let (w, h) = (w * MM_PER_INCH, h * MM_PER_INCH);
    let off = |row: &KeyRow| (row.size_mm.0 - w).abs() + (row.size_mm.1 - h).abs();
    let nearest = found.iter().fold(first, |best, row| if off(row) < off(best) { row } else { best });
    Some(nearest.target)
}
