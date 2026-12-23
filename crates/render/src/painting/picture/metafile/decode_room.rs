//! What a frame has for decoding the bitmaps of its pictures, all of them together: the time it has left, and one decode it may force when the time is gone.

use std::time::Duration;

/// What a frame has for decoding the bitmaps of its pictures, all of them together: the time it has left, and one decode it may force when
/// the time is gone. The forced decode is what lets a picture move on in a frame that has no time (every picture would otherwise wait for
/// time that does not come); it is **one a frame**, not one a picture, so a page of many pictures costs the frame's time and one bitmap.
#[derive(Clone, Debug)]
pub(crate) struct DecodeRoom {
    pub left: Option<Duration>,
    pub force: bool,
    /// Where the time is read (the frame's clock).
    pub clock: crate::frames::clock::Clock,
    /// The pixels the room may still decode (the frame's work left, in pixels), which each decode takes from **before** it is made: an image past
    /// what is left waits, with the images after it, as one past the time does. `u64::MAX` is a frame with no work budget.
    pub pixels: u64,
    /// Set when an image waited for want of pixels: the frame's work is spent.
    pub short: bool,
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/picture/metafile/decode_room/fixtures.rs"]
mod fixtures;
