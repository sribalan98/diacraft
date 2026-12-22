//! Work tallies as shipped: nothing is counted.

/// Counts a graph made by a walk of the whole page.
pub(crate) fn graph_made() {}

/// Counts a graph kept as it was: the page is the very allocation the graph was made for.
pub(crate) fn same_page() {}

/// Counts a graph brought up to date by what an edit replaced.
pub(crate) fn put_right() {}

/// Counts a graph given up for a change it does not follow, and made again.
pub(crate) fn given_up() {}

/// Counts a graph brought up to date with shapes added at the end of the page.
pub(crate) fn appended() {}

/// Counts a sheet whose formulas changed, classified again.
pub(crate) fn reclassified() {}

/// Counts a sheet replaced whose formulas were the same.
pub(crate) fn values_only() {}

/// Counts a sheet that gained, lost or retyped a row.
pub(crate) fn rows_changed() {}

/// Counts a comparison of a page's shapes made in step with the copy before.
pub(crate) fn compared_in_step(_calm: bool) {}

/// Counts a comparison of a page's shapes made by `ID` when the copy before was asked for.
pub(crate) fn by_id(_known_was_asked: bool) {}
