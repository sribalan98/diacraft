//! Seams of the file access checks that tests use: the count of the calls to the file system `resolve` has made in the calling thread.

/// How many calls to the file system `AutomationRoots::check` has made on this thread, for the tests that hold a hostile path to a bounded walk (a count does not move with
/// the load on the machine, as a time does). `#[doc(hidden)]`: nothing in the engine reads it.
#[doc(hidden)]
#[must_use]
pub fn probes_made() -> u64 {
    super::PROBES.with(std::cell::Cell::get)
}
