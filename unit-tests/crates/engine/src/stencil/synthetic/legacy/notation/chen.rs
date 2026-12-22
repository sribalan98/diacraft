//! The first batch's chen masters as they were before the spec's figures took their ids: test-only copies under ids, names
//! and a series of their own (`legacy.chen.<id>`, series 906), for the tests whose subject is an operation on such a shape (compartments that follow their text, a group, a
//! connector glued to its points) rather than the master itself (`synthetic::legacy`).
#![allow(dead_code, reason = "a copy of a first-batch module: what its masters do not read is kept as it was")]
use crate::stencil::kit::{self, GRID3, RING8, TIPS4};
use crate::stencil::{CharRow, Co, ConnectorLook, Dress, Flag, LineEnd, MasterSpec, More, Outline, PathSpec, Route, Seg, TextBox, fh, fr, fw};

/// The series of the stencil's masters in their GUIDs (`D1AC0015-...`).
const SERIES: u16 = 906;

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);
/// How far inside the outline a second outline lies: 0.06 inch, or a quarter of the shorter side on a box smaller than a quarter of an inch (the corner radius's rule), so that it never turns
/// inside out.
const GAP: Co = fr(0.06, 1.0);
/// The far side of a second outline: the width and the height less the gap.
const IN_W: Co = W.plus(fr(0.06, -1.0));
const IN_H: Co = H.plus(fr(0.06, -1.0));

/// The text box of a diamond: three fifths as wide and as tall as it, in the middle. A line of text is as wide as the diamond is there (a line 0.17 inch tall has a chord of four fifths of the
/// width), and two short lines fit, so a label wraps at its words and not in the middle of one.
const DIAMOND_TEXT: TextBox = TextBox { x: 0.2, y: 0.2, w: 0.6, h: 0.6 };
/// The text box of the identifying relationship's inner diamond (0.83 of the outer one about the centre): half as wide and two fifths as tall.
const INNER_DIAMOND_TEXT: TextBox = TextBox { x: 0.25, y: 0.3, w: 0.5, h: 0.4 };

/// The rectangle of an entity: the whole box.
const BOX: [Seg; 5] = [Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)];
/// The weak entity's second rectangle, inside the first.
const INNER_BOX: [Seg; 5] = [Seg::Move(GAP, GAP), Seg::Line(IN_W, GAP), Seg::Line(IN_W, IN_H), Seg::Line(GAP, IN_H), Seg::Line(GAP, GAP)];
/// A diamond that fills the box.
const DIAMOND: [Seg; 5] = [Seg::Move(fw(0.5), Z), Seg::Line(W, fh(0.5)), Seg::Line(fw(0.5), H), Seg::Line(Z, fh(0.5)), Seg::Line(fw(0.5), Z)];

/// The same diamond as 0.83 of itself about the centre: the identifying relationship's second diamond.
const INNER_DIAMOND: [Seg; 5] = [
    Seg::Move(fw(0.5), fh(0.085)),
    Seg::Line(fw(0.915), fh(0.5)),
    Seg::Line(fw(0.5), fh(0.915)),
    Seg::Line(fw(0.085), fh(0.5)),
    Seg::Line(fw(0.5), fh(0.085)),
];

/// The ellipse that fills the box.
const OVAL: [Seg; 1] = [Seg::Ellipse];

/// The multivalued attribute's second oval: two half-ellipses, the gap inside the first.
const INNER_OVAL: [Seg; 3] = [
    Seg::Move(GAP, fh(0.5)),
    Seg::Half { to: (IN_W, fh(0.5)), via: (fw(0.5), IN_H), rx: fw(0.5).plus(fr(0.06, -1.0)), ry: fh(0.5).plus(fr(0.06, -1.0)) },
    Seg::Half { to: (GAP, fh(0.5)), via: (fw(0.5), GAP), rx: fw(0.5).plus(fr(0.06, -1.0)), ry: fh(0.5).plus(fr(0.06, -1.0)) },
];

static WEAK_ENTITY: [PathSpec; 2] = [path(true, &BOX), path(false, &INNER_BOX)];
/// The associative entity's rectangle and the diamond inscribed in it.
static ASSOCIATIVE_ENTITY: [PathSpec; 2] = [path(true, &BOX), path(false, &DIAMOND)];
static IDENTIFYING_RELATIONSHIP: [PathSpec; 2] = [path(true, &DIAMOND), path(false, &INNER_DIAMOND)];
static MULTIVALUED_ATTRIBUTE: [PathSpec; 2] = [path(true, &OVAL), path(false, &INNER_OVAL)];

