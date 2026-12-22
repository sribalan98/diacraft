//! The Process Steps, in one shared DiaCraft style: flat bands with square or pointed ends. Figures with handles are formulas of the box
//! and of `Controls` (`{1x}` for `Controls.Row_1.X`), written by the family's finisher; the others are shares of the box.

use super::controls::Outline as Rows;
use super::controls::Row::{A, L, M};
use super::draw::{BOX, OVAL, line, on, poly, solid, to};
use crate::stencil::PathSpec;

/// Three block arrows end to end along one line (the reference holds three of the stand-alone arrows, each with its own text; one line holds one text).
macro_rules! third {
    ($from:literal, $to:literal) => {
        filled(&[
            M(concat!("Width*", $from), "Height*0.5+Width*0.03"),
            L(concat!("Width*(", $to, "-0.05)"), "Height*0.5+Width*0.03"),
            L(concat!("Width*(", $to, "-0.05)"), "Height*0.5+Width*0.05"),
            L(concat!("Width*", $to), "Height*0.5"),
            L(concat!("Width*(", $to, "-0.05)"), "Height*0.5-Width*0.05"),
            L(concat!("Width*(", $to, "-0.05)"), "Height*0.5-Width*0.03"),
            L(concat!("Width*", $from), "Height*0.5-Width*0.03"),
            L(concat!("Width*", $from), "Height*0.5+Width*0.03"),
        ])
    };
}

/// A band pointing right with a V-notched tail: handle 1 moves the back of the point, handle 2 the depth of the notch.
pub(super) static CHEVRON: [Rows; 1] =
    [filled(&[M("0", "0"), L("{1x}", "0"), L("Width", "Height*0.5"), L("{1x}", "{1y}"), L("0", "{1y}"), L("{2x}", "Height*0.5"), L("0", "0")])];

/// A band pointing down with a V-notched top; handle 1 sets the angle of the point.
pub(super) static VERTICAL_CHEVRON: [Rows; 1] = [filled(&[
    M("0", "Height"),
    L("Width*0.5", "Height-{1y}"),
    L("Width", "Height"),
    L("Width", "{1y}"),
    L("Width*0.5", "0"),
    L("0", "{1y}"),
    L("0", "Height"),
])];

/// A chevron band that runs down and turns to point right; handle 1 the angle.
pub(super) static BENDING_CHEVRON: [Rows; 1] = [filled(&[
    M("0", "Height"),
    L("{1x}*3", "Height-{1y}*0.5"),
    L("{1x}*6", "Height"),
    L("{1x}*6", "{1y}"),
    L("Width-{2x}", "{1y}"),
    L("Width", "{1y}*0.5"),
    L("Width-{2x}", "0"),
    L("0", "0"),
    L("{2x}", "{1y}*0.5"),
    L("0", "{1y}"),
    L("0", "Height"),
])];

/// A straight block arrow along its line: handle 1 the head's back and half width, handle 2 the body's half width.
pub(super) static ARROW_STEP: [Rows; 1] = [filled(&[
    M("0", "Height*0.5+{2y}"),
    L("{1x}", "Height*0.5+{2y}"),
    L("{1x}", "Height*0.5+{1y}"),
    L("Width", "Height*0.5"),
    L("{1x}", "Height*0.5-{1y}"),
    L("{1x}", "Height*0.5-{2y}"),
    L("0", "Height*0.5-{2y}"),
    L("0", "Height*0.5+{2y}"),
])];

pub(super) static THREE_ARROWS: [Rows; 3] = [third!("0", "0.32"), third!("0.34", "0.66"), third!("0.68", "1")];

/// A block arrow with a shaped head and tail: 1 the head, 2 the head's inner corner, 3 the tail's notch, 4 the body.
pub(super) static PROCESS_ARROW: [Rows; 1] = [filled(&[
    M("{3x}-{3x0}+Height*0.25", "Height*0.5"),
    L("0", "Height*0.5+{4y}"),
    L("Width-{2x}", "Height*0.5+{2y}"),
    L("Width-{1x}", "Height*0.5+{1y}"),
    L("Width", "Height*0.5"),
    L("Width-{1x}", "Height*0.5-{1y}"),
    L("Width-{2x}", "Height*0.5-{2y}"),
    L("0", "Height*0.5-{4y}"),
    L("{3x}-{3x0}+Height*0.25", "Height*0.5"),
])];

