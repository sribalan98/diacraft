//! The figures of the Miscellaneous Flowchart Shapes, DiaCraft's own drawings from each master's M18 words, with the observed
//! connection points (M7), text blocks (M6) and handles (M8) where the words and an observed fact differ (the observed fact is drawn; the difference is listed in the family's notes).

use super::draw::{BOX, OVAL, bow, curve, line, on, open, poly, shown_when_false, solid, to};
use crate::stencil::{Flag, PathSpec, Seg, fh, fw, mix};

/// A wavy-bottomed sheet with the wave's middle `0.125` of the height up, in shares: the bottom of the document family here.
macro_rules! wave {
    ($mid:expr) => {
        solid(&[to(0.0, $mid), on(0.0, 1.0), on(1.0, 1.0), on(1.0, $mid), bow((0.5, $mid), (0.75, 0.0)), bow((0.0, $mid), (0.25, $mid * 2.0))])
    };
}

/// An upright cylinder whose ends are `$deep` of the height, with the near half of the top rim drawn.
macro_rules! cylinder {
    ($deep:expr) => {
        [
            solid(&[
                to(0.0, 1.0 - $deep),
                on(0.0, $deep),
                curve((1.0, $deep), (0.5, 0.0), 0.5, $deep),
                on(1.0, 1.0 - $deep),
                curve((0.0, 1.0 - $deep), (0.5, 1.0), 0.5, $deep),
            ]),
            open(&[to(0.0, 1.0 - $deep), curve((1.0, 1.0 - $deep), (0.5, 1.0 - 2.0 * $deep), 0.5, $deep)]),
        ]
    };
}

/// A film strip: a soft wave along its top and its bottom, mirrored.
macro_rules! strip {
    ($rise:expr) => {
        solid(&[
            to(0.0, 1.0),
            bow((0.5, 1.0 - $rise), (0.25, 1.0 - $rise / 2.0)),
            bow((1.0, 1.0), (0.75, 1.0 - $rise / 2.0)),
            on(1.0, 0.0),
            bow((0.5, $rise), (0.75, $rise / 2.0)),
            bow((0.0, 0.0), (0.25, $rise / 2.0)),
            on(0.0, 1.0),
        ])
    };
}

/// Three dots along a line of no height: each a circle of a twentieth of an inch, spaced by the handle (the circles' places are rewritten to read it).
/// One dot of the ellipsis, a six-sided spot a fiftieth of the line wide about the share `$c` of it. The line has no height, so the dot's height is a share of its width too.
macro_rules! spot {
    ($c:literal) => {
        solid(&[
            Seg::Move(mix($c - 0.01, 0.0), mix(0.0, 0.5)),
            Seg::Line(mix($c - 0.005, 0.0), mix(0.0087, 0.5)),
            Seg::Line(mix($c + 0.005, 0.0), mix(0.0087, 0.5)),
            Seg::Line(mix($c + 0.01, 0.0), mix(0.0, 0.5)),
            Seg::Line(mix($c + 0.005, 0.0), mix(-0.0087, 0.5)),
            Seg::Line(mix($c - 0.005, 0.0), mix(-0.0087, 0.5)),
            Seg::Line(mix($c - 0.01, 0.0), mix(0.0, 0.5)),
        ])
    };
}

/// A path that takes the fill and draws no line: the paper behind a figure that is open at a side.
const PAPER: PathSpec =
    PathSpec { fill: true, segs: &[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0)], no_show: Flag::Off, no_line: Flag::On };

/// The radius of a rounded process's corner: a fifth of the height, as an x or a y.
const R: f64 = 0.2;

pub(super) static ROUNDED_PROCESS: [PathSpec; 1] = [solid(&[
    Seg::Move(fh(R), fh(0.0)),
    Seg::Line(mix(1.0, -R), fh(0.0)),
    Seg::Arc { to: (fw(1.0), fh(R)), via: (mix(1.0, -R * 0.292_893), fh(R * 0.292_893)) },
    Seg::Line(fw(1.0), fh(1.0 - R)),
    Seg::Arc { to: (mix(1.0, -R), fh(1.0)), via: (mix(1.0, -R * 0.292_893), fh(1.0 - R * 0.292_893)) },
    Seg::Line(fh(R), fh(1.0)),
    Seg::Arc { to: (fw(0.0), fh(1.0 - R)), via: (fh(R * 0.292_893), fh(1.0 - R * 0.292_893)) },
    Seg::Line(fw(0.0), fh(R)),
    Seg::Arc { to: (fh(R), fh(0.0)), via: (fh(R * 0.292_893), fh(R * 0.292_893)) },
])];

