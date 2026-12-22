//! The `Ruler & Grid` cells of a page, each axis as `(x, y)`, in drawing inches (`V`), as the page sheet holds them or the root does.

use diacraft_doc::{CellAddr, SheetRef};
use diacraft_units::{Unit, parse_unit};

use super::{Axis, COARSE_AT_125, GridLook, Ladder, Marks, SLACK, Thresholds, finest_of, major_of};
use crate::draw::Reader;

/// The smallest pitch of a ruler counted in halves, in its unit (1/8), which doubles until the ticks are far enough apart.
const BASE_PITCH: f64 = 0.125;

/// The most doublings of the base pitch: a bound for the search, which a finite zoom ends far sooner.
const MAX_DOUBLINGS: u32 = 40;

/// A major is one drawing unit while a unit is at least this many points on the screen (0.3 of a logical inch, our reading of the
/// measured 28.8)...
pub(super) const MAJOR_LEAST: f64 = 28.8;

/// ... and at most this many (ten times it; the run bracketed it between 288 and 292).
pub(super) const MAJOR_MOST: f64 = 288.0;

/// Measured at 125% display scaling (120 dpi).
const FINEST_AT_125: Thresholds = Thresholds { twice: 9.40, two_and_a_half: 9.44 };

/// Measured at 100% display scaling (96 dpi).
const FINEST_AT_100: Thresholds = Thresholds { twice: 9.744, two_and_a_half: 9.80 };

/// **provisional**: a display scaling from this up takes the 125% thresholds, and one below it the 100% ones.
const SCALING_SPLIT: f64 = 1.125;

/// **our inference** from the measurements (1.97 to 2.03 times): Normal makes the thresholds twice as large; Fine is the thresholds
/// themselves.
const NORMAL_FACTOR: f64 = 2.0;

/// At 100% display scaling, **our inference**: four times Fine's thresholds (38.98 and 39.2), inside the measured bracket (above 38.4, at
/// most 40.8).
const COARSE_FACTOR_AT_100: f64 = 4.0;

/// Where even the major is too close the lines go to the smallest whole multiple of it that is not (twice it was the most seen); a bound
/// for a hostile zoom.
pub(super) const MAX_MULTIPLE: f64 = 1.0e6;

/// A next coarser step more than this many times the size is the 2.5 of the ladder (5 to 2, 2.5 to 1), and one under it the 2 (2 to 1, 1 to 0.5).
pub(super) const RATIO_SPLIT: f64 = 2.25;

/// A fixed grid keeps its lines at least this many device pixels apart, at every display scaling.
const FIXED_LEAST_PIXELS: f64 = 3.5;

/// The most a fixed grid is thinned (every m-th line): a bound a hostile spacing cannot pass.
const MAX_THINNING: f64 = 1.0e12;

/// How far under the major its divisors are looked for (ten thousand times smaller): far more than the measured thresholds need (the finest is at
/// least a thirtieth of the major), and a bound for a hostile spacing.
pub(super) const DIVISORS_RANGE: f64 = 1.0e4;

/// The roots of the `Ruler & Grid` cells, which a page that holds none reads.
const ROOT_GRID_DENSITY: f64 = 8.0;

const ROOT_RULER_DENSITY: f64 = 32.0;

/// The `Ruler & Grid` cells of a page, each axis as `(x, y)`, in drawing inches (`V`), as the page sheet holds them or the root does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridCells {
    pub density: (f64, f64),
    pub spacing: (f64, f64),
    pub origin: (f64, f64),
    pub ruler_density: (f64, f64),
    pub ruler_origin: (f64, f64),
    /// The unit the ruler counts in: `DrawingScale`'s `U` when it names a length or a unit of time (the page's measurement units), else the inch.
    pub ruler_unit: Unit,
}

