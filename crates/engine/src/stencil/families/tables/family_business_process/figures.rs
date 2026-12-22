//! The outlines of the Business Process masters of one piece, DiaCraft's own drawings from each master's look words (M18): plain polygons, arcs and
//! strokes in shares of the box, so that a resize moves every vertex. Where a master's menu changes its look (an off-page reference's four forms, a tag, shading, a hollow mark, a rating's
//! kind), the paths of each form are there and the `User` or Shape Data cell the menu writes hides the others (`NoShow`). Nothing is traced or measured from another application's drawing.
#![allow(clippy::approx_constant, reason = "a share of a box written to three places is data, not a mathematical constant")]

mod paths;

use crate::stencil::{Flag, PathSpec, Seg, fh, fw, mix};
use paths::{arc, on, open, paper, solid, to, unless};

/// A closed polygon through shares of the box.
macro_rules! poly {
    ($(($x:expr, $y:expr)),+ $(,)?) => {
        poly!(@first [$(($x, $y)),+])
    };
    (@first [($x0:expr, $y0:expr) $(, ($x:expr, $y:expr))*]) => {
        solid(&[to($x0, $y0), $(on($x, $y),)* on($x0, $y0)])
    };
}

/// An open stroke through shares of the box.
macro_rules! stroke {
    (($x0:expr, $y0:expr) $(, ($x:expr, $y:expr))+ $(,)?) => {
        open(&[to($x0, $y0), $(on($x, $y),)+])
    };
}

/// An ellipse round `(cx, cy)` with semi-axes `rx` and `ry`, in shares of the box, as two half arcs: a closed path.
macro_rules! oval {
    ($cx:expr, $cy:expr, $rx:expr, $ry:expr, $fill:expr) => {
        PathSpec {
            fill: $fill,
            segs: &[to($cx - $rx, $cy), arc(($cx + $rx, $cy), ($cx, $cy + $ry), $rx, $ry), arc(($cx - $rx, $cy), ($cx, $cy - $ry), $rx, $ry)],
            no_show: Flag::Off,
            no_line: Flag::Off,
        }
    };
}

/// The whole box.
const BOX: PathSpec = poly![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
/// The ellipse of the whole box.
const OVAL: PathSpec = solid(&[Seg::Ellipse]);

pub(super) static RECTANGLE: [PathSpec; 1] = [BOX];
pub(super) static ELLIPSE: [PathSpec; 1] = [OVAL];
pub(super) static DIAMOND: [PathSpec; 1] = [poly![(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]];
pub(super) static TRIANGLE_UP: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]];
pub(super) static TRIANGLE_DOWN: [PathSpec; 1] = [poly![(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)]];
pub(super) static PARALLELOGRAM: [PathSpec; 1] = [poly![(0.0, 0.0), (0.8, 0.0), (1.0, 1.0), (0.2, 1.0)]];
/// A flat hexagon with pointed left and right ends (an event).
pub(super) static HEXAGON: [PathSpec; 1] = [poly![(0.0, 0.5), (0.15, 0.0), (0.85, 0.0), (1.0, 0.5), (0.85, 1.0), (0.15, 1.0)]];
/// An upright hexagon.
pub(super) static UPRIGHT_HEXAGON: [PathSpec; 1] = [poly![(0.5, 1.0), (1.0, 0.75), (1.0, 0.25), (0.5, 0.0), (0.0, 0.25), (0.0, 0.75)]];

/// A pill: a rectangle whose short ends are half circles of the height.
pub(super) static PILL: [PathSpec; 1] = [solid(&[
    Seg::Move(fh(0.5), fh(0.0)),
    Seg::Line(mix(1.0, -0.5), fh(0.0)),
    Seg::Half { to: (mix(1.0, -0.5), fh(1.0)), via: (fw(1.0), fh(0.5)), rx: fh(0.5), ry: fh(0.5) },
    Seg::Line(fh(0.5), fh(1.0)),
    Seg::Half { to: (fh(0.5), fh(0.0)), via: (fw(0.0), fh(0.5)), rx: fh(0.5), ry: fh(0.5) },
])];

/// A rectangle with well rounded corners: a radius of a quarter of the height.
pub(super) static ROUNDED: [PathSpec; 1] = [solid(&ROUNDED_SEGS)];

/// The corner radius of [`ROUNDED`] as a share of the height, and the inset of the point an arc passes.
const R: f64 = 0.25;
const K: f64 = R * 0.292_893;