/// The key attribute's text is underlined: bit 4 of the style of its first `Character` row, at the size the style gives (12 points), so that what is typed takes it. People join it (`ObjType` 1).
static KEY_DRESS: Dress = Dress { chars: &[CharRow { size_pt: 12.0, style: 4, color: None }], obj_type: Some(1), ..Dress::PLACEABLE };
static KEY_MORE: More = More { dress: Some(&KEY_DRESS), hidden: false, brings: &[] };
/// The derived attribute's line is dotted (pattern 3): its own cell, a formula of no cell, which a format a person applies replaces as it replaces any.
static DERIVED_DRESS: Dress = Dress { line_pattern: Some(Flag::Formula("3")), ..Dress::PLACEABLE };
static DERIVED_MORE: More = More { dress: Some(&DERIVED_DRESS), hidden: false, brings: &[] };

/// The link: straight, solid, with no ends.
const LINK: ConnectorLook = ConnectorLook { route: Route::Straight, ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

/// The double line of total participation: `CompoundType` 1 at 3 points, so that each band is a point wide with a point between them.
const TOTAL_PARTICIPATION: ConnectorLook =
    ConnectorLook { route: Route::Straight, weight_pt: Some(3.0), compound: Some(1), ..ConnectorLook::plain(LineEnd::None, LineEnd::None) };

pub(in crate::stencil::synthetic) static MASTERS: [MasterSpec; 11] = [
    MasterSpec {
        identity: (SERIES, 1),
        id: "legacy.chen.entity",
        name: "Legacy Entity",
        width: 1.4,
        height: 0.7,
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &GRID3,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 2),
        id: "legacy.chen.relationship",
        name: "Legacy Relationship",
        width: 1.4,
        height: 0.8,
        outline: Outline::Code { build: kit::diamond, text: DIAMOND_TEXT },
        points: &TIPS4,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 3),
        id: "legacy.chen.attribute",
        name: "Legacy Attribute",
        width: 1.2,
        height: 0.6,
        outline: Outline::Ellipse,
        points: &RING8,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 4),
        id: "legacy.chen.key-attribute",
        name: "Legacy Key Attribute",
        width: 1.2,
        height: 0.6,
        outline: Outline::Ellipse,
        points: &RING8,
        more: &KEY_MORE,
    },
    MasterSpec {
        identity: (SERIES, 5),
        id: "legacy.chen.weak-entity",
        name: "Legacy Weak Entity",
        width: 1.4,
        height: 0.7,
        outline: Outline::Paths { paths: &WEAK_ENTITY, text: TextBox::FULL },
        points: &GRID3,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 6),
        id: "legacy.chen.associative-entity",
        name: "Legacy Associative Entity",
        width: 2.0,
        height: 1.0,
        outline: Outline::Paths { paths: &ASSOCIATIVE_ENTITY, text: DIAMOND_TEXT },
        points: &GRID3,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 7),
        id: "legacy.chen.identifying-relationship",
        name: "Legacy Identifying Relationship",
        width: 1.4,
        height: 0.8,
        outline: Outline::Paths { paths: &IDENTIFYING_RELATIONSHIP, text: INNER_DIAMOND_TEXT },
        points: &TIPS4,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 8),
        id: "legacy.chen.multivalued-attribute",
        name: "Legacy Multivalued Attribute",
        width: 1.2,
        height: 0.6,
        outline: Outline::Paths { paths: &MULTIVALUED_ATTRIBUTE, text: TextBox::FULL },
        points: &RING8,
        more: &More::PLACEABLE,
    },
    MasterSpec {
        identity: (SERIES, 9),
        id: "legacy.chen.derived-attribute",
        name: "Legacy Derived Attribute",
        width: 1.2,
        height: 0.6,
        outline: Outline::Ellipse,
        points: &RING8,
        more: &DERIVED_MORE,
    },
    MasterSpec {
        identity: (SERIES, 10),
        id: "legacy.chen.link",
        name: "Legacy Link",
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(LINK),
        points: &[],
        more: &More::NONE,
    },
    MasterSpec {
        identity: (SERIES, 11),
        id: "legacy.chen.total-participation",
        name: "Legacy Total Participation",
        width: 1.5,
        height: 0.0,
        outline: Outline::Connector(TOTAL_PARTICIPATION),
        points: &[],
        more: &More::NONE,
    },
];

/// A path of straight sides, no show flag and no line flag.
const fn path(fill: bool, segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill, segs, no_show: Flag::Off, no_line: Flag::Off }
}