impl GridCells {
    /// The cells of page `page` as the reader sees them: a cell the page does not hold reads the root's value.
    pub(crate) fn read(reader: &Reader<'_>, page: u32) -> GridCells {
        let sheet = SheetRef::Page(page);
        let root = GridCells::default();
        let get = |name: &str, fallback: f64| {
            if reader.is_set(&sheet, &CellAddr::direct(name)) {
                let n = reader.number(&sheet, name);
                if n.is_finite() { n } else { fallback }
            } else {
                fallback
            }
        };
        // The `U` of the cell that holds the value, or, for a formula with no saved value, of the cell that holds the formula.
        let ruler_unit = reader
            .resolver()
            .resolve(&sheet, &CellAddr::direct("DrawingScale"))
            .and_then(|found| found.value.cell.or(found.formula.cell).and_then(|c| c.unit.as_deref()).and_then(parse_unit))
            .filter(|u| crate::lengths::shows_measurements(*u))
            .unwrap_or(root.ruler_unit);
        GridCells {
            density: (get("XGridDensity", root.density.0), get("YGridDensity", root.density.1)),
            spacing: (get("XGridSpacing", root.spacing.0), get("YGridSpacing", root.spacing.1)),
            origin: (get("XGridOrigin", root.origin.0), get("YGridOrigin", root.origin.1)),
            ruler_density: (get("XRulerDensity", root.ruler_density.0), get("YRulerDensity", root.ruler_density.1)),
            ruler_origin: (get("XRulerOrigin", root.ruler_origin.0), get("YRulerOrigin", root.ruler_origin.1)),
            ruler_unit,
        }
    }

    fn pick<T: Copy>(pair: (T, T), axis: Axis) -> T {
        match axis {
            Axis::X => pair.0,
            Axis::Y => pair.1,
        }
    }

    /// The grid's lines on one axis at this zoom, in paper inches: the finest of [`GridCells::look`], the lines drawn and snapped to. `None` for a fixed grid
    /// with no spacing.
    pub fn grid(&self, axis: Axis, k: f64, zoom: f64, scaling: f64) -> Option<Marks> {
        self.look(axis, k, zoom, scaling).map(|l| l.lines)
    }

    /// The grid of one axis as it is drawn at this zoom on a display of `scaling` device pixels to a point: its finest lines in paper
    /// inches, how many of them make a major, and the gray of each. `None` for a fixed grid with no spacing, and for numbers that make no line.
    ///
    /// `k` is the drawing inches to a paper inch, `zoom` the screen points (logical px) to a paper inch and `scaling` the device pixels to a point (1 at
    /// 100% display scaling, 1.25 at 125%; one that is no number above 0 reads as 1).
    pub fn look(&self, axis: Axis, k: f64, zoom: f64, scaling: f64) -> Option<GridLook> {
        let (density, spacing, origin) = (Self::pick(self.density, axis), Self::pick(self.spacing, axis), Self::pick(self.origin, axis));
        let spacing = if spacing.is_finite() && spacing > 0.0 { spacing } else { 0.0 };
        let scaling = if scaling.is_finite() && scaling > 0.0 { scaling } else { 1.0 };
        if !(k.is_finite() && k > 0.0 && zoom.is_finite() && zoom > 0.0) {
            return None;
        }
        if density.round() == 0.0 {
            // The set spacing at every zoom, one gray, every m-th line where they would be too close (none with no spacing).
            if spacing <= 0.0 {
                return None;
            }
            let apart = points_apart(spacing, k, zoom) * scaling;
            if !(apart.is_finite() && apart > 0.0) {
                return None;
            }
            let every = if apart >= FIXED_LEAST_PIXELS * (1.0 - SLACK) { 1.0 } else { (FIXED_LEAST_PIXELS / apart * (1.0 - SLACK)).ceil() };
            if !(every.is_finite() && every <= MAX_THINNING) {
                return None;
            }
            let lines = Marks::new(spacing * every, origin, k)?;
            return Some(GridLook { lines, per_major: 1, fixed: true, ladder: Ladder::Decimal });
        }
        // The ladder is the page's drawing unit's, measured on the screen through the drawing scale.
        let (ladder, per_unit) = Ladder::of(self.ruler_unit);
        let unit_points = points_apart(per_unit, k, zoom);
        if !(unit_points.is_finite() && unit_points > 0.0) {
            return None;
        }
        let major = major_of(ladder, unit_points);
        let least = thresholds(density, scaling);
        let (finest, per_major) = finest_of(ladder, major, unit_points, least, spacing / per_unit);
        let lines = Marks::new(finest * per_unit, origin, k)?;
        Some(GridLook { lines, per_major, fixed: false, ladder })
    }