const ROUNDED_SEGS: [Seg; 9] = [
    Seg::Move(fh(R), fh(0.0)),
    Seg::Line(mix(1.0, -R), fh(0.0)),
    Seg::Arc { to: (fw(1.0), fh(R)), via: (mix(1.0, -K), fh(K)) },
    Seg::Line(fw(1.0), fh(1.0 - R)),
    Seg::Arc { to: (mix(1.0, -R), fh(1.0)), via: (mix(1.0, -K), fh(1.0 - K)) },
    Seg::Line(fh(R), fh(1.0)),
    Seg::Arc { to: (fw(0.0), fh(1.0 - R)), via: (fh(K), fh(1.0 - K)) },
    Seg::Line(fw(0.0), fh(R)),
    Seg::Arc { to: (fh(R), fh(0.0)), via: (fh(K), fh(K)) },
];

/// A page with a wavy foot.
const DOCUMENT: PathSpec = solid(&[
    to(0.0, 0.12),
    on(0.0, 1.0),
    on(1.0, 1.0),
    on(1.0, 0.12),
    Seg::RelativeCubic { first: (0.75, -0.12), second: (0.25, 0.32), end: (0.0, 0.12) },
    on(0.0, 0.12),
]);

pub(super) static PAGE: [PathSpec; 1] = [DOCUMENT];

/// The tag of a tagged step, folded into the top-right corner; `User.Untagged` hides it.
const TAG: PathSpec = unless("User.Untagged", true, &[to(0.8, 1.0), on(1.0, 1.0), on(1.0, 0.7), on(0.8, 1.0)]);
pub(super) static TAGGED_PROCESS: [PathSpec; 2] = [BOX, TAG];
pub(super) static TAGGED_DOCUMENT: [PathSpec; 2] = [DOCUMENT, TAG];

/// A rectangle with a band along its left side: a rule (the finisher's, on the handle), and for `User.Shading` 2 or 3 a grey or a black band, drawn as hatching.
pub(super) static LINED_SHADED: [PathSpec; 3] = [
    BOX,
    unless("User.Shading<>2", false, &[to(0.03, 0.0), on(0.03, 1.0), to(0.065, 0.0), on(0.065, 1.0), to(0.1, 0.0), on(0.1, 1.0)]),
    unless("User.Shading<>3", true, &[to(0.0, 0.0), on(0.125, 0.0), on(0.125, 1.0), on(0.0, 1.0), on(0.0, 0.0)]),
];

/// Three offset copies of a step's rectangle, toward the top right: the back two as strokes, the front one filled.
pub(super) static MULTI_PROCESS: [PathSpec; 3] = [
    stroke![(0.16, 0.84), (0.16, 1.0), (1.0, 1.0), (1.0, 0.24), (0.92, 0.24)],
    stroke![(0.08, 0.76), (0.08, 0.92), (0.92, 0.92), (0.92, 0.16), (0.84, 0.16)],
    poly![(0.0, 0.0), (0.84, 0.0), (0.84, 0.76), (0.0, 0.76)],
];

/// Three offset wavy-footed pages, toward the top right.
pub(super) static MULTI_DOCUMENT: [PathSpec; 3] = [
    stroke![(0.16, 0.84), (0.16, 1.0), (1.0, 1.0), (1.0, 0.3), (0.92, 0.3)],
    stroke![(0.08, 0.76), (0.08, 0.92), (0.92, 0.92), (0.92, 0.22), (0.84, 0.22)],
    solid(&[
        to(0.0, 0.1),
        on(0.0, 0.76),
        on(0.84, 0.76),
        on(0.84, 0.1),
        Seg::RelativeCubic { first: (0.75, -0.12), second: (0.25, 0.32), end: (0.0, 0.12) },
        on(0.0, 0.1),
    ]),
];

/// A box whose top edge slopes up from left to right.
pub(super) static MANUAL_INPUT: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.62)]];
/// A trapezoid wider at the top.
pub(super) static MANUAL_OPERATION: [PathSpec; 1] = [poly![(0.0, 1.0), (1.0, 1.0), (0.8, 0.0), (0.2, 0.0)]];

/// The display symbol: a flat left point, straight top and bottom and a rounded right end.
pub(super) static DISPLAY: [PathSpec; 1] =
    [solid(&[to(0.0, 0.5), on(0.2, 1.0), on(0.8, 1.0), arc((0.8, 0.0), (1.0, 0.5), 0.2, 0.5), on(0.2, 0.0), on(0.0, 0.5)])];

/// A zig-zag arrow pointing right.
pub(super) static ZIGZAG_ARROW: [PathSpec; 1] = [poly![
    (0.0, 0.3),
    (0.45, 0.3),
    (0.35, 0.55),
    (0.75, 0.55),
    (0.75, 0.75),
    (1.0, 0.45),
    (0.75, 0.15),
    (0.75, 0.35),
    (0.55, 0.35),
    (0.65, 0.1),
    (0.0, 0.1)
]];

