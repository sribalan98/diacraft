//! Work tallies for tests: the segments `tangent` was asked about, so that a test can hold the walk in from the ends of a path to a count.

thread_local! {
    static TANGENTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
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
