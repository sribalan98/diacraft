//! Work tallies as shipped: nothing is counted.

use crate::formatting::Kind;

/// Counts a character of the text `shown` has looked at.
pub(crate) fn text_walked() {}

/// Counts a resolver made for a page.
pub(crate) fn resolver_made() {}

/// Counts a row planned whole by `Edits::set_row`.
pub(crate) fn row_set() {}

/// Counts a pass over a section's rows that took rows out.
pub(crate) fn section_pass() {}

/// Counts a default face asked of the font database.
pub(crate) fn default_looked_up() {}

/// Counts a row read for a range.
pub(crate) fn row_read(_kind: Kind) {}

/// Counts a part visited by the reading of a range.
pub(crate) fn scanned(_kind: Kind) {}