pub(super) static PROCESS_CIRCLE: [PathSpec; 1] = [OVAL];

/// A rectangle with a folded corner tag at the bottom right; `User.Untagged` 1 hides the tag.
pub(super) static TAGGED_PROCESS: [PathSpec; 2] =
    [BOX, shown_when_false("User.Untagged", true, &[to(0.82, 0.0), on(1.0, 0.27), on(0.82, 0.27), on(0.82, 0.0)])];

/// A rectangle with a second rectangle inside it; the handle moves the gap (the two inner corners are rewritten to read it).
pub(super) static BORDERED_RECTANGLE: [PathSpec; 2] = [BOX, line![(0.11, 0.15), (0.89, 0.15), (0.89, 0.85), (0.11, 0.85), (0.11, 0.15)]];

/// A rectangle with its right side left out.
pub(super) static OPEN_RECTANGLE: [PathSpec; 2] = [PAPER, line![(1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0)]];

/// A rectangle with a level line close inside the top and the bottom, which the handle moves.
pub(super) static CREATE_REQUEST: [PathSpec; 2] = [BOX, open(&[to(0.0, 0.15), on(1.0, 0.15), to(0.0, 0.85), on(1.0, 0.85)])];

/// A rectangle with its ends drawn as outward points and an upright line inside each; `User.VarType` 1 marks it N-type (a bar inside each end) and 2 X-type (a cross).
pub(super) static VARIABLE_START: [PathSpec; 4] = [
    poly![(0.12, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.12, 1.0), (0.0, 0.5)],
    open(&[to(0.12, 0.0), on(0.12, 1.0), to(0.88, 0.0), on(0.88, 1.0)]),
    shown_when_false("User.VarType<>1", false, &[to(0.045, 0.5), on(0.09, 0.5), to(0.91, 0.5), on(0.955, 0.5)]),
    shown_when_false(
        "User.VarType<>2",
        false,
        &[to(0.05, 0.42), on(0.1, 0.58), to(0.05, 0.58), on(0.1, 0.42), to(0.9, 0.42), on(0.95, 0.58), to(0.9, 0.58), on(0.95, 0.42)],
    ),
];

/// A rectangle with an upright line inside each end; the menu's choice marks the space between line and end.
pub(super) static VARIABLE_PROCEDURE: [PathSpec; 4] = [
    BOX,
    open(&[to(0.12, 0.0), on(0.12, 1.0), to(0.88, 0.0), on(0.88, 1.0)]),
    shown_when_false("User.VarType<>1", false, &[to(0.03, 0.5), on(0.09, 0.5), to(0.91, 0.5), on(0.97, 0.5)]),
    shown_when_false(
        "User.VarType<>2",
        false,
        &[to(0.035, 0.42), on(0.085, 0.58), to(0.035, 0.58), on(0.085, 0.42), to(0.915, 0.42), on(0.965, 0.58), to(0.915, 0.58), on(0.965, 0.42)],
    ),
];

/// A sheet with a short arrow pointing out.
pub(super) static OUTPUT: [PathSpec; 2] = [wave!(0.125), open(&[to(0.35, 0.55), on(0.72, 0.55), to(0.58, 0.69), on(0.72, 0.55), on(0.58, 0.41)])];

/// A wavy-bottomed sheet with a folded tag at the top right.
pub(super) static TAGGED_DOCUMENT: [PathSpec; 2] =
    [wave!(0.125), shown_when_false("User.Untagged", true, &[to(0.8, 1.0), on(1.0, 0.74), on(0.8, 0.74), on(0.8, 1.0)])];