/// An upright cylinder: the body and the front edge of its top.
pub(super) static CYLINDER: [PathSpec; 2] = [
    solid(&[to(0.0, 0.85), on(0.0, 0.15), arc((1.0, 0.15), (0.5, 0.0), 0.5, 0.15), on(1.0, 0.85), arc((0.0, 0.85), (0.5, 1.0), 0.5, 0.15)]),
    open(&[to(0.0, 0.85), arc((1.0, 0.85), (0.5, 0.7), 0.5, 0.15)]),
];

/// A cylinder lying on its side, its round end at the right.
pub(super) static DRUM: [PathSpec; 2] = [
    solid(&[to(0.12, 0.0), on(0.88, 0.0), arc((0.88, 1.0), (1.0, 0.5), 0.12, 0.5), on(0.12, 1.0), arc((0.12, 0.0), (0.0, 0.5), 0.12, 0.5)]),
    open(&[to(0.12, 0.0), arc((0.12, 1.0), (0.24, 0.5), 0.12, 0.5)]),
];

/// A circle with a short straight tail leaving its bottom toward the right.
pub(super) static TAPE: [PathSpec; 2] = [OVAL, stroke![(0.5, 0.0), (1.0, 0.0)]];

/// A diskette: a square with one cut corner and a label area across its top.
pub(super) static DISKETTE: [PathSpec; 2] =
    [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.85), (0.85, 1.0), (0.0, 1.0)], stroke![(0.15, 1.0), (0.15, 0.62), (0.8, 0.62), (0.8, 0.95)]];

/// A diskette with a small shutter at its bottom edge.
pub(super) static DISKETTE_SHUTTER: [PathSpec; 2] =
    [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.85), (0.85, 1.0), (0.0, 1.0)], stroke![(0.3, 0.0), (0.3, 0.3), (0.7, 0.3), (0.7, 0.0)]];

const TICK: PathSpec = stroke![(0.22, 0.52), (0.42, 0.3), (0.78, 0.74)];
const BARS: PathSpec = open(&[to(0.28, 0.4), on(0.72, 0.4), to(0.28, 0.6), on(0.72, 0.6)]);
pub(super) static CHECK_CIRCLE: [PathSpec; 2] = [OVAL, TICK];
pub(super) static CHECK_SQUARE: [PathSpec; 2] = [BOX, TICK];
pub(super) static COMPARE_CIRCLE: [PathSpec; 2] = [OVAL, BARS];
pub(super) static COMPARE_SQUARE: [PathSpec; 2] = [BOX, BARS];

/// An off-page reference: a pentagon pointing down (`User.ShapeAppearance` 1, outgoing), pointing up into the flow (2, incoming), a circle (3) or an arrow (4).
pub(super) static OFF_PAGE: [PathSpec; 4] = [
    unless("User.ShapeAppearance<>1", true, &[to(0.0, 1.0), on(1.0, 1.0), on(1.0, 0.35), on(0.5, 0.0), on(0.0, 0.35), on(0.0, 1.0)]),
    unless("User.ShapeAppearance<>2", true, &[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 0.65), on(0.5, 1.0), on(0.0, 0.65), on(0.0, 0.0)]),
    unless("User.ShapeAppearance<>3", true, &[Seg::Ellipse]),
    unless(
        "User.ShapeAppearance<>4",
        true,
        &[to(0.0, 0.3), on(0.6, 0.3), on(0.6, 0.0), on(1.0, 0.5), on(0.6, 1.0), on(0.6, 0.7), on(0.0, 0.7), on(0.0, 0.3)],
    ),
];

/// A title block: a box ruled into a title row and a row of fields.
pub(super) static TITLE_BLOCK: [PathSpec; 2] =
    [BOX, open(&[to(0.0, 0.5), on(1.0, 0.5), to(0.25, 0.0), on(0.25, 0.5), to(0.5, 0.0), on(0.5, 0.5), to(0.75, 0.0), on(0.75, 0.5)])];

/// A note: a box with a heading rule.
pub(super) static NOTE_BLOCK: [PathSpec; 2] = [BOX, stroke![(0.0, 0.88), (1.0, 0.88)]];

/// A fish's open outline: a forked tail on the left and a body that comes to a point at the head on the right, drawn as straight runs so that it keeps inside its box.
pub(super) static FISH: [PathSpec; 2] = [
    stroke![(0.0, 0.95), (0.12, 0.5), (0.0, 0.05)],
    stroke![
        (0.12, 0.5),
        (0.193, 0.66),
        (0.267, 0.762),
        (0.34, 0.839),
        (0.413, 0.895),
        (0.487, 0.929),
        (0.56, 0.94),
        (0.633, 0.929),
        (0.707, 0.895),
        (0.78, 0.839),
        (0.853, 0.762),
        (0.927, 0.66),
        (1.0, 0.5),
        (0.927, 0.34),
        (0.853, 0.238),
        (0.78, 0.161),
        (0.707, 0.105),
        (0.633, 0.071),
        (0.56, 0.06),
        (0.487, 0.071),
        (0.413, 0.105),
        (0.34, 0.161),
        (0.267, 0.238),
        (0.193, 0.34),
        (0.12, 0.5),
    ],
];

