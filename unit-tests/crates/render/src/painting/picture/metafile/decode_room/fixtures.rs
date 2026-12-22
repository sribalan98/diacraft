//! Fixtures for the metafile decoding room's tests: a room with all the time there is, and one with none.

use std::time::Duration;

use super::DecodeRoom;

impl DecodeRoom {
    /// All the time there is, and the forced decode unused.
    pub(crate) fn unlimited() -> DecodeRoom {
        DecodeRoom { left: None, force: true, clock: crate::frames::clock::Clock::system(), pixels: u64::MAX, short: false }
    }

    /// No time at all, and the forced decode unused.
    pub(crate) fn spent() -> DecodeRoom {
        DecodeRoom { left: Some(Duration::ZERO), force: true, clock: crate::frames::clock::Clock::system(), pixels: u64::MAX, short: false }
    }
}
