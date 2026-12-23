//! **What each icon master draws** (M18): a published Tabler definition, two of them set together, or DiaCraft's own drawing, all made into one
//! [`Glyph`]: runs of lines and Bezier curves in shares of a square (x right, y up) and the width of their stroke, in the same shares.
//!
//! * **One icon** (ours, S-R7): a mapped master draws its Tabler icon's own runs, unchanged; it refers to the one published definition of the
//!   icon's file (`stencil::icon_data`), which other masters that show the icon refer to as well.
//! * **Two icons** (ours, S-R7: "where two names join with 'with', DiaCraft sets the two icons together in one master"): a pair draws its first icon
//!   at a share of the square and its second, smaller, at a place of its own ([`Pair`]); both keep the one stroke of the set.
//! * **Own drawing** (ours): DiaCraft's own drawing is made on a 24 by 24 grid, y down as a person draws it, with the set's stroke
//!   of 2 units, round ends and joins, and turned into the same shares ([`Pen`]).

mod pen;

pub(in crate::stencil) use pen::Pen;

use crate::iconset::{IconDef, IconPath, IconSeg};

/// The side of the grid DiaCraft's own drawings are made on, and the width of their stroke on it: the Tabler set's.
pub(in crate::stencil) const GRID: f64 = 24.0;
pub(in crate::stencil) const STROKE: f64 = 2.0;
/// The most runs and segments one drawing makes: a drawing past them is cut (a drawing is code of ours, so this is a guard, not a limit it meets).
const MAX_RUNS: usize = 64;
const MAX_SEGS: usize = 1_000;

/// A bug with the search lens over its lower right: the Bug under magnifying glass (`icons-bugs.bug-under-magnifying-glass`). The lens is set over the
/// bug rather than the bug drawn small inside it, which the set's one stroke would fill.
pub(in crate::stencil) static BUG_UNDER_LENS: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BUG,
    first_at: Place { scale: 0.72, x: 0.0, y: 0.28 },
    second: &crate::stencil::icon_data::tabler::SEARCH,
    second_at: Place { scale: 0.62, x: 0.38, y: 0.0 },
};

/// The two turning arrows with people at their lower right: the Cycle with people (`icons-process.cycle-with-people`).
pub(in crate::stencil) static CYCLE_WITH_PEOPLE: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::REFRESH,
    first_at: Place { scale: 0.75, x: 0.0, y: 0.25 },
    second: &crate::stencil::icon_data::tabler::USERS,
    second_at: Place { scale: 0.6, x: 0.4, y: 0.0 },
};

/// The light bulb with a gear at its lower right: the Lightbulb and gear (`icons-process.lightbulb-and-gear`).
pub(in crate::stencil) static BULB_AND_GEAR: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BULB,
    first_at: Place { scale: 0.8, x: 0.0, y: 0.2 },
    second: &crate::stencil::icon_data::tabler::SETTINGS,
    second_at: Place { scale: 0.5, x: 0.5, y: 0.0 },
};

/// The light bulb with a pencil at its lower right: the Lightbulb and pencil (`icons-process.lightbulb-and-pencil`).
pub(in crate::stencil) static BULB_AND_PENCIL: Pair = Pair {
    first: &crate::stencil::icon_data::tabler::BULB,
    first_at: Place { scale: 0.8, x: 0.0, y: 0.2 },
    second: &crate::stencil::icon_data::tabler::PENCIL,
    second_at: Place { scale: 0.5, x: 0.5, y: 0.0 },
};

/// The control length of a cubic quarter of a circle of radius 1.
const KAPPA: f64 = 0.552_284_749_830_793_4;

/// One run of a glyph: where the pen starts and what it draws from there, in shares of the square.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::stencil) struct Run {
    pub start: (f64, f64),
    pub segs: Vec<IconSeg>,
}

/// A picture in shares of a square, with the width of its one stroke in the same shares.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::stencil) struct Glyph {
    pub runs: Vec<Run>,
    pub stroke: f64,
}

/// Two Tabler icons set together in one master: each at a scale of the square and with the place of its lower left corner.
#[derive(Debug)]
pub(in crate::stencil) struct Pair {
    pub first: &'static IconDef,
    pub first_at: Place,
    pub second: &'static IconDef,
    pub second_at: Place,
}

/// Where an icon of a pair goes: its scale and its lower left corner, in shares of the square.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Place {
    pub scale: f64,
    pub x: f64,
    pub y: f64,
}

/// The art of a master.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) enum Art {
    /// A published Tabler icon.
    Tabler(&'static IconDef),
    /// Two published icons set together.
    Pair(&'static Pair),
    /// DiaCraft's own drawing.
    Own(fn(&mut Pen)),
}

impl Art {
    /// The picture the master draws.
    pub(in crate::stencil) fn glyph(&self) -> Glyph {
        match *self {
            Art::Tabler(def) => Glyph { runs: runs_of(def, Place { scale: 1.0, x: 0.0, y: 0.0 }), stroke: def.stroke / def.width },
            Art::Pair(pair) => {
                let mut runs = runs_of(pair.first, pair.first_at);
                runs.extend(runs_of(pair.second, pair.second_at));
                Glyph { runs, stroke: pair.first.stroke / pair.first.width }
            }
            Art::Own(draw) => {
                let mut pen = Pen::default();
                draw(&mut pen);
                Glyph { runs: pen.runs, stroke: STROKE / GRID }
            }
        }
    }
}

/// The runs of a published icon, placed (a definition's box is its own square: every Tabler outline is drawn on a square view box).
fn runs_of(def: &IconDef, at: Place) -> Vec<Run> {
    let place = |(x, y): (f64, f64)| (at.x + x * at.scale, at.y + y * at.scale);
    def.paths.iter().map(|path: &IconPath| Run { start: place(path.start), segs: path.segs.iter().map(|seg| moved(*seg, place)).collect() }).collect()
}

/// A segment with each of its points moved by `f`.
pub(in crate::stencil) fn moved(seg: IconSeg, f: impl Fn((f64, f64)) -> (f64, f64)) -> IconSeg {
    match seg {
        IconSeg::Line(x, y) => {
            let (x, y) = f((x, y));
            IconSeg::Line(x, y)
        }
        IconSeg::Quad(a, b, x, y) => {
            let ((a, b), (x, y)) = (f((a, b)), f((x, y)));
            IconSeg::Quad(a, b, x, y)
        }
        IconSeg::Cubic(a, b, c, d, x, y) => {
            let ((a, b), (c, d), (x, y)) = (f((a, b)), f((c, d)), f((x, y)));
            IconSeg::Cubic(a, b, c, d, x, y)
        }
    }
}

/// A point of the grid as a share of the square, y up.
fn share((x, y): (f64, f64)) -> (f64, f64) {
    (x / GRID, 1.0 - y / GRID)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_icons/art/tests.rs"]
mod tests;
