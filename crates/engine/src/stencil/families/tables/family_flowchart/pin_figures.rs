//! The markers of the Pin Marking Shapes: DiaCraft's own marker for each master, as its M18 words describe it. A marker fills the box; the label
//! stands to its right (a member of the group, `pin_marking.rs`).

use super::draw::{OVAL, bow, curve, disc, line, on, open, poly, solid, to};
use crate::stencil::PathSpec;

/// A diamond of the share `$inset` inside the box.
macro_rules! diamond {
    ($inset:expr) => {
        poly![(0.5, $inset), (1.0 - $inset, 0.5), (0.5, 1.0 - $inset), ($inset, 0.5)]
    };
}

/// A pin: a round head over a point at the bottom middle; the head's circle fills the top `$head` of the box.
macro_rules! teardrop {
    ($head:expr) => {
        solid(&[to(0.5, 0.0), on(0.067, 1.0 - $head * 0.75), curve((0.933, 1.0 - $head * 0.75), (0.5, 1.0), 0.5, $head * 0.5), on(0.5, 0.0)])
    };
}

/// A ring drawn just inside the box as a stroke, `$gap` of the box in from its edge.
macro_rules! line_ring {
    ($gap:expr) => {
        open(&[
            to($gap, 0.5),
            curve((1.0 - $gap, 0.5), (0.5, 1.0 - $gap), 0.5 - $gap, 0.5 - $gap),
            curve(($gap, 0.5), (0.5, $gap), 0.5 - $gap, 0.5 - $gap),
        ])
    };
}

/// A five-pointed star that fills the box.
const STAR_5: PathSpec = poly![
    (0.5, 1.0),
    (0.618, 0.618),
    (1.0, 0.618),
    (0.691, 0.382),
    (0.809, 0.0),
    (0.5, 0.236),
    (0.191, 0.0),
    (0.309, 0.382),
    (0.0, 0.618),
    (0.382, 0.618),
];

pub(super) static DOT_1: [PathSpec; 1] = [OVAL];
pub(super) static DOT_2: [PathSpec; 2] = [OVAL, disc!(0.15, 0.15, 0.85, 0.85)];
pub(super) static DOT_3: [PathSpec; 2] = [disc!(0.12, 0.12, 0.88, 0.88), line_ring!(0.0)];
pub(super) static DOT_4: [PathSpec; 2] = [disc!(0.1, 0.1, 0.9, 0.9), line_ring!(0.03)];

pub(super) static DIAMOND_1: [PathSpec; 1] = [diamond!(0.0)];
pub(super) static DIAMOND_2: [PathSpec; 2] = [diamond!(0.0), diamond!(0.12)];
pub(super) static DIAMOND_3: [PathSpec; 2] = [diamond!(0.14), line![(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.5, 0.0)]];
pub(super) static DIAMOND_4: [PathSpec; 1] = [diamond!(0.0)];
/// A tall outlined diamond holding a small filled dot (two members: the diamond and the dot).
pub(super) static DIAMOND_5: [PathSpec; 1] = [diamond!(0.0)];
pub(super) static SMALL_DOT: [PathSpec; 1] = [OVAL];

pub(super) static TRIANGLE_1: [PathSpec; 1] = [poly![(0.0, 0.067), (1.0, 0.067), (0.5, 0.933)]];
pub(super) static TRIANGLE_2: [PathSpec; 2] = [poly![(0.0, 0.067), (1.0, 0.067), (0.5, 0.933)], poly![(0.15, 0.15), (0.85, 0.15), (0.5, 0.76)]];

/// A triangle with rounded corners.
const ROUNDED_TRIANGLE: PathSpec = solid(&[
    to(0.12, 0.067),
    on(0.88, 0.067),
    bow((0.96, 0.2), (0.975, 0.11)),
    on(0.58, 0.86),
    bow((0.42, 0.86), (0.5, 0.933)),
    on(0.04, 0.2),
    bow((0.12, 0.067), (0.025, 0.11)),
]);

pub(super) static ROUNDED_TRIANGLE_1: [PathSpec; 1] = [ROUNDED_TRIANGLE];
pub(super) static ROUNDED_TRIANGLE_2: [PathSpec; 2] = [ROUNDED_TRIANGLE, poly![(0.2, 0.17), (0.8, 0.17), (0.5, 0.72)]];

/// A short arrow pointing right.
pub(super) static ARROW_1: [PathSpec; 1] = [poly![(0.0, 0.25), (0.5, 0.25), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.5, 0.75), (0.0, 0.75)]];
pub(super) static ARROW_2: [PathSpec; 1] = [poly![(1.0, 0.25), (0.5, 0.25), (0.5, 0.0), (0.0, 0.5), (0.5, 1.0), (0.5, 0.75), (1.0, 0.75)]];
/// A wider arrow.
pub(super) static ARROW_3: [PathSpec; 1] = [poly![(0.0, 0.3), (0.45, 0.3), (0.45, 0.0), (1.0, 0.5), (0.45, 1.0), (0.45, 0.7), (0.0, 0.7)]];
pub(super) static ARROW_4: [PathSpec; 1] = [poly![(1.0, 0.3), (0.55, 0.3), (0.55, 0.0), (0.0, 0.5), (0.55, 1.0), (0.55, 0.7), (1.0, 0.7)]];
/// A broad arrow with a flat tail.
pub(super) static ARROW_5: [PathSpec; 1] = [poly![(0.0, 0.1), (0.5, 0.1), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.5, 0.9), (0.0, 0.9)]];
/// A tall arrow pointing down.
pub(super) static ARROW_6: [PathSpec; 1] = [poly![(0.28, 1.0), (0.72, 1.0), (0.72, 0.45), (1.0, 0.45), (0.5, 0.0), (0.0, 0.45), (0.28, 0.45)]];
/// A chevron pointing right.
pub(super) static ARROW_7: [PathSpec; 1] = [poly![(0.0, 0.0), (0.55, 0.0), (1.0, 0.5), (0.55, 1.0), (0.0, 1.0), (0.45, 0.5)]];
pub(super) static ARROW_8: [PathSpec; 1] = [poly![(1.0, 0.0), (0.45, 0.0), (0.0, 0.5), (0.45, 1.0), (1.0, 1.0), (0.55, 0.5)]];

