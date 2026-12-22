//! The figures of the Basic Flowchart masters that follow: each outline is DiaCraft's own, drawn from the words of the spec's "own look"
//! (M18), with its connection points (M7) and its text block (M6) as shares of the box. A slant or a round end is a share of the height, so that widening a symbol keeps its angles; a bow or an inset that a
//! connection point sits on is a share of the width, so that the point stays on the outline.

use super::{BOX, H, W, Z, arc, half, ln, mv, open, solid, text, x, y};
use crate::stencil::{Flag, PathSpec, Point, TextBox, fh, fw, mix, pc};

// ---- the points, in the order of the spec's M7 -------------------------------------------------------------------------------------------

/// Left, right, bottom, top: the order of M7 for most of the stencil.
pub(super) static SIDE_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(1.0, 0.5, 1.0, 0.0), at(0.5, 0.0, 0.0, -1.0), at(0.5, 1.0, 0.0, 1.0)];
/// Left, right, top, bottom: the Decision's.
pub(super) static DECISION_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(1.0, 0.5, 1.0, 0.0), at(0.5, 1.0, 0.0, 1.0), at(0.5, 0.0, 0.0, -1.0)];
/// Bottom, top, left, right: Start/End's.
pub(super) static END_POINTS: [Point; 4] = [at(0.5, 0.0, 0.0, -1.0), at(0.5, 1.0, 0.0, 1.0), at(0.0, 0.5, -1.0, 0.0), at(1.0, 0.5, 1.0, 0.0)];
/// The Document's: the bottom point sits on the wave, an eighth up.
pub(super) static DOCUMENT_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(1.0, 0.5, 1.0, 0.0), at(0.5, 1.0, 0.0, 1.0), at(0.5, 0.125, 0.0, -1.0)];
/// The On-Page Reference's: left, bottom, right, top.
pub(super) static ON_PAGE_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(0.5, 0.0, 0.0, -1.0), at(1.0, 0.5, 1.0, 0.0), at(0.5, 1.0, 0.0, 1.0)];
/// The Off-Page Reference's: top, right, bottom, left, each holding the inward direction the spec records (M7).
pub(super) static OFF_PAGE_POINTS: [Point; 4] = [at(0.5, 1.0, 0.0, -1.0), at(1.0, 0.5, -1.0, 0.0), at(0.5, 0.0, 0.0, 1.0), at(0.0, 0.5, 1.0, 0.0)];

/// The Database's five: the fourth stands 0.075 of the width outside the box.
pub(super) static DATABASE_POINTS: [Point; 5] =
    [at(0.0, 0.5, -1.0, 0.0), at(0.5, 1.0, 0.0, 1.0), at(0.5, 0.0, 0.0, -1.0), at(1.075, 0.5, 1.0, 0.0), at(1.0, 0.5, 1.0, 0.0)];

/// External Data's: the right one on the inward bow.
pub(super) static EXTERNAL_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(0.5, 1.0, 0.0, 1.0), at(0.5, 0.0, 0.0, -1.0), at(0.925, 0.5, 1.0, 0.0)];
/// Custom 1's: the top one in the V.
pub(super) static DIP_POINTS: [Point; 4] = [at(0.0, 0.5, -1.0, 0.0), at(1.0, 0.5, 1.0, 0.0), at(0.5, 0.0, 0.0, -1.0), at(0.5, 0.8, 0.0, 1.0)];
/// Custom 2's: the side ones on the inward bows.
pub(super) static WAIST_POINTS: [Point; 4] = [at(0.12, 0.5, -1.0, 0.0), at(0.88, 0.5, 1.0, 0.0), at(0.5, 0.0, 0.0, -1.0), at(0.5, 1.0, 0.0, 1.0)];

// ---- text blocks (M6) ----------------------------------------------------------------------------------------------------------------------

pub(super) const DECISION_TEXT: TextBox = text(0.0835, 0.125, 0.833, 0.75);
pub(super) const DATA_TEXT: TextBox = text(0.1665, 0.0, 0.667, 1.0);
pub(super) const UPPER_TEXT: TextBox = text(0.0, 0.25, 1.0, 0.75);
pub(super) const BANDS_TEXT: TextBox = text(0.12, 0.0, 0.76, 1.0);
pub(super) const BODY_TEXT: TextBox = text(0.075, 0.0, 0.85, 1.0);
/// Custom 1 and Custom 3 hold their text from the bottom edge (M6: the pin at 0 of the height).
pub(super) const LOW_TEXT: TextBox = text(0.0, 0.0, 1.0, 0.6);
pub(super) const CUT_TEXT: TextBox = text(0.12, 0.0, 0.76, 1.0);
pub(super) const NARROW_TEXT: TextBox = text(0.24, 0.0, 0.52, 1.0);

// ---- the figures ---------------------------------------------------------------------------------------------------------------------------

