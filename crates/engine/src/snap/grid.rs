//! The lines of the grid and the ruler's subdivisions that a drag can snap to (`docs/commands/page.md`, "The grid").
//!
//! The cells are lengths in the page's **drawing units**: a line at `origin + n * pitch` is at `(origin + n * pitch) / k` **paper inches**,
//! `k` being the drawing inches to a paper inch ([`crate::draw::units_per_inch`]), divided once here; `zoom` is screen points to a paper inch and
//! `scaling` device pixels to a point. A variable grid's major and finest pitches are values of the unit's [`Ladder`] (
//! `major_of`, `finest_of`), and a density other than the four reads as Normal; a fixed grid is its origin plus multiples of its spacing;
//! the grays are [`GridLook::tone`]'s; a shape snaps to every line drawn (
//! [`GridCells::grid`]) and to the ruler's ticks ([`GridCells::ruler`]). Rows the measurements left open are marked **provisional** where their
//! numbers are named.

mod axis;
mod grid_cells;
mod grid_look;
mod marks;

pub use axis::Axis;
pub use grid_cells::GridCells;
pub use grid_look::GridLook;
pub use marks::Marks;

use self::grid_cells::{DIVISORS_RANGE, MAJOR_LEAST, MAJOR_MOST, MAX_MULTIPLE, RATIO_SPLIT};

use diacraft_units::Unit;

/// Measured at 125% display scaling: Coarse's threshold is 38.4 points (48 device px), a pitch that measures exactly it being drawn.
const COARSE_AT_125: Thresholds = Thresholds { twice: 38.4, two_and_a_half: 38.4 };

/// The most values of a ladder one search reads: a bound for numbers that are no zoom anyone uses.
const MAX_LADDER_VALUES: usize = 256;

/// A relative slack for "at least this many points apart", so that a pitch that lands exactly on the limit (8 drawing inches at 1/4 inch to the
/// foot and 96 points to the inch) is not turned down by the last bit of a division.
const SLACK: f64 = 1.0e-9;

/// How far apart the finest lines are at the least on the screen at Fine, in points, when the next coarser step is twice the size
/// (`twice`) and when it is 2.5 times the size (`two_and_a_half`), at one display scaling.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Thresholds {
    twice: f64,
    two_and_a_half: f64,
}

/// The pitches a page's unit allows, in that unit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ladder {
    /// 1, 2 and 5 times a power of ten: inches, millimetres, centimetres, metres, decimal feet, and (**provisional**) every unit not named below.
    Decimal,
    /// Fractional inches (`IN_F`), and (**provisional**) fractional miles (`MI_F`): halves below one unit, then 3 units (seen), then 6, 12, 24, 48 and
    /// on by doubling (**provisional**).
    Halves,
    /// Feet and inches (`F_I`), counted in feet: below a foot 6 in, 3 in, 1 in, then halves of an inch; above, 2 ft (seen), then 5, 10, 20, 50 ft
    /// (**provisional**: the decimal ladder).
    FeetInches,
}

impl Ladder {
    /// The ladder of a page whose `DrawingScale` is in `unit`, and the drawing inches in one unit of it (a foot for feet and inches, whose cells count inches).
    fn of(unit: Unit) -> (Ladder, f64) {
        let per_unit = unit.base_per_unit();
        let per_unit = if per_unit.is_finite() && per_unit > 0.0 { per_unit } else { 1.0 };
        match unit {
            Unit::InchFine | Unit::MileFine => (Ladder::Halves, per_unit),
            Unit::FeetInches => (Ladder::FeetInches, 12.0),
            _ => (Ladder::Decimal, per_unit),
        }
    }

    /// How many steps of a major the steps of the second gray are (the q): a fifth of them on a decimal page, a quarter on the others.
    fn quarter_or_fifth(self) -> u32 {
        match self {
            Ladder::Decimal => 5,
            Ladder::Halves | Ladder::FeetInches => 4,
        }
    }