/// A wavy-bottomed sheet with an upright line near the left end, which the handle moves (its text block starts there).
pub(super) static LINED_DOCUMENT: [PathSpec; 2] = [wave!(0.104), open(&[to(0.125, 0.104), on(0.125, 1.0)])];

/// A document with a second sheet offset behind it and an arrow between them.
pub(super) static DUPLICATING: [PathSpec; 3] = [
    solid(&[to(0.1, 0.832), on(0.1, 1.0), on(1.0, 1.0), on(1.0, 0.34), on(0.9, 0.34), on(0.9, 0.832), on(0.1, 0.832)]),
    solid(&[to(0.0, 0.174), on(0.0, 0.832), on(0.9, 0.832), on(0.9, 0.174), bow((0.45, 0.174), (0.675, 0.05)), bow((0.0, 0.174), (0.225, 0.298))]),
    open(&[to(0.3, 0.52), on(0.62, 0.52), to(0.5, 0.64), on(0.62, 0.52), on(0.5, 0.4)]),
];

/// Two long level lines and a short upright line that ends the label's part, open at both ends.
pub(super) static DATA_STORE: [PathSpec; 2] = [PAPER, open(&[to(0.0, 1.0), on(1.0, 1.0), to(0.0, 0.0), on(1.0, 0.0), to(0.35, 0.0), on(0.35, 1.0)])];

/// A rectangle open at its right end, with an upright line near its left end.
pub(super) static DATA_STORE_3: [PathSpec; 2] =
    [PAPER, open(&[to(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0), on(1.0, 0.0), to(0.12, 0.0), on(0.12, 1.0)])];

pub(super) static DATABASE: [PathSpec; 2] = cylinder!(0.14);

pub(super) static DRUM_STORAGE: [PathSpec; 2] = cylinder!(0.2);

/// A triangle pointing down with a level line near its point.
pub(super) static OFF_LINE_STORAGE: [PathSpec; 2] = [poly![(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)], line![(0.13, 0.26), (0.87, 0.26)]];

/// Three cards stacked with a small step, each with its top-left corner cut off.
pub(super) static DECK_OF_CARDS: [PathSpec; 3] = [
    poly![(0.12, 0.92), (0.2, 1.0), (1.0, 1.0), (1.0, 0.16), (0.12, 0.16)],
    poly![(0.06, 0.82), (0.14, 0.9), (0.94, 0.9), (0.94, 0.08), (0.06, 0.08)],
    poly![(0.0, 0.7), (0.1, 0.82), (0.88, 0.82), (0.88, 0.0), (0.0, 0.0)],
];

/// A card in front of a second card set back up and to the right; the points sit on the front card.
pub(super) static FILE_OF_CARDS: [PathSpec; 2] = [
    poly![(0.077, 0.857), (0.2, 1.0), (1.0, 1.0), (1.0, 0.143), (0.923, 0.143), (0.923, 0.857)],
    poly![(0.0, 0.7), (0.12, 0.857), (0.923, 0.857), (0.923, 0.0), (0.0, 0.0)],
];

/// A strip whose top and bottom edges are gentle waves that run the same way.
pub(super) static TRANSMITTAL_TAPE: [PathSpec; 1] = [solid(&[
    to(0.0, 0.9),
    bow((0.5, 0.9), (0.25, 0.8)),
    bow((1.0, 0.9), (0.75, 1.0)),
    on(1.0, 0.1),
    bow((0.5, 0.1), (0.75, 0.2)),
    bow((0.0, 0.1), (0.25, 0.0)),
    on(0.0, 0.9),
])];

pub(super) static MICROFORM: [PathSpec; 1] = [strip!(0.075)];

pub(super) static MICROFORM_RECORDING: [PathSpec; 2] = [strip!(0.141), poly![(0.06, 0.32), (0.06, 0.68), (0.27, 0.5)]];

pub(super) static MICROFORM_PROCESSING: [PathSpec; 2] = [strip!(0.25), line![(0.28, 0.35), (0.72, 0.35), (0.72, 0.65), (0.28, 0.65), (0.28, 0.35)]];

/// A box with a heavier line along its bottom and its right side.
pub(super) static EXTERNAL_ENTITY_1: [PathSpec; 2] =
    [BOX, open(&[to(0.02, 0.025), on(0.975, 0.025), on(0.975, 0.975), to(0.04, 0.048), on(0.953, 0.048), on(0.953, 0.955)])];