    /// The ruler's subdivisions on one axis at this zoom, in paper inches.
    #[expect(clippy::cast_possible_truncation, reason = "a ruler density is a whole number cell")]
    pub fn ruler(&self, axis: Axis, k: f64, zoom: f64) -> Option<Marks> {
        let (density, origin) = (Self::pick(self.ruler_density, axis), Self::pick(self.ruler_origin, axis));
        let min_points = match density.round() as i64 {
            32 => 8.0,
            16 => 16.0,
            8 => 32.0,
            _ => 16.0,
        };
        // The ruler's unit, in drawing inches (inches on a page in feet and inches, an inch a day for the units of time); the pitch is counted in it.
        let per_unit = crate::lengths::inches_per_unit(crate::lengths::ruler_unit(self.ruler_unit));
        let points_per_unit = points_apart(per_unit, k, zoom);
        if !(points_per_unit.is_finite() && points_per_unit > 0.0) {
            return None;
        }
        let least = min_points * (1.0 - SLACK) / points_per_unit;
        let pitch_units = if counts_in_halves(self.ruler_unit) {
            let mut pitch = BASE_PITCH;
            for _ in 0..MAX_DOUBLINGS {
                if pitch >= least {
                    break;
                }
                pitch *= 2.0;
            }
            pitch
        } else {
            ladder_at_least(least)
        };
        Marks::new(pitch_units * per_unit, origin, k)
    }
}

impl Default for GridCells {
    fn default() -> Self {
        GridCells {
            density: (ROOT_GRID_DENSITY, ROOT_GRID_DENSITY),
            spacing: (0.0, 0.0),
            origin: (0.0, 0.0),
            ruler_density: (ROOT_RULER_DENSITY, ROOT_RULER_DENSITY),
            ruler_origin: (0.0, 0.0),
            ruler_unit: Unit::Inch,
        }
    }
}

/// How many screen points a distance of `drawing_inches` is, at `k` drawing inches to a paper inch and `zoom` points to a paper inch.
fn points_apart(drawing_inches: f64, k: f64, zoom: f64) -> f64 {
    drawing_inches / k * zoom
}

/// The smallest of 1, 2 and 5 times a power of ten that is at least `x`; 1 for an `x` that is not above 0.
fn ladder_at_least(x: f64) -> f64 {
    if !(x.is_finite() && x > 0.0) {
        return 1.0;
    }
    let base = 10f64.powf(x.log10().floor().clamp(-9.0, 15.0));
    [1.0, 2.0, 5.0, 10.0].iter().map(|m| m * base).find(|c| *c >= x * (1.0 - SLACK)).unwrap_or(10.0 * base)
}

/// The thresholds of a density at a display scaling, in points. Fine is the measured thresholds of the scaling; Normal twice
/// them; Coarse the measured 38.4 at 125% and four times Fine's at 100%. Any other density reads as Normal.
#[expect(clippy::cast_possible_truncation, reason = "a grid density is a whole number cell")]
fn thresholds(density: f64, scaling: f64) -> Thresholds {
    let at_125 = scaling >= SCALING_SPLIT;
    let fine = if at_125 { FINEST_AT_125 } else { FINEST_AT_100 };
    let times = |f: f64| Thresholds { twice: fine.twice * f, two_and_a_half: fine.two_and_a_half * f };
    match density.round() as i64 {
        8 => fine,
        2 if at_125 => COARSE_AT_125,
        2 => times(COARSE_FACTOR_AT_100),
        _ => times(NORMAL_FACTOR),
    }
}

/// Whether a ruler counts in halves (eighths and their doublings), against tens: the fractional inch and mile (`IN_F`,
/// `MI_F`), and feet and inches, whose ruler writes inches; every other unit, the decimal inch and mile among them, steps by 1, 2 and 5 times a power of ten, as the reference's
/// ruler on a decimal-inch page read.
fn counts_in_halves(unit: Unit) -> bool {
    matches!(unit, Unit::InchFine | Unit::MileFine | Unit::FeetInches)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/snap/grid/grid_cells/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/snap/grid/grid_cells/kani_proofs.rs"]
mod kani_proofs;
