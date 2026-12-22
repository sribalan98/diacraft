//! Which of a shape's two paths is sketched: each wobbles on its own.

/// Which of a shape's two paths is sketched: each wobbles on its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Channel {
    /// The line (channel 0), by `SketchLineChange`.
    Stroke,
    /// The fill outline (channel 1), by `SketchFillChange`.
    Fill,
}

impl Channel {
    pub(super) fn number(self) -> u64 {
        match self {
            Channel::Stroke => 0,
            Channel::Fill => 1,
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/channel/tests.rs"]
mod tests;
