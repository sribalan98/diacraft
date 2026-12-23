//! Absolute transport budgets, independent of the time spent running a request: a peer can be slow to
//! start a line, slow to finish it, or slow to read the answer, and each has its own limit.

mod deadline_reader;
mod deadline_writer;

pub(super) use deadline_reader::DeadlineReader;
pub(super) use deadline_writer::DeadlineWriter;

use std::io;
use std::time::{Duration, Instant};

use super::Clock;

fn deadline(clock: &Clock, budget: Duration) -> io::Result<Instant> {
    clock.now().checked_add(budget).ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "control transport deadline out of range"))
}

/// What is left of the budget ending at `until`, or a timeout once it has ended (a socket timeout of zero
/// means "never", so zero is not passed on).
fn remaining(clock: &Clock, until: Option<Instant>) -> io::Result<Duration> {
    until
        .and_then(|d| d.checked_duration_since(clock.now()))
        .filter(|d| !d.is_zero())
        .ok_or_else(|| io::Error::new(io::ErrorKind::TimedOut, "control transport deadline exceeded"))
}