/// A box with a second outline a little inside the first.
pub(super) static EXTERNAL_ENTITY_2: [PathSpec; 2] = [BOX, line![(0.05, 0.065), (0.95, 0.065), (0.95, 0.935), (0.05, 0.935), (0.05, 0.065)]];

/// Two triangles that meet at their points in the middle.
pub(super) static COLLATE: [PathSpec; 1] = [poly![(0.0, 1.0), (1.0, 1.0), (0.5, 0.5), (1.0, 0.0), (0.0, 0.0), (0.5, 0.5)]];

pub(super) static EXTRACT: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]];

pub(super) static MERGE: [PathSpec; 1] = [poly![(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)]];

/// A diamond with a level line through its middle.
pub(super) static SORT: [PathSpec; 2] = [poly![(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)], line![(0.0, 0.5), (1.0, 0.5)]];

/// A box with a flat left side and a half-round right side.
pub(super) static DELAY: [PathSpec; 1] = [solid(&[
    to(0.0, 0.0),
    Seg::Line(mix(1.0, -0.5), fh(0.0)),
    Seg::Arc { to: (mix(1.0, -0.5), fh(1.0)), via: (fw(1.0), fh(0.5)) },
    on(0.0, 1.0),
    on(0.0, 0.0),
])];

/// A small arrow pointing left.
pub(super) static FEEDBACK: [PathSpec; 1] = [poly![(0.0, 0.5), (0.38, 1.0), (0.38, 0.65), (1.0, 0.65), (1.0, 0.35), (0.38, 0.35), (0.38, 0.0)]];

pub(super) static CHECK: [PathSpec; 2] = [BOX, line![(0.2, 0.52), (0.4, 0.28), (0.8, 0.75)]];

pub(super) static CHECK_2: [PathSpec; 2] = [OVAL, line![(0.25, 0.52), (0.42, 0.32), (0.75, 0.7)]];

/// A circle with a diagonal cross.
pub(super) static SUMMING_JUNCTION: [PathSpec; 2] =
    [OVAL, open(&[to(0.146_446_6, 0.146_446_6), on(0.853_553_4, 0.853_553_4), to(0.146_446_6, 0.853_553_4), on(0.853_553_4, 0.146_446_6)])];

/// A circle with an upright cross.
pub(super) static OR: [PathSpec; 2] = [OVAL, open(&[to(0.5, 0.0), on(0.5, 1.0), to(0.0, 0.5), on(1.0, 0.5)])];

/// The AND symbol: a straight back on the left, a half-round right side.
pub(super) static AND_GATE: [PathSpec; 1] =
    [solid(&[to(0.0, 0.0), on(0.5, 0.0), curve((0.5, 1.0), (1.0, 0.5), 0.5, 0.5), on(0.0, 1.0), on(0.0, 0.0)])];

/// The OR symbol: a curved back, flat top and bottom as far as `0.438` of the width, and a point at the right.
pub(super) static OR_GATE: [PathSpec; 1] = [solid(&[
    to(0.0, 1.0),
    on(0.438, 1.0),
    bow((1.0, 0.5), (0.8, 0.85)),
    bow((0.438, 0.0), (0.8, 0.15)),
    on(0.0, 0.0),
    curve((0.0, 1.0), (0.083, 0.5), 0.083, 0.5),
])];

/// The OR symbol with a second curved line behind its back.
pub(super) static XOR: [PathSpec; 2] = [
    solid(&[
        to(0.1, 1.0),
        on(0.52, 1.0),
        bow((1.0, 0.5), (0.82, 0.85)),
        bow((0.52, 0.0), (0.82, 0.15)),
        on(0.1, 0.0),
        curve((0.1, 1.0), (0.18, 0.5), 0.08, 0.5),
    ]),
    open(&[to(0.0, 1.0), curve((0.0, 0.0), (0.07, 0.5), 0.07, 0.5)]),
];

