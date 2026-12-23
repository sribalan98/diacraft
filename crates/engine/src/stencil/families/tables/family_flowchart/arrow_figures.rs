//! The figures of the reference's Arrow Shapes, DiaCraft's own, as formulas of the box and of the control handles (M8), which the family's finisher writes.
//!
//! A formula writes `{c}` for the middle line (`Height*0.5`), and `{1x}`, `{1y}` for `Controls.Row_1.X` and `Controls.Row_1.Y` (2 to 11 alike). A 1-D arrow has no height on drop, so every distance
//! across it is a handle's distance from the middle line.

use super::controls::Outline as Rows;
use super::controls::Row::{A, L, M};

/// The poly-line: `User.VertexCount` vertices, the ends and up to eight middle points, each at its handle; a point not in use stands on the end.
macro_rules! vertex {
    ($n:literal, $x:literal, $y:literal) => {
        L(concat!("IF(User.VertexCount-2>=", $n, ",", $x, ",Width)"), concat!("IF(User.VertexCount-2>=", $n, ",", $y, ",{c})"))
    };
}

/// A point of the upper or the lower side of the 2-D poly-line: the vertex, offset by the end's half thickness.
macro_rules! edge {
    ($n:literal, $x:literal, $y:literal, $side:literal) => {
        L(
            concat!("IF(User.VertexCount-2>=", $n, ",", $x, ",Width)"),
            concat!("IF(User.VertexCount-2>=", $n, ",", $y, ",{c})", $side, "({9y}-{c}+({10y}-{9y})*MIN(", $n, "/(User.VertexCount-1),1))"),
        )
    };
}

/// Simple Arrow: a straight body with a triangular head at the end. Handle 1 the head's length and half width, 2 the head's inner corner, 3 the tail's notch, 4 the body's half width.
pub(super) static SIMPLE: [Rows; 1] = [filled(&[
    M("{3x}-{3x0}", "{c}"),
    L("0", "{c}+({4y}-{c})"),
    L("Width-{2x}", "{c}+({2y}-{c})"),
    L("Width-{1x}", "{c}+({1y}-{c})"),
    L("Width", "{c}"),
    L("Width-{1x}", "{c}-({1y}-{c})"),
    L("Width-{2x}", "{c}-({2y}-{c})"),
    L("0", "{c}-({4y}-{c})"),
    L("{3x}-{3x0}", "{c}"),
])];

/// Simple Double Arrow: a head at each end, the begin one as long as the end one.
pub(super) static SIMPLE_DOUBLE: [Rows; 1] = [filled(&[
    M("0", "{c}"),
    L("{1x}", "{c}+({1y}-{c})"),
    L("{2x}", "{c}+({3y}-{c})"),
    L("Width-{2x}", "{c}+({3y}-{c})"),
    L("Width-{1x}", "{c}+({1y}-{c})"),
    L("Width", "{c}"),
    L("Width-{1x}", "{c}-({1y}-{c})"),
    L("Width-{2x}", "{c}-({3y}-{c})"),
    L("{2x}", "{c}-({3y}-{c})"),
    L("{1x}", "{c}-({1y}-{c})"),
    L("0", "{c}"),
])];

/// Modern Arrow: a thin chevron point on a body that narrows toward the tail. Handle 1 the head's length and half width, 2 the body's half width.
pub(super) static MODERN: [Rows; 1] = [filled(&[
    M("0", "{c}+({2y}-{c})*0.5"),
    L("Width-{1x}*0.6", "{c}+({2y}-{c})"),
    L("Width-{1x}", "{c}+({1y}-{c})"),
    L("Width", "{c}"),
    L("Width-{1x}", "{c}-({1y}-{c})"),
    L("Width-{1x}*0.6", "{c}-({2y}-{c})"),
    L("0", "{c}-({2y}-{c})*0.5"),
    L("0", "{c}+({2y}-{c})*0.5"),
])];