/// A notched arrow.
pub(super) static ARROW_9: [PathSpec; 1] =
    [poly![(0.0, 0.2), (0.55, 0.2), (0.55, 0.0), (1.0, 0.5), (0.55, 1.0), (0.55, 0.8), (0.0, 0.8), (0.2, 0.5)]];

pub(super) static ARROW_10: [PathSpec; 1] =
    [poly![(1.0, 0.2), (0.45, 0.2), (0.45, 0.0), (0.0, 0.5), (0.45, 1.0), (0.45, 0.8), (1.0, 0.8), (0.8, 0.5)]];

/// A long arrow pointing down.
pub(super) static ARROW_11: [PathSpec; 1] = [poly![(0.34, 1.0), (0.66, 1.0), (0.66, 0.35), (1.0, 0.35), (0.5, 0.0), (0.0, 0.35), (0.34, 0.35)]];

pub(super) static PIN_1: [PathSpec; 1] = [teardrop!(0.7)];
pub(super) static PIN_2: [PathSpec; 2] = [teardrop!(0.7), disc!(0.2, 0.42, 0.8, 0.9)];
/// A round head on a short stem.
pub(super) static PIN_3: [PathSpec; 2] = [disc!(0.05, 0.2, 0.95, 1.0), poly![(0.44, 0.0), (0.56, 0.0), (0.56, 0.2), (0.44, 0.2)]];

/// A square head on a stem.
pub(super) static PIN_4: [PathSpec; 2] =
    [poly![(0.05, 0.3), (0.95, 0.3), (0.95, 1.0), (0.05, 1.0)], poly![(0.44, 0.0), (0.56, 0.0), (0.56, 0.3), (0.44, 0.3)]];

/// A ring head on a stem.
pub(super) static PIN_5: [PathSpec; 3] =
    [disc!(0.05, 0.25, 0.95, 1.0), disc!(0.3, 0.46, 0.7, 0.79), poly![(0.44, 0.0), (0.56, 0.0), (0.56, 0.25), (0.44, 0.25)]];

/// A tall pin with a long stem.
pub(super) static PIN_6: [PathSpec; 2] = [disc!(0.05, 0.5, 0.95, 1.0), poly![(0.45, 0.0), (0.55, 0.0), (0.55, 0.5), (0.45, 0.5)]];

/// A small flag on a pole.
pub(super) static FLAG: [PathSpec; 2] =
    [poly![(0.1, 0.45), (1.0, 0.6), (1.0, 1.0), (0.1, 0.95)], poly![(0.0, 0.0), (0.1, 0.0), (0.1, 1.0), (0.0, 1.0)]];

/// A plus sign with square ends.
pub(super) static CROSS: [PathSpec; 1] = [poly![
    (0.33, 0.0),
    (0.67, 0.0),
    (0.67, 0.33),
    (1.0, 0.33),
    (1.0, 0.67),
    (0.67, 0.67),
    (0.67, 1.0),
    (0.33, 1.0),
    (0.33, 0.67),
    (0.0, 0.67),
    (0.0, 0.33),
    (0.33, 0.33),
]];

/// A tick with a thick stroke.
pub(super) static TICK: [PathSpec; 1] = [poly![(0.0, 0.45), (0.18, 0.6), (0.38, 0.4), (0.85, 1.0), (1.0, 0.86), (0.38, 0.05)]];

pub(super) static STAR_1: [PathSpec; 1] = [STAR_5];

pub(super) static STAR_2: [PathSpec; 2] = [
    STAR_5,
    poly![
        (0.5, 0.82),
        (0.582, 0.565),
        (0.83, 0.565),
        (0.63, 0.41),
        (0.705, 0.16),
        (0.5, 0.31),
        (0.295, 0.16),
        (0.37, 0.41),
        (0.17, 0.565),
        (0.418, 0.565),
    ],
];

/// A six-pointed star.
pub(super) static STAR_3: [PathSpec; 1] = [poly![
    (0.5, 1.0),
    (0.667, 0.75),
    (1.0, 0.75),
    (0.833, 0.5),
    (1.0, 0.25),
    (0.667, 0.25),
    (0.5, 0.0),
    (0.333, 0.25),
    (0.0, 0.25),
    (0.167, 0.5),
    (0.0, 0.75),
    (0.333, 0.75),
]];

/// A four-pointed star.
pub(super) static STAR_4: [PathSpec; 1] =
    [poly![(0.5, 1.0), (0.62, 0.62), (1.0, 0.5), (0.62, 0.38), (0.5, 0.0), (0.38, 0.38), (0.0, 0.5), (0.38, 0.62)]];

/// The label's member: nothing is drawn.
pub(super) static LABEL: [PathSpec; 0] = [];
