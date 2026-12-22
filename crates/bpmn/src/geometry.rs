//! From the units of a diagram, y down, to inches on the page, y up.

mod extent;
mod scale;

pub(crate) use extent::Extent;
pub(crate) use scale::Scale;

/// The units in an inch of a diagram that does not say: the pixels of a screen.
pub(crate) const USUAL_UNITS: f64 = 96.0;

/// The least strip a pool's name is given the room of, in inches.
const LEAST_STRIP: f64 = 0.1;

/// The least the last lane of a pool is left with, as a share of what it had if all were equal.
const LEAST_SHARE: f64 = 0.1;

/// The units in an inch for a diagram's `resolution`: what it says when that is a number from 1 to 10,000, else the usual ones.
pub(crate) fn units_per_inch(resolution: Option<f64>) -> f64 {
    resolution.filter(|units| (1.0..=10_000.0).contains(units)).unwrap_or(USUAL_UNITS)
}

/// The strip of a pool's name, `before` wide in the file. `None` when the lanes leave no room for one.
pub(crate) fn strip(before: f64) -> Option<f64> {
    (before >= LEAST_STRIP).then_some(before)
}

/// How thick each lane of a pool `whole` thick is: as thick as the file says, and the last takes what is left. Lanes that leave the last next to nothing are all made thinner by one share. A
/// lane the file gives no thickness is as thick as it would be in a pool of equal lanes.
pub(crate) fn thicknesses(whole: f64, wanted: &[Option<f64>]) -> Vec<f64> {
    #[expect(clippy::cast_precision_loss, reason = "a count of lanes, far below what a real holds exactly")]
    let even = whole / wanted.len().max(1) as f64;
    let mut all: Vec<f64> = wanted.iter().map(|thickness| thickness.filter(|units| *units > 0.0).unwrap_or(even)).collect();
    let sum: f64 = all.iter().sum();
    let others = sum - all.last().copied().unwrap_or_default();
    if whole - others >= even * LEAST_SHARE {
        if let Some(last) = all.last_mut() {
            *last = whole - others;
        }
    } else {
        all.iter_mut().for_each(|thickness| *thickness *= whole / sum);
    }
    all
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/geometry/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/bpmn/src/geometry/kani_proofs.rs"]
mod kani_proofs;