/// Flexible Arrow: one gentle curve to the head; `User.ArrowType` 1 has a swallow tail (the drop's, Single Headed with Tail), 2 a square tail (without tail), 3 a head at each end.
pub(super) static FLEXIBLE: [Rows; 3] = [
    when(
        true,
        "User.ArrowType<>2",
        &[
            M("0", "{c}+({2y}-{c})"),
            A("Width-{1x}", "{c}+({2y}-{c})", "Width*0.5", "{c}+({2y}-{c})*3"),
            L("Width-{1x}", "{c}+({1y}-{c})"),
            L("Width", "{c}"),
            L("Width-{1x}", "{c}-({1y}-{c})"),
            L("Width-{1x}", "{c}-({2y}-{c})"),
            A("0", "{c}-({2y}-{c})", "Width*0.5", "{c}+({2y}-{c})"),
            L("0", "{c}+({2y}-{c})"),
        ],
    ),
    when(
        true,
        "User.ArrowType<>1",
        &[
            M("0", "{c}+({3y}-{c})"),
            A("Width-{1x}", "{c}+({2y}-{c})", "Width*0.5", "{c}+({2y}-{c})*3"),
            L("Width-{1x}", "{c}+({1y}-{c})"),
            L("Width", "{c}"),
            L("Width-{1x}", "{c}-({1y}-{c})"),
            L("Width-{1x}", "{c}-({2y}-{c})"),
            A("0", "{c}-({3y}-{c})", "Width*0.5", "{c}+({2y}-{c})"),
            L("{3x}-{3x0}+{2x}", "{c}"),
            L("0", "{c}+({3y}-{c})"),
        ],
    ),
    when(
        true,
        "User.ArrowType<>3",
        &[
            M("0", "{c}"),
            L("{1x}", "{c}+({1y}-{c})"),
            L("{1x}", "{c}+({2y}-{c})"),
            A("Width-{1x}", "{c}+({2y}-{c})", "Width*0.5", "{c}+({2y}-{c})*3"),
            L("Width-{1x}", "{c}+({1y}-{c})"),
            L("Width", "{c}"),
            L("Width-{1x}", "{c}-({1y}-{c})"),
            L("Width-{1x}", "{c}-({2y}-{c})"),
            A("{1x}", "{c}-({2y}-{c})", "Width*0.5", "{c}+({2y}-{c})"),
            L("{1x}", "{c}-({1y}-{c})"),
            L("0", "{c}"),
        ],
    ),
];

/// Notched Arrow: a V cut into the tail. Handle 3 moves the notch.
pub(super) static NOTCHED: [Rows; 1] = [filled(&[
    M("{3x}-{3x0}+{2x}*0.6", "{c}"),
    L("0", "{c}+({4y}-{c})"),
    L("Width-{2x}", "{c}+({4y}-{c})"),
    L("Width-{1x}", "{c}+({1y}-{c})"),
    L("Width", "{c}"),
    L("Width-{1x}", "{c}-({1y}-{c})"),
    L("Width-{2x}", "{c}-({4y}-{c})"),
    L("0", "{c}-({4y}-{c})"),
    L("{3x}-{3x0}+{2x}*0.6", "{c}"),
])];

/// Striped Arrow: two short bars across the tail, set apart from the body. Handle 1 the head's length (from the right), 2 the body's half width.
pub(super) static STRIPED: [Rows; 3] = [
    filled(&[
        M("0", "{c}+({2y}-{c})"),
        L("Width*0.05", "{c}+({2y}-{c})"),
        L("Width*0.05", "{c}-({2y}-{c})"),
        L("0", "{c}-({2y}-{c})"),
        L("0", "{c}+({2y}-{c})"),
    ]),
    filled(&[
        M("Width*0.09", "{c}+({2y}-{c})"),
        L("Width*0.14", "{c}+({2y}-{c})"),
        L("Width*0.14", "{c}-({2y}-{c})"),
        L("Width*0.09", "{c}-({2y}-{c})"),
        L("Width*0.09", "{c}+({2y}-{c})"),
    ]),
    filled(&[
        M("Width*0.18", "{c}+({2y}-{c})"),
        L("{1x}", "{c}+({2y}-{c})"),
        L("{1x}", "{c}+({1y}-{c})"),
        L("Width", "{c}"),
        L("{1x}", "{c}-({1y}-{c})"),
        L("{1x}", "{c}-({2y}-{c})"),
        L("Width*0.18", "{c}-({2y}-{c})"),
        L("Width*0.18", "{c}+({2y}-{c})"),
    ]),
];