// EPC.
/// A small event behind a small function, offset: the chain goes on elsewhere.
pub(super) static PROCESS_PATH: [PathSpec; 2] = [
    poly![(0.0, 0.62), (0.1, 0.32), (0.55, 0.32), (0.65, 0.62), (0.55, 0.92), (0.1, 0.92)],
    poly![(0.35, 0.0), (1.0, 0.0), (1.0, 0.62), (0.35, 0.62)],
];

/// An ellipse with a short upright rule near its left end.
pub(super) static ORG_UNIT: [PathSpec; 2] = [OVAL, stroke![(0.14, 0.18), (0.14, 0.82)]];
pub(super) static CHEVRON: [PathSpec; 1] = [poly![(0.0, 0.0), (0.85, 0.0), (1.0, 0.5), (0.85, 1.0), (0.0, 1.0), (0.15, 0.5)]];
/// A chevron whose notch reaches the connection point at an eighth of the width.
pub(super) static NOTCHED_CHEVRON: [PathSpec; 1] = [poly![(0.0, 0.0), (0.85, 0.0), (1.0, 0.5), (0.85, 1.0), (0.0, 1.0), (0.125, 0.5)]];

/// A rectangle with two small tabs on its left side.
pub(super) static COMPONENT: [PathSpec; 3] = [
    poly![(0.1, 0.0), (1.0, 0.0), (1.0, 1.0), (0.1, 1.0)],
    poly![(0.0, 0.6), (0.2, 0.6), (0.2, 0.75), (0.0, 0.75)],
    poly![(0.0, 0.25), (0.2, 0.25), (0.2, 0.4), (0.0, 0.4)],
];

/// A rectangle with a band across its top.
pub(super) static BANDED: [PathSpec; 2] = [BOX, stroke![(0.0, 0.8), (1.0, 0.8)]];

// Fault tree.
pub(super) static AND_GATE: [PathSpec; 1] = [solid(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 0.5), arc((0.0, 0.5), (0.5, 1.0), 0.5, 0.5), on(0.0, 0.0)])];

pub(super) static PRIORITY_AND_GATE: [PathSpec; 2] =
    [solid(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 0.5), arc((0.0, 0.5), (0.5, 1.0), 0.5, 0.5), on(0.0, 0.0)]), stroke![(0.0, 0.2), (1.0, 0.2)]];

const OR_BODY: PathSpec =
    solid(&[to(0.0, 0.0), arc((0.5, 1.0), (0.12, 0.62), 0.9, 1.1), arc((1.0, 0.0), (0.88, 0.62), 0.9, 1.1), arc((0.0, 0.0), (0.5, 0.16), 0.7, 0.4)]);

pub(super) static OR_GATE: [PathSpec; 1] = [OR_BODY];

pub(super) static XOR_GATE: [PathSpec; 2] = [
    solid(&[to(0.0, 0.1), arc((0.5, 1.0), (0.12, 0.68), 0.9, 1.1), arc((1.0, 0.1), (0.88, 0.68), 0.9, 1.1), arc((0.0, 0.1), (0.5, 0.25), 0.7, 0.4)]),
    open(&[to(0.0, 0.0), arc((1.0, 0.0), (0.5, 0.15), 0.7, 0.4)]),
];

/// A house: a square under a pointed roof.
pub(super) static HOUSE: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.62), (0.5, 1.0), (0.0, 0.62)]];

// Process improvement.
/// The stored-data figure: straight top and bottom, the left end bowed outward and the right end bowed inward.
pub(super) static EXTERNAL_DATA: [PathSpec; 1] =
    [solid(&[to(0.075, 1.0), on(1.0, 1.0), arc((1.0, 0.0), (0.925, 0.5), 0.075, 0.5), on(0.075, 0.0), arc((0.075, 1.0), (0.0, 0.5), 0.075, 0.5)])];

/// A rectangle whose top edge dips in a shallow V at its middle.
pub(super) static DIPPED: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 0.8), (0.0, 1.0)]];
/// A box whose left and right sides bow inward at half height.
pub(super) static PINCHED: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.88, 0.5), (1.0, 1.0), (0.0, 1.0), (0.12, 0.5)]];

/// A rectangle with its top-right corner cut off at 45 degrees: the cut is three tenths of the height both ways.
pub(super) static CUT_CORNER: [PathSpec; 1] =
    [solid(&[to(0.0, 0.0), on(1.0, 0.0), Seg::Line(fw(1.0), fh(0.7)), Seg::Line(mix(1.0, -0.3), fh(1.0)), on(0.0, 1.0), on(0.0, 0.0)])];

