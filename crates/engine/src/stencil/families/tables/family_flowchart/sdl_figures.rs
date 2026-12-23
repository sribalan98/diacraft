//! The figures of the SDL Diagram Shapes: SDL's symbols drawn from the notation's words (never ITU's figures), with the observed connection
//! points, text blocks and handles.

use super::draw::{BOX, OVAL, bow, curve, line, on, open, poly, shown_when_false, solid, to};
/// The four forms of the menu, as the Basic Flowchart's off-page reference has them (`flowchart::figures::OFF_PAGE_PATHS`).
pub(super) use crate::stencil::flowchart::figures::OFF_PAGE_PATHS as OFF_PAGE_CONNECTOR;
use crate::stencil::{PathSpec, Seg, fh, mix};

/// A pill: round ends of half the height.
const CAP: f64 = 0.5;

/// A box with half-round ends.
const PILL: PathSpec = solid(&[
    Seg::Move(fh(CAP), fh(0.0)),
    Seg::Line(mix(1.0, -CAP), fh(0.0)),
    Seg::Arc { to: (mix(1.0, -CAP), fh(1.0)), via: (crate::stencil::fw(1.0), fh(0.5)) },
    Seg::Line(fh(CAP), fh(1.0)),
    Seg::Arc { to: (fh(CAP), fh(0.0)), via: (crate::stencil::fw(0.0), fh(0.5)) },
]);

/// The two upright lines inside a symbol's ends, which a handle moves.
const INNER: PathSpec = open(&[to(0.12, 0.0), on(0.12, 1.0), to(0.88, 0.0), on(0.88, 1.0)]);

/// A small N between the right line and the end.
const MARK_N: &[Seg] = &[to(0.905, 0.36), on(0.905, 0.64), on(0.965, 0.36), on(0.965, 0.64)];
/// A small X between the right line and the end.
const MARK_X: &[Seg] = &[to(0.905, 0.38), on(0.965, 0.62), to(0.905, 0.62), on(0.965, 0.38)];

/// The figure of a start and its N-type and X-type forms: `User.VarType` 1 shows the N, 2 the X.
pub(super) static START: [PathSpec; 4] =
    [PILL, INNER, shown_when_false("User.VarType<>1", false, MARK_N), shown_when_false("User.VarType<>2", false, MARK_X)];

/// A box whose right end is a notch pointing in.
pub(super) static INPUT_FROM_USER: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.925, 0.5), (1.0, 1.0), (0.0, 1.0)]];

pub(super) static INPUT_FROM_CALL_CONTROL: [PathSpec; 2] =
    [poly![(0.0, 0.0), (1.0, 0.0), (0.925, 0.5), (1.0, 1.0), (0.0, 1.0)], line![(0.88, 0.0), (0.88, 1.0)]];

/// A box whose right end comes to a point.
pub(super) static OUTPUT_TO_USER: [PathSpec; 1] = [poly![(0.0, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.0, 1.0)]];

pub(super) static OUTPUT_TO_CALL_CONTROL: [PathSpec; 2] =
    [poly![(0.0, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.0, 1.0)], line![(0.8, 0.0), (0.8, 1.0)]];

pub(super) static DECISION: [PathSpec; 1] = [poly![(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]];

pub(super) static ALTERNATIVE: [PathSpec; 1] = [poly![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]];

/// A parallelogram whose side points are at 0.062 and 0.938 of the width.
pub(super) static SAVE: [PathSpec; 1] = [poly![(0.0, 0.0), (0.876, 0.0), (1.0, 1.0), (0.124, 1.0)]];

/// A box with a level line close inside the top and the bottom, moved by the handle.
pub(super) static CREATE_REQUEST: [PathSpec; 2] = [BOX, open(&[to(0.0, 0.2), on(1.0, 0.2), to(0.0, 0.8), on(1.0, 0.8)])];

pub(super) static PROCEDURE: [PathSpec; 4] =
    [BOX, INNER, shown_when_false("User.VarType<>1", false, MARK_N), shown_when_false("User.VarType<>2", false, MARK_X)];

/// A circle with a diagonal cross.
pub(super) static RETURN: [PathSpec; 2] =
    [OVAL, open(&[to(0.146_446_6, 0.146_446_6), on(0.853_553_4, 0.853_553_4), to(0.146_446_6, 0.853_553_4), on(0.853_553_4, 0.146_446_6)])];

pub(super) static TERMINATOR: [PathSpec; 1] = [PILL];

pub(super) static IN_CONNECTOR: [PathSpec; 1] = [OVAL];

/// A sheet whose bottom edge is one soft wave through 0.125 of the height.
pub(super) static DOCUMENT: [PathSpec; 1] =
    [solid(&[to(0.0, 0.125), on(0.0, 1.0), on(1.0, 1.0), on(1.0, 0.125), bow((0.5, 0.125), (0.75, 0.0)), bow((0.0, 0.125), (0.25, 0.25))])];

/// A cylinder lying on its side, its right end seen whole.
pub(super) static DISK_STORAGE: [PathSpec; 2] = [
    solid(&[to(0.15, 1.0), on(0.85, 1.0), curve((0.85, 0.0), (1.0, 0.5), 0.15, 0.5), on(0.15, 0.0), curve((0.15, 1.0), (0.0, 0.5), 0.15, 0.5)]),
    open(&[to(0.85, 1.0), curve((0.85, 0.0), (0.7, 0.5), 0.15, 0.5)]),
];

/// A line with one middle handle that bends it into a curve.
pub(super) static LINE_CURVE: [PathSpec; 1] = [open(&[to(0.0, 0.0), bow((1.0, 0.0), (0.5, 0.315))])];

// The three sheets of Multi document and the two members of the divided shapes are groups (`groups.rs`); their member outlines are here.

/// One wavy sheet, a member of Multi document.
pub(super) static SHEET: [PathSpec; 1] = DOCUMENT_MEMBER;

const DOCUMENT_MEMBER: [PathSpec; 1] =
    [solid(&[to(0.0, 0.125), on(0.0, 1.0), on(1.0, 1.0), on(1.0, 0.125), bow((0.5, 0.125), (0.75, 0.0)), bow((0.0, 0.125), (0.25, 0.25))])];

/// A part of a divided shape: a box.
pub(super) static PART: [PathSpec; 1] = [BOX];

/// The top part of Divided event: rounded ends on the left and right, flat below.
pub(super) static EVENT_TOP: [PathSpec; 1] =
    [solid(&[to(0.12, 0.0), on(0.88, 0.0), curve((0.88, 1.0), (1.0, 0.5), 0.12, 0.5), on(0.12, 1.0), curve((0.12, 0.0), (0.0, 0.5), 0.12, 0.5)])];