/// Block Single Arrow: a wide body filling the middle half of the height and a head at the end.
pub(super) static BLOCK_SINGLE: [Rows; 1] = [filled(&[
    M("0", "Height*0.75"),
    L("Width-Height", "Height*0.75"),
    L("Width-Height", "Height"),
    L("Width", "{c}"),
    L("Width-Height", "0"),
    L("Width-Height", "Height*0.25"),
    L("0", "Height*0.25"),
    L("0", "Height*0.75"),
])];

pub(super) static BLOCK_DOUBLE: [Rows; 1] = [filled(&[
    M("0", "{c}"),
    L("Height", "Height"),
    L("Height", "Height*0.75"),
    L("Width-Height", "Height*0.75"),
    L("Width-Height", "Height"),
    L("Width", "{c}"),
    L("Width-Height", "0"),
    L("Width-Height", "Height*0.25"),
    L("Height", "Height*0.25"),
    L("Height", "0"),
    L("0", "{c}"),
])];

/// A thin straight line: its ends are line ends of the master, which the menu's direction turns.
pub(super) static STRAIGHT: [Rows; 1] = [stroke(&[M("0", "{c}"), L("Width", "{c}")])];

/// A thin line bowed into one arc through the handle's height.
pub(super) static ARCED: [Rows; 1] = [stroke(&[M("0", "0"), A("Width", "0", "{1x}", "Height")])];

pub(super) static POLY: [Rows; 1] = [stroke(&[
    M("0", "{c}"),
    vertex!("1", "{1x}", "{1y}"),
    vertex!("2", "{2x}", "{2y}"),
    vertex!("3", "{3x}", "{3y}"),
    vertex!("4", "{4x}", "{4y}"),
    vertex!("5", "{5x}", "{5y}"),
    vertex!("6", "{6x}", "{6y}"),
    vertex!("7", "{7x}", "{7y}"),
    vertex!("8", "{8x}", "{8y}"),
    L("Width", "{c}"),
])];

pub(super) static POLY_BAND: [Rows; 1] = [filled(&[
    M("0", "{c}+({9y}-{c})"),
    edge!("1", "{1x}", "{1y}", "+"),
    edge!("2", "{2x}", "{2y}", "+"),
    edge!("3", "{3x}", "{3y}", "+"),
    edge!("4", "{4x}", "{4y}", "+"),
    edge!("5", "{5x}", "{5y}", "+"),
    edge!("6", "{6x}", "{6y}", "+"),
    edge!("7", "{7x}", "{7y}", "+"),
    edge!("8", "{8x}", "{8y}", "+"),
    L("Width", "{c}+({10y}-{c})"),
    L("Width", "{c}-({10y}-{c})"),
    edge!("8", "{8x}", "{8y}", "-"),
    edge!("7", "{7x}", "{7y}", "-"),
    edge!("6", "{6x}", "{6y}", "-"),
    edge!("5", "{5x}", "{5y}", "-"),
    edge!("4", "{4x}", "{4y}", "-"),
    edge!("3", "{3x}", "{3y}", "-"),
    edge!("2", "{2x}", "{2y}", "-"),
    edge!("1", "{1x}", "{1y}", "-"),
    L("0", "{c}-({9y}-{c})"),
    L("0", "{c}+({9y}-{c})"),
])];

// ---- the 2-D arrows, 30 by 30 mm ------------------------------------------------------------------------------------------------------------