// House of Quality cell marks.
/// A rating: a filled circle, a ring or a triangle as Shape Data `Type` says.
pub(super) static RATINGS: [PathSpec; 4] = [
    unless(
        "NOT(STRSAME(Prop.Type,\"Circle\"))",
        true,
        &[to(0.15, 0.5), arc((0.85, 0.5), (0.5, 0.85), 0.35, 0.35), arc((0.15, 0.5), (0.5, 0.15), 0.35, 0.35)],
    ),
    unless(
        "NOT(STRSAME(Prop.Type,\"Donut\"))",
        false,
        &[to(0.15, 0.5), arc((0.85, 0.5), (0.5, 0.85), 0.35, 0.35), arc((0.15, 0.5), (0.5, 0.15), 0.35, 0.35)],
    ),
    unless(
        "NOT(STRSAME(Prop.Type,\"Donut\"))",
        false,
        &[to(0.32, 0.5), arc((0.68, 0.5), (0.5, 0.68), 0.18, 0.18), arc((0.32, 0.5), (0.5, 0.32), 0.18, 0.18)],
    ),
    unless("NOT(STRSAME(Prop.Type,\"Triangle\"))", false, &[to(0.15, 0.2), on(0.85, 0.2), on(0.5, 0.85), on(0.15, 0.2)]),
];

/// A value's box, its background as Shape Data `Background` says (the dress's fill reads it).
pub(super) static VALUE: [PathSpec; 1] = [BOX];

/// A correlation: a double plus, a plus, a minus or a double minus as Shape Data `Type` says.
pub(super) static CORRELATIONS: [PathSpec; 4] = [
    unless(
        "NOT(STRSAME(Prop.Type,\"Strong positive\"))",
        false,
        &[to(0.1, 0.5), on(0.45, 0.5), to(0.275, 0.33), on(0.275, 0.67), to(0.55, 0.5), on(0.9, 0.5), to(0.725, 0.33), on(0.725, 0.67)],
    ),
    unless("NOT(STRSAME(Prop.Type,\"Positive\"))", false, &[to(0.25, 0.5), on(0.75, 0.5), to(0.5, 0.25), on(0.5, 0.75)]),
    unless("NOT(STRSAME(Prop.Type,\"Negative\"))", false, &[to(0.25, 0.5), on(0.75, 0.5)]),
    unless("NOT(STRSAME(Prop.Type,\"Strong negative\"))", false, &[to(0.1, 0.5), on(0.45, 0.5), to(0.55, 0.5), on(0.9, 0.5)]),
];

// TQM.
pub(super) static CIRCLE_IN_SQUARE: [PathSpec; 2] = [BOX, oval!(0.5, 0.5, 0.42, 0.42, false)];
/// A broad arrow pointing right.
pub(super) static BROAD_ARROW: [PathSpec; 1] = [poly![(0.0, 0.25), (0.6, 0.25), (0.6, 0.0), (1.0, 0.5), (0.6, 1.0), (0.6, 0.75), (0.0, 0.75)]];

/// A triangle pointing down over a short arrow coming in from the left.
pub(super) static INBOUND: [PathSpec; 2] = [
    poly![(0.3, 1.0), (1.0, 1.0), (0.65, 0.3)],
    poly![(0.0, 0.18), (0.35, 0.18), (0.35, 0.08), (0.55, 0.22), (0.35, 0.36), (0.35, 0.26), (0.0, 0.26)],
];

/// The delay shape: a flat left side and a half-round right side.
pub(super) static DELAY: [PathSpec; 1] = [solid(&[to(0.0, 0.0), on(0.7, 0.0), arc((0.7, 1.0), (1.0, 0.5), 0.3, 0.5), on(0.0, 1.0), on(0.0, 0.0)])];

/// A circle with a short bold exclamation stroke.
pub(super) static ISSUE: [PathSpec; 3] =
    [OVAL, open(&[to(0.5, 0.78), on(0.5, 0.38)]), open(&[to(0.47, 0.24), on(0.53, 0.24), on(0.53, 0.3), on(0.47, 0.3), on(0.47, 0.24)])];

/// Two small circles joined by a short bar.
pub(super) static CONNECTED_ISSUES: [PathSpec; 3] =
    [oval!(0.25, 0.5, 0.22, 0.22, true), poly![(0.45, 0.45), (0.55, 0.45), (0.55, 0.55), (0.45, 0.55)], oval!(0.75, 0.5, 0.22, 0.22, true)];

/// A square with cut corners.
pub(super) static OCTAGON: [PathSpec; 1] =
    [poly![(0.25, 0.0), (0.75, 0.0), (1.0, 0.25), (1.0, 0.75), (0.75, 1.0), (0.25, 1.0), (0.0, 0.75), (0.0, 0.25)]];

