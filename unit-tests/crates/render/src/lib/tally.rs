//! Work tallies for tests: the segments `tangent` was asked about, so that a test can hold the walk in from the ends of a path to a count, and the rows of `Tabs`
//! sections found by their keys for the stops of a text (`diacraft_doc::work::rows_merged` counts those of a section that is merged).

thread_local! {
    static TANGENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static TAB_ROWS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// Counts a segment `tangent` was asked about.
pub(crate) fn tangent_asked() {
    TANGENTS.with(|c| c.set(c.get() + 1));
}

/// Sets the count back to zero.
pub(crate) fn reset_tangents() {
    TANGENTS.with(|c| c.set(0));
}

/// How many segments `tangent` was asked about.
pub(crate) fn tangents() -> usize {
    TANGENTS.with(std::cell::Cell::get)
}

/// Counts `rows` rows of a `Tabs` section found by their keys for the stops of a text.
pub(crate) fn tab_rows_read(rows: usize) {
    TAB_ROWS.with(|c| c.set(c.get() + rows));
}

/// How many rows of `Tabs` sections this thread has found by their keys.
pub(crate) fn tab_rows() -> usize {
    TAB_ROWS.with(std::cell::Cell::get)
}