/// Block Arrow: a body from the left and a head to the right; the handle sets the head's back (x) and width (y).
pub(super) static BLOCK: [Rows; 1] = [filled(&[
    M("0", "Height*0.75"),
    L("{1x}", "Height*0.75"),
    L("{1x}", "{1y}"),
    L("Width", "{c}"),
    L("{1x}", "Height-{1y}"),
    L("{1x}", "Height*0.25"),
    L("0", "Height*0.25"),
    L("0", "Height*0.75"),
])];

/// Quad Arrow: four arms from the middle, each with a head. Handle 1 a head's half width (x) and its base (y); handle 2 an arm's half width (x).
pub(super) static QUAD: [Rows; 1] = [filled(&[
    M("{1x}", "{1y}"),
    L("{2x}", "{1y}"),
    L("{2x}", "Height-{2x}"),
    L("Width-{1y}", "Height-{2x}"),
    L("Width-{1y}", "Height-{1x}"),
    L("Width", "{c}"),
    L("Width-{1y}", "{1x}"),
    L("Width-{1y}", "{2x}"),
    L("Width-{2x}", "{2x}"),
    L("Width-{2x}", "Height-{1y}"),
    L("Width-{1x}", "Height-{1y}"),
    L("Width*0.5", "0"),
    L("{1x}", "Height-{1y}"),
    L("{2x}", "Height-{1y}"),
    L("{2x}", "{2x}"),
    L("{1y}", "{2x}"),
    L("{1y}", "{1x}"),
    L("0", "{c}"),
    L("{1y}", "Height-{1x}"),
    L("{1y}", "Height-{2x}"),
    L("{2x}", "Height-{2x}"),
    L("{2x}", "{1y}"),
    L("{1x}", "{1y}"),
    L("Width*0.5", "Height"),
    L("Width-{1x}", "{1y}"),
    L("Width-{2x}", "{1y}"),
    L("Width-{2x}", "Height-{2x}"),
    L("{1x}", "{1y}"),
])];

/// Quad Arrow Block: a square in the middle and a block arrow on each side. Handle 1 the head's half width and base, 2 the arm's half width, 3 the square's half side.
pub(super) static QUAD_BLOCK: [Rows; 5] = [
    filled(&[M("{3x}", "{3y}"), L("Width-{3x}", "{3y}"), L("Width-{3x}", "Height-{3y}"), L("{3x}", "Height-{3y}"), L("{3x}", "{3y}")]),
    filled(&[
        M("{2x}", "{3y}"),
        L("Width-{2x}", "{3y}"),
        L("Width-{2x}", "Height-{1y}"),
        L("Width-{1x}", "Height-{1y}"),
        L("Width*0.5", "Height"),
        L("{1x}", "Height-{1y}"),
        L("{2x}", "Height-{1y}"),
        L("{2x}", "{3y}"),
    ]),
    filled(&[
        M("{2x}", "Height-{3y}"),
        L("Width-{2x}", "Height-{3y}"),
        L("Width-{2x}", "{1y}"),
        L("Width-{1x}", "{1y}"),
        L("Width*0.5", "0"),
        L("{1x}", "{1y}"),
        L("{2x}", "{1y}"),
        L("{2x}", "Height-{3y}"),
    ]),
    filled(&[
        M("Width-{3x}", "{2x}"),
        L("Width-{1y}", "{2x}"),
        L("Width-{1y}", "{1x}"),
        L("Width", "{c}"),
        L("Width-{1y}", "Height-{1x}"),
        L("Width-{1y}", "Height-{2x}"),
        L("Width-{3x}", "Height-{2x}"),
        L("Width-{3x}", "{2x}"),
    ]),
    filled(&[
        M("{3x}", "{2x}"),
        L("{1y}", "{2x}"),
        L("{1y}", "{1x}"),
        L("0", "{c}"),
        L("{1y}", "Height-{1x}"),
        L("{1y}", "Height-{2x}"),
        L("{3x}", "Height-{2x}"),
        L("{3x}", "{2x}"),
    ]),
];