/// The wave of a document: its bottom edge starts an eighth up at the right corner, dips to the bottom and comes back up to a crest a quarter up, so that the middle of the edge is an eighth up.
const WAVE: crate::stencil::Co = fh(0.125);

pub(super) const DOCUMENT: PathSpec =
    solid(&[mv(Z, WAVE), ln(Z, H), ln(W, H), ln(W, WAVE), arc((x(0.5), WAVE), (x(0.75), Z)), arc((Z, WAVE), (x(0.25), y(0.25)))]);

/// The depth of a horizontal cylinder's ends: an eighth of the height.
const END: crate::stencil::Co = fh(0.125);
/// `Width` less the depth of an end.
const END_AT_RIGHT: crate::stencil::Co = mix(1.0, -0.125);

/// A cylinder lying on its side: a curved left end, straight top and bottom, and a right end whose rim is seen ([`DATABASE_RIM`]).
pub(super) const DATABASE_BODY: PathSpec = solid(&[
    mv(END, H),
    ln(END_AT_RIGHT, H),
    half((END_AT_RIGHT, Z), (W, y(0.5)), END, y(0.5)),
    ln(END, Z),
    half((END, H), (Z, y(0.5)), END, y(0.5)),
]);

/// The near half of the right end.
pub(super) const DATABASE_RIM: PathSpec = open(&[mv(END_AT_RIGHT, H), half((END_AT_RIGHT, Z), (mix(1.0, -0.25), y(0.5)), END, y(0.5))]);

/// Stored data: the left end bowed outward and the right end bowed inward to 0.925 of the width.
pub(super) const EXTERNAL: PathSpec = solid(&[
    mv(x(0.075), H),
    ln(W, H),
    half((W, Z), (x(0.925), y(0.5)), x(0.075), y(0.5)),
    ln(x(0.075), Z),
    half((x(0.075), H), (Z, y(0.5)), x(0.075), y(0.5)),
]);

/// A rectangle whose top edge dips in a shallow V to 0.8 of the height at its middle.
pub(super) const DIP: PathSpec = solid(&[mv(Z, Z), ln(W, Z), ln(W, H), ln(x(0.5), y(0.8)), ln(Z, H), ln(Z, Z)]);

/// A box whose left and right sides bow inward to 0.12 and 0.88 of the width.
pub(super) const WAIST: PathSpec =
    solid(&[mv(Z, H), ln(W, H), half((W, Z), (x(0.88), y(0.5)), x(0.12), y(0.5)), ln(Z, Z), half((Z, H), (x(0.12), y(0.5)), x(0.12), y(0.5))]);

/// A rectangle with its top-right corner cut off at 45 degrees, a fifth of the height deep.
pub(super) const CUT: PathSpec = solid(&[mv(Z, Z), ln(W, Z), ln(W, y(0.8)), ln(mix(1.0, -0.2), H), ln(Z, H), ln(Z, Z)]);

/// A rectangle with a band across its top, a fifth of the height deep.
pub(super) const BAND_PATHS: [PathSpec; 2] = [BOX, open(&[mv(Z, y(0.8)), ln(W, y(0.8))])];

/// The Off-Page Reference's four forms, `User.ShapeAppearance` 1 to 4: a home-plate pentagon pointing down (outgoing), one pointing up (incoming), a circle and a block arrow pointing down.
pub(in crate::stencil) static OFF_PAGE_PATHS: [PathSpec; 4] = [
    form("User.ShapeAppearance<>1", &[mv(Z, H), ln(W, H), ln(W, y(0.4)), ln(x(0.5), Z), ln(Z, y(0.4)), ln(Z, H)]),
    form("User.ShapeAppearance<>2", &[mv(Z, Z), ln(W, Z), ln(W, y(0.6)), ln(x(0.5), H), ln(Z, y(0.6)), ln(Z, Z)]),
    form("User.ShapeAppearance<>3", &[crate::stencil::Seg::Ellipse]),
    form(
        "User.ShapeAppearance<>4",
        &[mv(x(0.25), H), ln(x(0.75), H), ln(x(0.75), y(0.5)), ln(W, y(0.5)), ln(x(0.5), Z), ln(Z, y(0.5)), ln(x(0.25), y(0.5)), ln(x(0.25), H)],
    ),
];

/// A connection point at the shares `(fx, fy)` of the box, leaving along `(dx, dy)`.
const fn at(fx: f64, fy: f64, dx: f64, dy: f64) -> Point {
    pc(fw(fx), fh(fy), dx, dy)
}

// ---- the Off-page Reference's three forms, each its own figure (M18) -----------------------------------------------------------------

/// A path shown only where `no_show` is false.
const fn form(no_show: &'static str, segs: &'static [crate::stencil::Seg]) -> PathSpec {
    PathSpec { fill: true, segs, no_show: Flag::Formula(no_show), no_line: Flag::Off }
}
