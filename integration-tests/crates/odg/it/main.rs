//! The `odg` crate's integration tests: one binary, each file a module (AGENTS.md: one test binary per crate).
//!
//! Every input is built in code, by hand from the OASIS ODF standard and from (its vectors carry their
//! id): honest packages through the container's writer (`build.rs`), and hostile ones that no honest writer makes through a ZIP writer of
//! the tests' own (`zipbuild.rs`). No file made by any other program is read. Tests may unwrap and panic: a failing assertion is the point
//! of a test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, reason = "the helper functions of an integration test are not cfg(test) code")]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "the tests cast bounded counts, sizes and byte values"
)]
#![expect(clippy::module_inception, reason = "a test module may share its area's name")]

mod compare;
mod ext;
mod lang;
mod ns;
mod package;
mod read;
mod report;
mod support;
mod write;

/// The allocator of this binary: the system's, with a count of the bytes and the allocations asked for and given back (as
/// `crates/sheetxml`'s and `crates/vsdx`'s were made). `memory_counted` holds what a read says its model holds to what the model keeps, **counted**, which the
/// resident size of the process does not show: a vector's room that nothing has touched is not resident, and what is resident depends on the platform's
/// allocator. Every call goes on to the system's allocator unchanged (`realloc` and `alloc_zeroed` too), so the tests that measure the process measure what
/// they did before.
#[global_allocator]
static GLOBAL: &stats_alloc::StatsAlloc<std::alloc::System> = &stats_alloc::INSTRUMENTED_SYSTEM;