/// A rectangle with a small gauge in its upper-left corner.
pub(super) static METRIC: [PathSpec; 2] = [BOX, open(&[to(0.05, 0.72), arc((0.25, 0.72), (0.15, 0.9), 0.1, 0.18), to(0.15, 0.72), on(0.22, 0.86)])];
/// A diamond in a square box.
pub(super) static DIAMOND_IN_BOX: [PathSpec; 2] = [BOX, stroke![(0.5, 0.05), (0.95, 0.5), (0.5, 0.95), (0.05, 0.5), (0.5, 0.05)]];
/// A diamond with its input side, the left, marked by a short bar.
pub(super) static MULTI_DECISION: [PathSpec; 2] = [poly![(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)], stroke![(0.06, 0.38), (0.06, 0.62)]];
/// A rectangle with a double rule along its bottom.
pub(super) static SYSTEM_SUPPORT: [PathSpec; 2] = [BOX, open(&[to(0.0, 0.08), on(1.0, 0.08), to(0.0, 0.15), on(1.0, 0.15)])];
/// A rectangle with a double rule along its left side.
pub(super) static SYSTEM_FUNCTION: [PathSpec; 2] = [BOX, open(&[to(0.08, 0.0), on(0.08, 1.0), to(0.15, 0.0), on(0.15, 1.0)])];
/// A mark that is filled unless White Fill made it hollow: the dress's fill reads `User.WhiteFill`.
pub(super) static MARK_CIRCLE: [PathSpec; 1] = [OVAL];
pub(super) static MARK_ARROW: [PathSpec; 1] = [poly![(0.0, 0.3), (0.55, 0.3), (0.55, 0.05), (1.0, 0.5), (0.55, 0.95), (0.55, 0.7), (0.0, 0.7)]];
pub(super) static MARK_TRIANGLE: [PathSpec; 1] = [poly![(0.0, 1.0), (1.0, 1.0), (0.5, 0.0)]];
pub(super) static MARK_SQUARE: [PathSpec; 1] = [BOX];

/// A strip holding the four marks in a row: fabrication, move, store and inspection.
pub(super) static SELECTABLE: [PathSpec; 5] = [
    BOX,
    oval!(0.125, 0.5, 0.05, 0.25, false),
    stroke![(0.32, 0.38), (0.39, 0.38), (0.39, 0.25), (0.43, 0.5), (0.39, 0.75), (0.39, 0.62), (0.32, 0.62), (0.32, 0.38)],
    stroke![(0.575, 0.75), (0.675, 0.75), (0.625, 0.25), (0.575, 0.75)],
    stroke![(0.83, 0.25), (0.92, 0.25), (0.92, 0.75), (0.83, 0.75), (0.83, 0.25)],
];

/// A rectangle with a curved arrow along its top that turns back on itself.
pub(super) static LOOP_TOP: [PathSpec; 3] = [
    poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.0, 0.7)],
    open(&[to(0.8, 0.7), arc((0.2, 0.7), (0.5, 0.98), 0.3, 0.28)]),
    poly![(0.12, 0.8), (0.28, 0.8), (0.2, 0.7)],
];

/// A square with a curved arrow round its corner.
pub(super) static LOOP_CORNER: [PathSpec; 3] = [
    poly![(0.0, 0.0), (0.75, 0.0), (0.75, 0.75), (0.0, 0.75)],
    open(&[to(0.55, 0.75), arc((0.75, 0.55), (0.93, 0.93), 0.32, 0.32)]),
    poly![(0.65, 0.6), (0.85, 0.6), (0.75, 0.48)],
];

/// A small arrow bending back on itself.
pub(super) static FEEDBACK: [PathSpec; 1] = [solid(&[
    to(0.0, 0.85),
    on(0.6, 0.85),
    arc((0.6, 0.15), (0.95, 0.5), 0.35, 0.35),
    on(0.35, 0.15),
    on(0.35, 0.0),
    on(0.0, 0.25),
    on(0.35, 0.5),
    on(0.35, 0.35),
    on(0.6, 0.35),
    arc((0.6, 0.65), (0.75, 0.5), 0.15, 0.15),
    on(0.0, 0.65),
    on(0.0, 0.85),
])];

/// A frame with a heading row and two rules that make three bands below it (the bands' count and width are the handle's, which is not drawn yet).
pub(super) static CROSS_FUNCTION: [PathSpec; 2] =
    [BOX, open(&[to(0.0, 0.9), on(1.0, 0.9), to(0.333, 0.0), on(0.333, 0.9), to(0.667, 0.0), on(0.667, 0.9)])];