/// Left-Right Arrow Block: a square in the middle with an arrow to the left and one to the right. Handle 1 the head's base and width, 2 the arm's half height, 3 the square's side.
pub(super) static LEFT_RIGHT_BLOCK: [Rows; 1] = [filled(&[
    M("0", "{c}"),
    L("Width-{1x}", "{1y}"),
    L("Width-{1x}", "{2y}"),
    L("{3x}", "{2y}"),
    L("{3x}", "Height-{3y}"),
    L("Width-{3x}", "Height-{3y}"),
    L("Width-{3x}", "{2y}"),
    L("{1x}", "{2y}"),
    L("{1x}", "{1y}"),
    L("Width", "{c}"),
    L("{1x}", "Height-{1y}"),
    L("{1x}", "Height-{2y}"),
    L("Width-{3x}", "Height-{2y}"),
    L("Width-{3x}", "{3y}"),
    L("{3x}", "{3y}"),
    L("{3x}", "Height-{2y}"),
    L("Width-{1x}", "Height-{2y}"),
    L("Width-{1x}", "Height-{1y}"),
    L("0", "{c}"),
])];

/// Left-Right-Up Arrow: three arms meeting low in the box. Handle 1 the head's half width and base, 2 the arm's half width and the lower arm's height.
pub(super) static LEFT_RIGHT_UP: [Rows; 1] = [filled(&[
    M("0", "{2y}-Height*0.1"),
    L("Width-{1y}", "{2y}+Height*0.067"),
    L("Width-{1y}", "{2y}"),
    L("{2x}", "{2y}"),
    L("{2x}", "{1y}"),
    L("{1x}", "{1y}"),
    L("Width*0.5", "Height"),
    L("Width-{1x}", "{1y}"),
    L("Width-{2x}", "{1y}"),
    L("Width-{2x}", "{2y}"),
    L("{1y}", "{2y}"),
    L("{1y}", "{2y}+Height*0.067"),
    L("Width", "{2y}-Height*0.1"),
    L("{1y}", "0"),
    L("{1y}", "{2y}-Height*0.267"),
    L("Width-{1y}", "{2y}-Height*0.267"),
    L("Width-{1y}", "0"),
    L("0", "{2y}-Height*0.1"),
])];

/// Bent Arrow: up from the bottom left and curving to point right (its points at the tail and the head).
pub(super) static BENT: [Rows; 1] = [filled(&[
    M("0", "0"),
    L("0", "{1y}*0.4"),
    A("{2x}", "{2y}", "Width*0.2", "{2y}*0.88"),
    L("{2x}", "Height"),
    L("Width", "Height*0.833"),
    L("{2x}", "{2y}-Height*0.167"),
    L("{2x}", "{2y}-Height*0.05"),
    A("{3x}", "{1y}*0.4", "{3x}+Width*0.15", "{2y}*0.62"),
    L("{3x}", "0"),
    L("0", "0"),
])];

/// Sharp Bent Arrow: right-angled, its head at the top. `User.DblArrow` true gives it a head at the tail too.
pub(super) static SHARP_BENT: [Rows; 2] = [
    when(
        true,
        "User.DblArrow",
        &[
            M("0", "0"),
            L("0", "{2y}"),
            L("{1x}", "{2y}"),
            L("{1x}", "{1y}"),
            L("{1x}-Width*0.167", "{1y}"),
            L("Width*0.833", "Height"),
            L("Width", "{1y}"),
            L("{2x}", "{1y}"),
            L("{2x}", "0"),
            L("0", "0"),
        ],
    ),
    when(
        true,
        "NOT(User.DblArrow)",
        &[
            M("0", "Height*0.083"),
            L("Width*0.167", "Height*0.25"),
            L("Width*0.167", "{2y}"),
            L("{1x}", "{2y}"),
            L("{1x}", "{1y}"),
            L("{1x}-Width*0.167", "{1y}"),
            L("Width*0.833", "Height"),
            L("Width", "{1y}"),
            L("{2x}", "{1y}"),
            L("{2x}", "0"),
            L("Width*0.167", "0"),
            L("0", "Height*0.083"),
        ],
    ),
];

