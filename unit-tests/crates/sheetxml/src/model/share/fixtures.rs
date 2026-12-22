//! Fixtures for the share table's tests: an entry with a stream of its own, and the stream that a kept unit is written to.

use std::sync::Arc;

use super::{Share, Sharing, Sink, Unit};

/// A unit as a test gives it to a table: [`Made`](super::Made) and its stream as a box. A decode gives the table the unit and has it make the stream in place ([`Share::enter_walked`]).
pub(in crate::model) struct Entry<T> {
    pub(in crate::model) items: u64,
    pub(in crate::model) unknown: u64,
    pub(in crate::model) value: Option<Arc<T>>,
    /// The stream of the unit: what a later unit is compared with to be proved the same. The table keeps it in its own chunks, and not as an allocation of its own.
    pub(in crate::model) stream: Box<[u8]>,
}

/// A stream kept.
pub(super) struct Recording(pub(super) Vec<u8>);

impl Share {
    /// A share whose every unit has the one key: what a target whose hasher keys no one keeps secret can be made to have.
    pub(in crate::model) fn colliding(mode: Sharing) -> Share {
        let mut share = Share::new(mode);
        share.keyer.collide = true;
        share
    }

    /// Enters a unit read, whose stream is `entry.stream`.
    pub(in crate::model) fn enter<T: Unit>(&mut self, key: u128, entry: Entry<T>) {
        let len = u64::try_from(entry.stream.len()).unwrap_or(u64::MAX);
        if T::table(self).put(key, entry) {
            self.streams = self.streams.saturating_add(len);
        }
    }
}

impl Sink for Recording {
    fn put(&mut self, bytes: &[u8]) {
        self.0.extend_from_slice(bytes);
    }
}