/// A titled frame split down the middle, with arrows pointing in from each side toward the centre line.
pub(super) static FORCE_FIELD: [PathSpec; 8] = [
    BOX,
    open(&[to(0.0, 0.9), on(1.0, 0.9), to(0.5, 0.0), on(0.5, 0.9)]),
    poly![(0.05, 0.68), (0.36, 0.68), (0.36, 0.65), (0.45, 0.7), (0.36, 0.75), (0.36, 0.72), (0.05, 0.72)],
    poly![(0.05, 0.43), (0.36, 0.43), (0.36, 0.4), (0.45, 0.45), (0.36, 0.5), (0.36, 0.47), (0.05, 0.47)],
    poly![(0.05, 0.18), (0.36, 0.18), (0.36, 0.15), (0.45, 0.2), (0.36, 0.25), (0.36, 0.22), (0.05, 0.22)],
    poly![(0.95, 0.68), (0.64, 0.68), (0.64, 0.65), (0.55, 0.7), (0.64, 0.75), (0.64, 0.72), (0.95, 0.72)],
    poly![(0.95, 0.43), (0.64, 0.43), (0.64, 0.4), (0.55, 0.45), (0.64, 0.5), (0.64, 0.47), (0.95, 0.47)],
    poly![(0.95, 0.18), (0.64, 0.18), (0.64, 0.15), (0.55, 0.2), (0.64, 0.25), (0.64, 0.22), (0.95, 0.22)],
];

// Value stream map.
/// A box with a heading band and a small operator mark at its bottom left, which `User.HideOperator` hides.
pub(super) static VSM_PROCESS: [PathSpec; 4] = [
    BOX,
    stroke![(0.0, 0.75), (1.0, 0.75)],
    unless("User.HideOperator", false, &[to(0.05, 0.05), arc((0.17, 0.05), (0.11, 0.22), 0.06, 0.17)]),
    unless("User.HideOperator", false, &[to(0.08, 0.3), arc((0.14, 0.3), (0.11, 0.38), 0.03, 0.08), arc((0.08, 0.3), (0.11, 0.22), 0.03, 0.08)]),
];

/// A factory with a saw-tooth roof.
pub(super) static FACTORY: [PathSpec; 1] =
    [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.75, 0.75), (0.75, 1.0), (0.5, 0.75), (0.5, 1.0), (0.25, 0.75), (0.25, 1.0), (0.0, 0.75)]];

/// A box with a heading band and a small schedule mark in its corner.
pub(super) static PRODUCTION_CONTROL: [PathSpec; 3] = [
    BOX,
    stroke![(0.0, 0.75), (1.0, 0.75)],
    open(&[to(0.82, 0.08), on(0.95, 0.08), on(0.95, 0.28), on(0.82, 0.28), on(0.82, 0.08), to(0.82, 0.18), on(0.95, 0.18)]),
];

/// A box ruled into level lines (the top rule is the finisher's, on the handle).
pub(super) static DATA_TABLE: [PathSpec; 2] = [BOX, open(&[to(0.0, 0.6), on(1.0, 0.6), to(0.0, 0.4), on(1.0, 0.4), to(0.0, 0.2), on(1.0, 0.2)])];

/// Three thin level bars stacked.
pub(super) static BARS_BLOCK: [PathSpec; 3] = [
    poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.2), (0.0, 0.2)],
    poly![(0.0, 0.4), (1.0, 0.4), (1.0, 0.6), (0.0, 0.6)],
    poly![(0.0, 0.8), (1.0, 0.8), (1.0, 1.0), (0.0, 1.0)],
];

/// A triangle pointing up with a bold letter I inside.
pub(super) static INVENTORY: [PathSpec; 2] = [
    poly![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)],
    open(&[to(0.5, 0.15), on(0.5, 0.55), to(0.45, 0.15), on(0.55, 0.15), to(0.45, 0.55), on(0.55, 0.55)]),
];

/// A lorry seen from the side.
pub(super) static TRUCK: [PathSpec; 4] = [
    poly![(0.0, 0.2), (0.65, 0.2), (0.65, 1.0), (0.0, 1.0)],
    poly![(0.68, 0.2), (1.0, 0.2), (1.0, 0.55), (0.9, 0.75), (0.68, 0.75)],
    oval!(0.18, 0.15, 0.08, 0.13, true),
    oval!(0.82, 0.15, 0.08, 0.13, true),
];

/// A box open on its left with three shelves.
pub(super) static SUPERMARKET: [PathSpec; 2] = [
    paper(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0)]),
    open(&[
        to(0.0, 1.0),
        on(1.0, 1.0),
        on(1.0, 0.0),
        on(0.0, 0.0),
        to(0.0, 0.25),
        on(1.0, 0.25),
        to(0.0, 0.5),
        on(1.0, 0.5),
        to(0.0, 0.75),
        on(1.0, 0.75),
    ]),
];