/// U-Turn Arrow: up, over and down, pointing back. Handle 1 the top's shape, 2 the outer width, 3 the inner leg, 4 the head's base.
pub(super) static U_TURN: [Rows; 1] = [filled(&[
    M("0", "0"),
    L("0", "{c}"),
    A("{2x}+Width*0.333", "{c}", "{1x}", "{1y}"),
    L("{2x}+Width*0.333", "{4y}+Height*0.167"),
    L("Width", "{4y}+Height*0.167"),
    L("{4x}", "{4y}"),
    L("{2x}", "{4y}+Height*0.167"),
    L("{2x}", "{c}"),
    A("{3x}", "{c}", "{1x}", "{1y}-Height*0.333"),
    L("{3x}", "0"),
    L("0", "0"),
])];

/// Curved Right Arrow: a curve bowing out to the left, pointing right; its shadow side a second part.
pub(super) static CURVED_RIGHT: [Rows; 2] = [
    filled(&[
        M("{1x}", "Height*0.917"),
        L("{1x}", "Height"),
        L("Width", "{2y}"),
        L("{1x}", "{1y}"),
        L("{1x}", "{1y}+Height*0.083"),
        A("0", "Height*0.5", "Width*0.2", "Height*0.46"),
        A("{1x}", "Height*0.917", "Width*0.2", "Height*0.84"),
    ]),
    filled(&[
        M("0", "Height*0.5"),
        A("Width", "Height*0.167", "Width*0.35", "Height*0.18"),
        L("Width", "0"),
        A("0", "Height*0.5", "Width*0.18", "Height*0.1"),
    ]),
];

/// Curved Left Arrow: the mirror of Curved Right Arrow.
pub(super) static CURVED_LEFT: [Rows; 2] = [
    filled(&[
        M("{1x}", "Height*0.917"),
        L("{1x}", "Height"),
        L("0", "{2y}"),
        L("{1x}", "{1y}"),
        L("{1x}", "{1y}+Height*0.083"),
        A("Width", "Height*0.5", "Width*0.8", "Height*0.46"),
        A("{1x}", "Height*0.917", "Width*0.8", "Height*0.84"),
    ]),
    filled(&[
        M("Width", "Height*0.5"),
        A("0", "Height*0.167", "Width*0.65", "Height*0.18"),
        L("0", "0"),
        A("Width", "Height*0.5", "Width*0.82", "Height*0.1"),
    ]),
];

/// Circular Arrow: a band round a circle with a head at one end. Handle 1 where the head sits, 2 where the band starts, 3 its width.
pub(super) static CIRCULAR: [Rows; 1] = [filled(&[
    M("{2x}", "{2y}"),
    A("Width*0.5", "Height", "Width*0.2", "Height*0.86"),
    A("Width", "Height*0.5", "Width*0.86", "Height*0.86"),
    A("{3x}+Width*0.05", "{1y}", "Width*0.96", "Height*0.34"),
    L("Width*0.9", "Height*0.28"),
    L("{1x}", "{1y}-Height*0.12"),
    L("Width*0.62", "{1y}+Height*0.06"),
    L("{3x}-Width*0.05", "{1y}"),
    A("Width*0.5", "Height*0.8", "Width*0.74", "Height*0.74"),
    A("{2x}+Width*0.2", "{2y}", "Width*0.28", "Height*0.72"),
    L("{2x}", "{2y}"),
])];

/// A closed figure through `points`.
const fn filled(points: &'static [super::controls::Row]) -> Rows {
    Rows { fill: true, no_show: "", rows: points }
}

/// A stroke through `points`.
const fn stroke(points: &'static [super::controls::Row]) -> Rows {
    Rows { fill: false, no_show: "", rows: points }
}

const fn when(fill: bool, no_show: &'static str, points: &'static [super::controls::Row]) -> Rows {
    Rows { fill, no_show, rows: points }
}
