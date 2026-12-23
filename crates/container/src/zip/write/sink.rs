//! A buffer the encoder writes into that grows by `try_reserve` and not by the abort a `Vec` makes when memory is not had (a part of 254 MB deflated into a plain `Vec` aborted the process at its 256 MiB doubling).

use std::io::Write;

use super::Stopped;

/// A buffer the encoder writes into that grows by `try_reserve` and not by the abort a `Vec` makes when memory is not had (a part of 254 MB
/// deflated into a plain `Vec` aborted the process at its 256 MiB doubling). It grows by an eighth of what it holds
/// at least, and by exactly what a write needs when the eighth is not to be had, so that an archive that fits is not refused for a doubling that
/// does not.
pub(super) struct Sink {
    pub(super) out: Vec<u8>,
    /// The most bytes it may hold: what a ZIP entry's size field holds.
    room: usize,
    pub(super) stopped: std::rc::Rc<std::cell::Cell<Stopped>>,
    /// The unit tests' way to run out of memory, which a test cannot do for real: which reservations are refused.
    refuse: crate::fault::Refuse,
}

impl Sink {
    pub(super) fn new(room: usize) -> Sink {
        Sink { out: Vec::new(), room, stopped: std::rc::Rc::new(std::cell::Cell::new(Stopped::No)), refuse: Default::default() }
    }

    /// Makes room for `more` bytes beyond those held, exactly; `false` when the memory is not had. `step` says which of a write's two
    /// reservations this is.
    fn reserve(&mut self, more: usize, step: bool) -> bool {
        if crate::fault::refuses(self.refuse, step) {
            return false;
        }
        self.out.try_reserve_exact(more).is_ok()
    }
}

impl Write for Sink {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let stop = |why: Stopped, cell: &std::cell::Cell<Stopped>| {
            cell.set(why);
            Err(std::io::Error::from(std::io::ErrorKind::OutOfMemory))
        };
        if self.out.len().saturating_add(buf.len()) > self.room {
            return stop(Stopped::TooLarge, &self.stopped);
        }
        if self.out.capacity().saturating_sub(self.out.len()) < buf.len() {
            let step = (self.out.len() / 8).max(buf.len());
            if !self.reserve(step, true) && !self.reserve(buf.len(), false) {
                return stop(Stopped::NoMemory, &self.stopped);
            }
        }
        self.out.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/container/src/zip/write/sink/tests.rs"]
mod tests;