/// A narrow upright stack of boxes, open on one side.
pub(super) static STACK: [PathSpec; 2] = [
    paper(&[to(0.0, 0.0), on(1.0, 0.0), on(1.0, 1.0), on(0.0, 1.0), on(0.0, 0.0)]),
    open(&[
        to(0.0, 1.0),
        on(1.0, 1.0),
        on(1.0, 0.0),
        on(0.0, 0.0),
        to(0.2, 0.05),
        on(0.8, 0.05),
        on(0.8, 0.3),
        on(0.2, 0.3),
        on(0.2, 0.05),
        to(0.2, 0.37),
        on(0.8, 0.37),
        on(0.8, 0.62),
        on(0.2, 0.62),
        on(0.2, 0.37),
        to(0.2, 0.69),
        on(0.8, 0.69),
        on(0.8, 0.94),
        on(0.2, 0.94),
        on(0.2, 0.69),
    ]),
];

/// A circle holding a curved arrow that turns back on itself.
pub(super) static PHYSICAL_PULL: [PathSpec; 3] =
    [OVAL, open(&[to(0.3, 0.35), arc((0.7, 0.35), (0.5, 0.75), 0.2, 0.4)]), poly![(0.62, 0.42), (0.78, 0.42), (0.7, 0.28)]];

/// A small circle with a smaller filled circle inside.
pub(super) static PULL_BALL: [PathSpec; 2] = [paper(&[Seg::Ellipse]), oval!(0.5, 0.5, 0.25, 0.25, true)];

/// A box holding the letters O X O X, drawn as rings and crosses.
pub(super) static LOAD_LEVELING: [PathSpec; 4] = [
    BOX,
    oval!(0.14, 0.5, 0.08, 0.3, false),
    oval!(0.62, 0.5, 0.08, 0.3, false),
    open(&[to(0.3, 0.2), on(0.46, 0.8), to(0.3, 0.8), on(0.46, 0.2), to(0.78, 0.2), on(0.94, 0.8), to(0.78, 0.8), on(0.94, 0.2)]),
];

/// A card with one cut corner.
pub(super) static KANBAN: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.85, 1.0), (0.0, 1.0)]];
/// A card with one cut corner and a band across it.
pub(super) static WITHDRAWAL: [PathSpec; 2] = [poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.85, 1.0), (0.0, 1.0)], stroke![(0.15, 0.0), (0.45, 1.0)]];

/// Two cards, one offset behind the other.
pub(super) static BATCH_KANBAN: [PathSpec; 2] =
    [stroke![(0.1, 1.0), (0.1, 1.2), (1.1, 1.2), (1.1, 0.2), (1.0, 0.2)], poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.85, 1.0), (0.0, 1.0)]];

pub(super) static BATCH_WITHDRAWAL: [PathSpec; 3] = [
    stroke![(0.1, 1.0), (0.1, 1.2), (1.1, 1.2), (1.1, 0.2), (1.0, 0.2)],
    poly![(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.85, 1.0), (0.0, 1.0)],
    stroke![(0.15, 0.0), (0.45, 1.0)],
];

/// A small box on a post with an open slot.
pub(super) static KANBAN_POST: [PathSpec; 2] =
    [poly![(0.1, 0.45), (0.9, 0.45), (0.9, 1.0), (0.1, 1.0)], open(&[to(0.5, 0.0), on(0.5, 0.45), to(0.25, 0.85), on(0.75, 0.85)])];

/// A stepped line with a high and a low level.
pub(super) static TIMELINE: [PathSpec; 1] = [stroke![(0.0, 0.75), (0.5, 0.75), (0.5, 0.25), (1.0, 0.25)]];
/// A box at the end of the timeline that holds the two totals.
pub(super) static TIMELINE_TOTAL: [PathSpec; 2] = [BOX, stroke![(0.0, 0.5), (1.0, 0.5)]];

/// A jagged burst.
pub(super) static BURST: [PathSpec; 1] = [poly![
    (0.0, 0.5),
    (0.12, 0.62),
    (0.06, 0.88),
    (0.25, 0.8),
    (0.35, 1.0),
    (0.45, 0.82),
    (0.6, 0.98),
    (0.66, 0.8),
    (0.85, 0.92),
    (0.84, 0.68),
    (1.0, 0.55),
    (0.86, 0.42),
    (0.94, 0.15),
    (0.74, 0.22),
    (0.62, 0.0),
    (0.52, 0.18),
    (0.36, 0.02),
    (0.3, 0.22),
    (0.1, 0.12),
    (0.14, 0.36),
]];

// Drill-down.
/// A node: a rounded box with a heading line for the category's value.
pub(super) static NODE: [PathSpec; 2] = [solid(&ROUNDED_SEGS), stroke![(0.0, 0.72), (1.0, 0.72)]];