    /// The values of the ladder from `lo` to `hi` (to the relative slack), smallest first, at most [`MAX_LADDER_VALUES`] of them; none for a range that
    /// is no number above 0.
    #[expect(clippy::cast_possible_truncation, reason = "exponents are clamped to -1100 to 1100, so fit i32")]
    fn values(self, lo: f64, hi: f64) -> Vec<f64> {
        if !(lo.is_finite() && hi.is_finite() && lo > 0.0 && hi >= lo) {
            return Vec::new();
        }
        let (lo, hi) = (lo * (1.0 - SLACK), hi * (1.0 + SLACK));
        let mut out: Vec<f64> = Vec::new();
        let mut push = |v: f64| {
            if v.is_finite() && v >= lo && v <= hi && out.len() < MAX_LADDER_VALUES {
                out.push(v);
            }
        };
        // Powers of `base` times the mantissas, over the exponents that reach from `lo` to `hi`.
        let powers = |base: f64| {
            let e = |x: f64| (x.ln() / base.ln()).floor().clamp(-1100.0, 1100.0) as i32;
            (e(lo) - 1)..=(e(hi) + 1)
        };
        let decimal_from = |push: &mut dyn FnMut(f64), from: f64| {
            for e in powers(10.0) {
                for m in [1.0, 2.0, 5.0] {
                    let v = m * 10f64.powi(e);
                    if v >= from {
                        push(v);
                    }
                }
            }
        };
        match self {
            Ladder::Decimal => decimal_from(&mut push, 0.0),
            Ladder::Halves => {
                for e in powers(2.0) {
                    let half = 2f64.powi(e);
                    if half <= 1.0 {
                        push(half);
                    }
                    let three = 3.0 * half;
                    if three >= 3.0 {
                        push(three);
                    }
                }
            }
            Ladder::FeetInches => {
                push(0.5);
                push(0.25);
                // An inch and its halves: 2 to the power e over 12, e at most 0, over the exponents that reach from `lo` to `hi` in inches.
                let inch_exponent = |x: f64| (12.0 * x).log2().floor().clamp(-1100.0, 1100.0) as i32;
                for e in (inch_exponent(lo) - 1)..=(inch_exponent(hi) + 1).min(0) {
                    push(2f64.powi(e) / 12.0);
                }
                decimal_from(&mut push, 1.0);
            }
        }
        out.sort_by(f64::total_cmp);
        out.dedup_by(|a, b| (*a - *b).abs() <= SLACK * b.abs());
        out
    }
}

/// How many of `small` make `large`, when that is a whole number (to the relative slack): `None` when it is not, or when it is too large to count.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the count is checked whole from 1 to u32::MAX")]
fn times_in(small: f64, large: f64) -> Option<u32> {
    let n = large / small;
    let whole = n.round();
    (n.is_finite() && whole >= 1.0 && whole <= f64::from(u32::MAX) && (n - whole).abs() <= 1.0e-6 * whole).then_some(whole as u32)
}

/// The major, in the page's unit, of a grid one of whose units is `unit_points` points on the screen: one unit from 28.8 to 288 points
/// (exactly 28.8 being enough); below, the smallest value of the ladder above one unit that measures at least 28.8; above, the largest under one
/// unit that measures at most 288.
fn major_of(ladder: Ladder, unit_points: f64) -> f64 {
    if unit_points * (1.0 + SLACK) >= MAJOR_LEAST && unit_points <= MAJOR_MOST * (1.0 + SLACK) {
        return 1.0;
    }
    if unit_points < MAJOR_LEAST {
        let least = MAJOR_LEAST / unit_points;
        ladder.values(least, least * 12.0).into_iter().find(|v| *v > 1.0 + SLACK && *v * unit_points >= MAJOR_LEAST * (1.0 - SLACK)).unwrap_or(least)
    } else {
        let most = MAJOR_MOST / unit_points;
        ladder
            .values(most / 12.0, most)
            .into_iter()
            .rev()
            .find(|v| *v < 1.0 - SLACK && *v * unit_points <= MAJOR_MOST * (1.0 + SLACK))
            .unwrap_or(most)
    }
}

/// The finest of a grid whose major is `major` units, one unit of which is `unit_points` points, with the thresholds `least`
/// and a spacing of `spacing` units (0 for none), and how many finest steps make the major (1 when the lines are the major or a multiple of it). The
/// steps it chooses from are the major's half and the values of the ladder that go into the major a whole number of times; the finest is the smallest
/// of them that is at least its threshold apart (taken by how much larger the next coarser step is) and not under the spacing. Where even the major
/// is too close the lines go to the smallest whole multiple of it that is not, one gray. **Provisional**: a spacing wider than the
/// major leaves the major.
fn finest_of(ladder: Ladder, major: f64, unit_points: f64, least: Thresholds, spacing: f64) -> (f64, u32) {
    let measured = |v: f64| v * unit_points;
    if measured(major) < least.twice * (1.0 - SLACK) {
        let times = (least.twice / measured(major) * (1.0 - SLACK)).ceil().clamp(1.0, MAX_MULTIPLE);
        return (major * times, 1);
    }
    let mut steps: Vec<f64> =
        ladder.values(major / DIVISORS_RANGE, major).into_iter().filter(|v| *v < major * (1.0 - SLACK) && times_in(*v, major).is_some()).collect();
    steps.push(major);
    steps.push(major / 2.0);
    steps.sort_by(|a, b| b.total_cmp(a));
    steps.dedup_by(|a, b| (*a - *b).abs() <= SLACK * b.abs());
    let mut finest = major;
    for pair in steps.windows(2) {
        let (coarser, step) = (pair[0], pair[1]);
        let threshold = if coarser / step > RATIO_SPLIT { least.two_and_a_half } else { least.twice };
        if measured(step) >= threshold * (1.0 - SLACK) && step >= spacing * (1.0 - SLACK) {
            finest = step;
        } else {
            break;
        }
    }
    (finest, times_in(finest, major).unwrap_or(1).max(1))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/grid/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/engine/src/snap/grid/kani_proofs.rs"]
mod kani_proofs;
