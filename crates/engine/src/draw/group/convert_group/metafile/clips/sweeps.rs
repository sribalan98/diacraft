//! What the path library may still be asked to do for one command: its own limit for one operation, shared by all of them.

use craft_pathops::{Limits, MAX_SWEEP_WORK};

/// The work the path library may be given for one element of the paths of a call, and the least for a call, in its own measure (the sweep line's units, about 17 million
/// a second): its limit for one operation pays for 256,000 elements, or 16,000 calls at the least.
const WORK_PER_ELEMENT: u64 = 390;
const LEAST_WORK: u64 = 6_250;

/// What the path library may still be asked to do for one command: its own limit for one operation, shared by all of them. Each call is charged the most it is allowed, and
/// may cross lines in as many places as the same share of the library's limit on crossings.
pub(in super::super::super) struct Sweeps {
    left: u64,
}

impl Sweeps {
    /// The limits of a call over paths of `elements` elements, or `None` when too little is left for it.
    pub(super) fn allow(&mut self, elements: usize) -> Option<Limits> {
        let ask = u64::try_from(elements).unwrap_or(u64::MAX).saturating_mul(WORK_PER_ELEMENT).max(LEAST_WORK);
        self.left = self.left.checked_sub(ask)?;
        Some(crate::draw::shapeops::sweep_limits(ask))
    }
}

impl Default for Sweeps {
    fn default() -> Sweeps {
        Sweeps { left: MAX_SWEEP_WORK }
    }
}

#[cfg(test)]
#[path = "../../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/clips/sweeps/tests.rs"]
mod tests;