/// The XOR symbol turned so that its point is up, its inputs at `0.24` and `0.75` of the width along the bottom (the observed points).
pub(super) static VERTICAL_XOR: [PathSpec; 2] = [
    solid(&[
        to(0.0, 0.1),
        on(0.0, 0.52),
        bow((0.5, 1.0), (0.15, 0.82)),
        bow((1.0, 0.52), (0.85, 0.82)),
        on(1.0, 0.1),
        curve((0.0, 0.1), (0.5, 0.18), 0.5, 0.08),
    ]),
    open(&[to(0.0, 0.0), curve((1.0, 0.0), (0.5, 0.07), 0.5, 0.07)]),
];

/// The AND symbol turned so that its point is up, with a small P inside and its inputs along the bottom (the observed points).
pub(super) static VERTICAL_P_AND: [PathSpec; 2] = [
    solid(&[to(0.0, 0.088), on(0.0, 0.412), curve((1.0, 0.412), (0.5, 1.0), 0.5, 0.588), on(1.0, 0.088), on(0.0, 0.088)]),
    open(&[to(0.42, 0.28), on(0.42, 0.62), on(0.56, 0.62), bow((0.56, 0.46), (0.66, 0.54)), on(0.42, 0.46)]),
];

/// A box with a notch pointing in at its right end.
pub(super) static MESSAGE_FROM_USER: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.9, 0.5), (1.0, 1.0), (0.0, 1.0)]];

/// A box whose right end is a point.
pub(super) static MESSAGE_TO_USER: [PathSpec; 1] = [poly![(0.0, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.0, 1.0)]];

/// [`MESSAGE_FROM_USER`] with a line near the left end, which the handle moves.
pub(super) static PRIMITIVE_FROM_CALL_CONTROL: [PathSpec; 2] =
    [poly![(0.0, 0.0), (1.0, 0.0), (0.9, 0.5), (1.0, 1.0), (0.0, 1.0)], line![(0.12, 0.0), (0.12, 1.0)]];

/// [`MESSAGE_TO_USER`] with a line before the point, which the handle moves.
pub(super) static PRIMITIVE_TO_CALL_CONTROL: [PathSpec; 2] =
    [poly![(0.0, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.0, 1.0)], line![(0.875, 0.0), (0.875, 1.0)]];

// ---- the annotated lines: 1-D, drawn along the middle of their height, the mark at the handle's place ----------------------------------------

/// A line with a small diamond part way along.
pub(super) static REFINEMENT: [PathSpec; 2] = [line![(0.0, 0.5), (1.0, 0.5)], poly![(0.52, 0.5), (0.56, 1.0), (0.6, 0.5), (0.56, 0.0)]];

/// A line with a mark that turns back.
pub(super) static BRANCH_RETURN: [PathSpec; 2] =
    [line![(0.0, 0.5), (1.0, 0.5)], open(&[to(0.37, 0.5), bow((0.43, 0.5), (0.4, 1.0)), to(0.41, 0.72), on(0.43, 0.5), on(0.456, 0.7)])];

/// A line with a bar across it.
pub(super) static BRANCH_NO_RETURN: [PathSpec; 2] =
    [line![(0.0, 0.5), (1.0, 0.5)], open(&[to(0.4, 0.05), on(0.4, 0.95), to(0.42, 0.05), on(0.42, 0.95)])];

/// A line with a small zigzag on it.
pub(super) static INTERRUPT: [PathSpec; 2] = [line![(0.0, 0.5), (1.0, 0.5)], line![(0.36, 0.5), (0.39, 1.0), (0.41, 0.0), (0.44, 0.5)]];

/// A line with a small square on it.
pub(super) static EXTERNAL_CONTROL: [PathSpec; 2] = [line![(0.0, 0.5), (1.0, 0.5)], poly![(0.37, 0.2), (0.43, 0.2), (0.43, 0.8), (0.37, 0.8)]];

pub(super) static ELLIPSIS: [PathSpec; 3] = [spot!(0.2), spot!(0.5), spot!(0.8)];

/// A line that the middle handle bends into one smooth curve (the middle point is rewritten to read it).
pub(super) static LINE_CURVE: [PathSpec; 1] = [open(&[to(0.0, 0.0), bow((1.0, 0.0), (0.625, 0.0))])];
