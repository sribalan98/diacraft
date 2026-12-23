//! Kani harness for the integer rule of a copy of label text: which fields a range covers ([`covers_field`]).

use super::*;

/// [`covers_field`], for **every** range `start..end` that is not empty within a text of `total` characters and every place `at` in it: a field is covered exactly when it
/// stands between two characters of the range, or at the start of the text when the range starts there, or at the end of the text when the range ends there. So a covered
/// field always stands within `start..=end`, a field strictly inside is always covered, and one at an end of the range that is not an end of the text never is.
#[kani::proof]
fn a_field_is_covered_between_two_characters_of_the_range_or_at_an_end_of_the_text_the_range_reaches() {
    let (at, start, end, total): (usize, usize, usize, usize) = (kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(start < end && end <= total && at <= total);
    let covered = covers_field(at, start, end, total);
    assert!(covered == ((start < at && at < end) || (at == 0 && start == 0) || (at == total && end == total)));
    if covered {
        assert!(start <= at && at <= end);
    }
    if start < at && at < end {
        assert!(covered);
    }
    if (at == start && start > 0) || (at == end && end < total) {
        assert!(!covered);
    }
    kani::cover!(covered & (at == 0), "a field at the start of the text, Select All");
    kani::cover!(covered & (at == total), "a field at the end of the text, Select All");
    kani::cover!(!covered & (at == end), "a field just past a range short of the end");
}