/// A block arrow that runs right and turns down, its head at the bottom. Handle 1 the head's shape, 2 the body's width, 3 the corner.
pub(super) static BENDING_ARROW: [Rows; 1] = [filled(&[
    M("0", "Height"),
    L("{1x}", "Height"),
    A("Width-{2y}*0.5", "{1y}", "{1x}+(Width-{2y}*0.5-{1x})*0.7", "Height-(Height-{1y})*0.3"),
    L("Width", "{1y}"),
    L("{1x}+{2x}*0.5", "0"),
    L("{3x}", "{1y}"),
    L("{3x}+{2x}*0.3", "{1y}"),
    A("{1x}", "Height-{2y}", "{1x}", "Height-{2y}*1.4"),
    L("0", "Height-{2y}"),
    L("0", "Height"),
])];

/// A half-ring band that ends in an arrowhead; handles 1 and 2 how much of the circle it covers.
pub(super) static BENDING_ARCH: [Rows; 1] = [filled(&[
    M("0", "{2y}"),
    A("Width", "{1y}", "Width*0.5", "Height"),
    L("Width*0.9", "{1y}"),
    L("Width*0.9", "{1y}-Height*0.2"),
    L("Width*0.7", "{1y}"),
    L("Width*0.8", "{1y}"),
    A("Width*0.2", "{2y}", "Width*0.5", "Height*0.8"),
    L("0", "{2y}"),
])];

/// A box with a downward head below it; handle 1 sizes the box, 2 the head.
pub(super) static VERTICAL_BLOCK: [Rows; 1] = [filled(&[
    M("0", "Height"),
    L("Width", "Height"),
    L("Width", "{1y}"),
    L("Width-{2x}", "{1y}"),
    L("Width-{2x}", "{2y}"),
    L("Width*0.5", "0"),
    L("{2x}", "{2y}"),
    L("{2x}", "{1y}"),
    L("0", "{1y}"),
    L("0", "Height"),
])];

/// A box with a short triangular pointer: handle 1 where it sits, 2 how far it reaches.
pub(super) static CAPTION: [Rows; 1] = [filled(&[
    M("0", "Height"),
    L("Width", "Height"),
    L("Width", "0"),
    L("{1x}+Width*0.07", "0"),
    L("{2x}", "{2y}"),
    L("{1x}-Width*0.07", "0"),
    L("0", "0"),
    L("0", "Height"),
])];

// ---- figures of shares ---------------------------------------------------------------------------------------------------------------------

/// A plain rectangle with a thick top edge.
pub(super) static PROCESS_LEVEL: [PathSpec; 2] = [BOX, poly![(0.0, 0.9), (1.0, 0.9), (1.0, 1.0), (0.0, 1.0)]];

/// An outline with no fill.
pub(super) static PROCESS_OUTLINE: [PathSpec; 1] = [line![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)]];

/// A long rounded bar.
pub(super) static ROUNDED_BAR: [PathSpec; 1] = [solid(&[
    to(0.12, 0.0),
    on(0.88, 0.0),
    super::draw::curve((0.88, 1.0), (1.0, 0.5), 0.12, 0.5),
    on(0.12, 1.0),
    super::draw::curve((0.12, 0.0), (0.0, 0.5), 0.12, 0.5),
])];

/// A disc.
pub(super) static DISC: [PathSpec; 1] = [OVAL];

/// A block.
pub(super) static BLOCK: [PathSpec; 1] = [BOX];

/// A box whose right end is a point.
pub(super) static POINTED_BOX: [PathSpec; 1] = [poly![(0.0, 0.0), (0.88, 0.0), (1.0, 0.5), (0.88, 1.0), (0.0, 1.0)]];

/// A short line with no outline of its own.
pub(super) static LEADER: [PathSpec; 1] = [line![(0.0, 0.5), (1.0, 0.5)]];

const fn filled(points: &'static [super::controls::Row]) -> Rows {
    Rows { fill: true, no_show: "", rows: points }
}
