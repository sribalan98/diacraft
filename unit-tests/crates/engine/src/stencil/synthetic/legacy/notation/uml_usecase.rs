//! The first batch's uml-usecase masters as they were before the spec's figures took their ids: test-only copies under ids, names
//! and a series of their own (`legacy.uml-usecase.<id>`, series 902), for the tests whose subject is an operation on such a shape (compartments that follow their text, a group, a
//! connector glued to its points) rather than the master itself (`synthetic::legacy`).
#![allow(dead_code, reason = "a copy of a first-batch module: what its masters do not read is kept as it was")]
use super::uml_class::NOTE_MORE;
use crate::stencil::container::Side;
use crate::stencil::dress::{CellSet, RowCell};
use crate::stencil::kit::{self, GRID3, RING8};
use crate::stencil::{CharRow, ConnectorLook, Dress, LineEnd, MasterSpec, More, Outline, Point, Role, Route, TextBox, TextSpec, pt};

/// The GUID series of this stencil's masters.
const SERIES: u16 = 902;

/// 10 point plain type.
const PLAIN: [CharRow; 1] = [CharRow { size_pt: 10.0, style: 0, color: None }];
/// 10 point bold type: the subject's name.
const BOLD: [CharRow; 1] = [CharRow { size_pt: 10.0, style: 1, color: None }];
/// 9 point plain type: a line's keyword.
const SMALL: [CharRow; 1] = [CharRow { size_pt: 9.0, style: 0, color: None }];

/// Flush left (`HorzAlign` 0 of the first paragraph).
const LEFT: RowCell = RowCell { section: "Paragraph", ix: 0, cell: "HorzAlign", set: CellSet::Number(0.0) };

static ACTOR_DRESS: Dress = Dress { text: TextSpec::Plain("Actor"), chars: &PLAIN, obj_type: Some(1), ..Dress::NONE };
static ACTOR_MORE: More = More { dress: Some(&ACTOR_DRESS), hidden: false, brings: &[] };

/// The top of the head, both hands and both feet of the kit's stick figure, each facing away from it.
static ACTOR_POINTS: [Point; 5] =
    [pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.62, -1.0, 0.0), pt(1.0, 0.62, 1.0, 0.0), pt(0.0, 0.0, 0.0, -1.0), pt(1.0, 0.0, 0.0, -1.0)];

static USE_CASE_DRESS: Dress = Dress { text: TextSpec::Plain("Use Case"), chars: &PLAIN, obj_type: Some(1), ..Dress::NONE };
static USE_CASE_MORE: More = More { dress: Some(&USE_CASE_DRESS), hidden: false, brings: &[] };

/// The subject's name is typed at the top left of its box, and the box is a container with its margin all round.
static SUBJECT_DRESS: Dress = Dress {
    text: TextSpec::Plain("Subject"),
    chars: &BOLD,
    rows: &[LEFT],
    locks: &[("VerticalAlign", 0.0)],
    obj_type: Some(1),
    role: Role::Container { heading: Side::Top, margin_in: 0.25 },
    ..Dress::NONE
};

static SUBJECT_MORE: More = More { dress: Some(&SUBJECT_DRESS), hidden: false, brings: &[] };

/// A keyword over a line: `«include»` and `«extend»`, in small plain type.
static INCLUDE_DRESS: Dress = Dress { text: TextSpec::Plain("\u{ab}include\u{bb}"), chars: &SMALL, ..Dress::NONE };
static EXTEND_DRESS: Dress = Dress { text: TextSpec::Plain("\u{ab}extend\u{bb}"), chars: &SMALL, ..Dress::NONE };
static INCLUDE_MORE: More = More { dress: Some(&INCLUDE_DRESS), hidden: false, brings: &[] };
static EXTEND_MORE: More = More { dress: Some(&EXTEND_DRESS), hidden: false, brings: &[] };

/// The masters in the order the Shapes window lists them: the first four that are no lines are the Quick Shapes.
pub(in crate::stencil::synthetic) static MASTERS: [MasterSpec; 9] = [
    MasterSpec {
        id: "legacy.uml-usecase.actor",
        name: "Legacy Actor",
        width: 0.5,
        height: 1.0,
        identity: (SERIES, 1),
        outline: Outline::Code { build: kit::stick_figure, text: kit::LABEL_BELOW },
        points: &ACTOR_POINTS,
        more: &ACTOR_MORE,
    },
    MasterSpec {
        id: "legacy.uml-usecase.use-case",
        name: "Legacy Use Case",
        width: 1.6,
        height: 0.8,
        identity: (SERIES, 2),
        outline: Outline::Ellipse,
        points: &RING8,
        more: &USE_CASE_MORE,
    },
    MasterSpec {
        id: "legacy.uml-usecase.subject",
        name: "Legacy Subject",
        width: 3.0,
        height: 4.0,
        identity: (SERIES, 3),
        outline: Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
        points: &GRID3,
        more: &SUBJECT_MORE,
    },
    MasterSpec {
        id: "legacy.uml-usecase.note",
        name: "Legacy Note",
        width: 1.4,
        height: 0.8,
        identity: (SERIES, 4),
        outline: Outline::Code { build: kit::note, text: TextBox::FULL },
        points: &kit::SIDES,
        more: &NOTE_MORE,
    },
    line("legacy.uml-usecase.association", "Legacy Association", 5, straight(LineEnd::None, LineEnd::None, 1), &More::NONE),
    line("legacy.uml-usecase.include", "Legacy Include", 6, straight(LineEnd::None, LineEnd::Number(3), 2), &INCLUDE_MORE),
    line("legacy.uml-usecase.extend", "Legacy Extend", 7, straight(LineEnd::None, LineEnd::Number(3), 2), &EXTEND_MORE),
    line("legacy.uml-usecase.generalization", "Legacy Generalization", 8, straight(LineEnd::None, LineEnd::Number(16), 1), &More::NONE),
    line("legacy.uml-usecase.note-link", "Legacy Note Link", 9, straight(LineEnd::None, LineEnd::None, 2), &More::NONE),
];

/// A straight line with these ends.
const fn straight(begin: LineEnd, end: LineEnd, pattern: u8) -> ConnectorLook {
    ConnectorLook { begin, end, pattern, guard_pattern: false, route: Route::Straight, weight_pt: None, compound: None }
}

const fn line(id: &'static str, name: &'static str, ordinal: u16, look: ConnectorLook, more: &'static More) -> MasterSpec {
    MasterSpec { id, name, width: 1.5, height: 0.0, identity: (SERIES, ordinal), outline: Outline::Connector(look), points: &[], more }
}
