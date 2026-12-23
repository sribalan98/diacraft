//! The Cross-Functional Flowchart stencil: the Swimlane and the Separator, each
//! horizontal and vertical, which the Shapes window lists and the template opens beside the flowchart shapes, and the three hidden parts of a
//! structure (CFF Container, Swimlane List, Phase List). A drop of a Swimlane or a Separator makes, extends or splits a structure (in
//! `docs/commands/containers.md`; `cmd/containers/swimlane.rs`, `draw/container/swimlane.rs`): the outlines here are the pictures the window shows,
//! and what a hidden part dropped by its id is. Nothing is traced from another application's stencil. The lanes, the separators and the lists hold
//! `ObjType` 4 and the frame 1 (item 2); every part refuses dynamic glue (`GlueType` 8) and holds no turn (`LockRotate` 1).

use crate::stencil::meta::{Catalog, Points, Sizes, UserRow, UserValue, mm};
use crate::stencil::{CharRow, Co, Dress, Flag, MasterSpec, More, Outline, PathSpec, Point, Seg, TextBox, fh, fk, fw, pc};

macro_rules! outline {
    ($name:ident: $($segs:expr),+) => {
        const $name: Outline = Outline::Paths {
            paths: &[$(PathSpec { fill: false, segs: $segs, no_show: Flag::Off, no_line: Flag::Off }),+],
            text: TextBox::FULL,
        };
    };
}

/// Fifteen points along the bottom and fifteen along the top of the frame, at the sixteenths of its width (M7).
macro_rules! sixteenths {
    ($($k:literal),+) => {
        [$(pc(fw($k as f64 / 16.0), fh(0.0), 0.0, -1.0)),+, $(pc(fw($k as f64 / 16.0), fh(1.0), 0.0, 1.0)),+]
    };
}

const Z: Co = fw(0.0);
const W: Co = fw(1.0);
const H: Co = fh(1.0);

/// The heading strip of a lane and the title strip of the frame in the pictures: 10 mm.
const STRIP: Co = fk(10.0 / 25.4);

/// The id of the stencil.
pub const ID: &str = "cross-functional";
/// The ids of the masters: the Swimlane and the Separator (the horizontal ones keep the ids they had), their vertical forms, and the hidden parts of a structure.
pub const SWIMLANE: &str = "xfunc.swimlane";
pub(crate) const SWIMLANE_VERTICAL: &str = "xfunc.swimlane-vertical";
pub const SEPARATOR: &str = "xfunc.separator";
const SEPARATOR_VERTICAL: &str = "xfunc.separator-vertical";
const FRAME_PART: &str = "xfunc.frame";
const LANE_LIST_PART: &str = "xfunc.lane-list";
const PHASE_LIST_PART: &str = "xfunc.phase-list";

/// The names of the vertical forms and of the hidden parts (`names::in_table`).
pub(in crate::stencil) const NAMES: [(&str, &str); 5] = [
    (SWIMLANE_VERTICAL, "Swimlane (vertical)"),
    (SEPARATOR_VERTICAL, "Separator (vertical)"),
    (FRAME_PART, "CFF Container"),
    (LANE_LIST_PART, "Swimlane List"),
    (PHASE_LIST_PART, "Phase List"),
];

const BOX: &[Seg] = &[Seg::Move(Z, Z), Seg::Line(W, Z), Seg::Line(W, H), Seg::Line(Z, H), Seg::Line(Z, Z)];

// A lane's box and the line under its heading strip: at its left end, or across its top; the frame's has the title strip across its top as well.
outline!(LANE_PICTURE: BOX, &[Seg::Move(STRIP, Z), Seg::Line(STRIP, H)]);
outline!(COLUMN_PICTURE: BOX, &[Seg::Move(Z, H.plus(fk(-10.0 / 25.4))), Seg::Line(W, H.plus(fk(-10.0 / 25.4)))]);

// A separator is a line down or across the lanes.
outline!(UPRIGHT_LINE: &[Seg::Move(Z, Z), Seg::Line(Z, H)]);
outline!(LEVEL_LINE: &[Seg::Move(Z, Z), Seg::Line(W, Z)]);

// A list draws nothing: its box is where it stands.
outline!(LIST_BOX: BOX);

pub(in crate::stencil) static FRAME_POINTS: [Point; 30] = sixteenths!(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);

const PART_LOCKS: &[(&str, f64)] = &[("GlueType", 8.0), ("LockRotate", 1.0), ("LockGroup", 1.0), ("LockCalcWH", 1.0)];

const FRAME_LOCKS: &[(&str, f64)] =
    &[("GlueType", 8.0), ("LockWidth", 1.0), ("LockHeight", 1.0), ("LockRotate", 1.0), ("LockGroup", 1.0), ("LockCalcWH", 1.0)];

static LANE_DRESS: Dress = dress(0.75, 4, PART_LOCKS);
static SEPARATOR_DRESS: Dress = dress(1.0, 4, PART_LOCKS);
static FRAME_DRESS: Dress = dress(0.75, 1, FRAME_LOCKS);
static LIST_DRESS: Dress = Dress { line_pattern: Some(Flag::Off), ..dress(0.75, 4, PART_LOCKS) };

static LANE_MORE: More = More { dress: Some(&LANE_DRESS), hidden: false, brings: &[] };
static SEPARATOR_MORE: More = More { dress: Some(&SEPARATOR_DRESS), hidden: false, brings: &[] };
static FRAME_MORE: More = More { dress: Some(&FRAME_DRESS), hidden: true, brings: &[] };
static LIST_MORE: More = More { dress: Some(&LIST_DRESS), hidden: true, brings: &[] };

/// In the specification's order. The ordinals are the masters' identities: the Swimlane and the Separator keep theirs.
pub(in crate::stencil) static MASTERS: [MasterSpec; 7] = [
    master(SWIMLANE, crate::stencil::names::master(SWIMLANE), 1, (197.3, 30.0), LANE_PICTURE, &LANE_MORE),
    master(SWIMLANE_VERTICAL, crate::stencil::names::in_table(&NAMES, SWIMLANE_VERTICAL), 3, (45.0, 274.3), COLUMN_PICTURE, &LANE_MORE),
    master(SEPARATOR, crate::stencil::names::master(SEPARATOR), 2, (0.0, 100.0), UPRIGHT_LINE, &SEPARATOR_MORE),
    master(SEPARATOR_VERTICAL, crate::stencil::names::in_table(&NAMES, SEPARATOR_VERTICAL), 4, (100.0, 0.0), LEVEL_LINE, &SEPARATOR_MORE),
    MasterSpec {
        points: &FRAME_POINTS,
        ..master(FRAME_PART, crate::stencil::names::in_table(&NAMES, FRAME_PART), 5, (150.0, 100.0), COLUMN_PICTURE, &FRAME_MORE)
    },
    master(LANE_LIST_PART, crate::stencil::names::in_table(&NAMES, LANE_LIST_PART), 6, (125.0, 100.0), LIST_BOX, &LIST_MORE),
    master(PHASE_LIST_PART, crate::stencil::names::in_table(&NAMES, PHASE_LIST_PART), 7, (100.0, 150.0), LIST_BOX, &LIST_MORE),
];

/// A margin or a height of 7.5, 10 or 5 mm, which a drop beyond the range of eight of the page's scale takes times the ratio.
const MARGIN: &str = "7.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)";
const HEADING: &str = "10 mm*IF(DropOnPageScale>0,DropOnPageScale,1)";
const PHASE_HEADING: &str = "5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)";

const EXCLUDED: &str = "CFF Container;CFF List;Swimlane;Phase;NonCFF";
const STENCIL_FILE: &str = "xfunc_m.vss";

static LANE_USER: [UserRow; 22] = lane_user("1");
static COLUMN_USER: [UserRow; 22] = lane_user("0");
static SEPARATOR_USER: [UserRow; 18] = separator_user("0");
static SEPARATOR_VERTICAL_USER: [UserRow; 18] = separator_user("2");

static FRAME_USER: [UserRow; 30] = [
    text("msvShapeCategories", "CFF Container;DoNotContain"),
    text("msvStructureType", "Container"),
    number("msvSDContainerMargin", "0"),
    number("msvSDContainerResize", "2"),
    number("msvSDContainerNoHighlight", "TRUE"),
    number("msvSDContainerNoRibbon", "TRUE"),
    number("msvSDContainerStyle", "1"),
    number("visDirection", "0"),
    number("HeadingSide", "0"),
    number("msvSDContainerStyleCount", "6"),
    text("msvSDContainerRequiredCategories", "CFF List"),
    text("msvSDContainerExcludedCategories", ""),
    number("RTL", "0"),
    text("visMasterStencil", STENCIL_FILE),
    number("visRotateLabel", "0"),
    number("visHeadingText", "0"),
    number("visCFFStyle", "1"),
    // Lock Container on, in both cells, as the reference's dropped frame holds it.
    number("msvSDContainerLocked", "TRUE"),
    number("DiaCraftContainerLock", "1"),
    number("CFFVertical", "0"),
    number("numLanes", "0"),
    number("msvSDMembersOnHiddenLayer", "TRUE"),
    number("visCFFHeadingPos", "2"),
    number("HeadingSpan", "0"),
    number("HeadingAlign", "0"),
    number("visHeadingHeight", HEADING),
    number("visShowTitle", "1"),
    number("visShowPhase", "1"),
    number("visMargins", MARGIN),
    number("visAutoExpand", "0"),
];

static LANE_LIST_USER: [UserRow; 20] = [
    text("msvStructureType", "List"),
    number("msvSDContainerLocked", "FALSE"),
    number("msvSDContainerMargin", "0"),
    number("msvSDContainerNoHighlight", "TRUE"),
    number("msvSDContainerNoRibbon", "TRUE"),
    number("msvSDContainerResize", "0"),
    text("msvShapeCategories", "CFF List;DoNotContain"),
    text("msvSDListRequiredCategories", "Swimlane"),
    text("msvSDContainerExcludedCategories", "CFF Container;CFF List;Phase;NonCFF"),
    number("msvSDContainerStyle", "1"),
    number("msvSDListSpacing", "0 mm"),
    number("msvSDListDirection", "2"),
    number("msvSDListAlignment", "0"),
    number("msvSDListItemMaster", "0"),
    number("msvSDListNoReorder", "0"),
    number("msvLayoutIncludeSubshapes", "FALSE"),
    number("msvSDMembersOnHiddenLayer", "TRUE"),
    number("visHeadingHeight", HEADING),
    number("visRotateLabel", "0"),
    text("visMasterStencil", STENCIL_FILE),
];

static PHASE_LIST_USER: [UserRow; 19] = [
    text("msvStructureType", "List"),
    text("msvSDContainerRequiredCategories", "Phase"),
    text("msvSDListRequiredCategories", "Phase"),
    text("msvShapeCategories", "CFF List;DoNotContain"),
    number("msvSDContainerMargin", "0"),
    number("msvSDContainerLocked", "FALSE"),
    number("msvSDContainerNoHighlight", "TRUE"),
    number("msvSDContainerNoRibbon", "TRUE"),
    number("msvSDContainerResize", "0"),
    number("msvSDContainerStyle", "1"),
    number("msvSDListSpacing", "0"),
    number("msvSDListDirection", "0"),
    number("msvSDListAlignment", "0"),
    number("msvSDListItemMaster", "0"),
    number("msvSDListNoReorder", "0"),
    number("msvLayoutIncludeSubshapes", "FALSE"),
    number("msvSDMembersOnHiddenLayer", "TRUE"),
    number("visHeadingHeight", PHASE_HEADING),
    text("visMasterStencil", STENCIL_FILE),
];

const UNKNOWN: &[&str] = &["the US file's size and cells", "what Insert Before and Insert After do to the lanes' order and size"];

static LANE: Catalog = entry(
    197.3,
    30.0,
    &LANE_USER,
    0,
    &[
        "the US file's size and cells",
        "the settings string the reference holds (visCFFSettings)",
        "what Insert Before and Insert After do to the lanes' order and size",
    ],
);

static COLUMN: Catalog = entry(
    45.0,
    274.3,
    &COLUMN_USER,
    0,
    &[
        "the US file's size and cells",
        "the settings string the reference holds (visCFFSettings)",
        "what Insert Before and Insert After do to the lanes' order and size",
    ],
);

static SEPARATOR_ENTRY: Catalog = entry(0.0, 100.0, &SEPARATOR_USER, 0, &["the US file's size and cells"]);
static SEPARATOR_VERTICAL_ENTRY: Catalog = entry(100.0, 0.0, &SEPARATOR_VERTICAL_USER, 0, &["the US file's size and cells"]);
static FRAME_ENTRY: Catalog = entry(150.0, 100.0, &FRAME_USER, 30, UNKNOWN);
static LANE_LIST_ENTRY: Catalog = entry(125.0, 100.0, &LANE_LIST_USER, 0, &["the US file's size and cells"]);
static PHASE_LIST_ENTRY: Catalog = entry(100.0, 150.0, &PHASE_LIST_USER, 0, &["the US file's size and cells"]);

/// What the catalogue holds of the masters, by identity, in the order of the identities.
pub(in crate::stencil) const CATALOGS: [((u16, u16), &Catalog); 7] = [
    ((7, 1), &LANE),
    ((7, 2), &SEPARATOR_ENTRY),
    ((7, 3), &COLUMN),
    ((7, 4), &SEPARATOR_VERTICAL_ENTRY),
    ((7, 5), &FRAME_ENTRY),
    ((7, 6), &LANE_LIST_ENTRY),
    ((7, 7), &PHASE_LIST_ENTRY),
];

/// 12 pt text (M6), the cells every part holds (M9), and the line's weight (M13).
const fn dress(weight_pt: f64, obj_type: u8, locks: &'static [(&'static str, f64)]) -> Dress {
    Dress {
        fill_pattern: Some(0),
        line_weight_pt: Some(weight_pt),
        chars: &[CharRow { size_pt: 12.0, style: 0, color: None }],
        locks,
        obj_type: Some(obj_type),
        ..Dress::NONE
    }
}

const fn master(
    id: &'static str,
    name: &'static str,
    ordinal: u16,
    (width, height): (f64, f64),
    outline: Outline,
    more: &'static More,
) -> MasterSpec {
    MasterSpec { id, name, width: width / 25.4, height: height / 25.4, identity: (7, ordinal), more, outline, points: &[] }
}

const fn text(name: &'static str, value: &'static str) -> UserRow {
    UserRow { name, value: UserValue::Text(value) }
}

const fn number(name: &'static str, value: &'static str) -> UserRow {
    UserRow { name, value: UserValue::Formula(value) }
}

/// The `User` rows of a lane (M12) as its master holds them; `side` is `HeadingSide`: 1 for a lane that lies across the page, 0 for one that stands.
const fn lane_user(side: &'static str) -> [UserRow; 22] {
    [
        text("msvShapeCategories", "Swimlane;DoNotContain"),
        text("msvStructureType", "Container"),
        number("msvSDContainerMargin", MARGIN),
        number("msvSDContainerResize", "0"),
        number("msvSDContainerNoHighlight", "FALSE"),
        number("msvSDContainerNoRibbon", "TRUE"),
        number("msvSDContainerStyle", "1"),
        number("visDirection", "1"),
        number("HeadingSide", side),
        number("msvSDContainerStyleCount", "6"),
        number("msvSDContainerRequiredCategories", "0"),
        text("msvSDContainerExcludedCategories", EXCLUDED),
        number("RTL", "0"),
        text("visMasterStencil", STENCIL_FILE),
        number("visRotateLabel", "0"),
        text("visHeadingText", "Function"),
        number("visCFFStyle", "1"),
        number("msvSDContainerLocked", "FALSE"),
        number("msvLayoutIncludeSubshapes", "FALSE"),
        number("msvSDMembersOnHiddenLayer", "TRUE"),
        number("visCFFSingleLaneShowAll", "1"),
        number("LineWeight", "0.75 pt"),
    ]
}

/// The `User` rows of a separator (M12); `direction` is `ListDirection`.
const fn separator_user(direction: &'static str) -> [UserRow; 18] {
    [
        text("msvStructureType", "Container"),
        text("msvShapeCategories", "Phase;DoNotContain"),
        text("msvSDContainerExcludedCategories", EXCLUDED),
        number("msvSDContainerLocked", "FALSE"),
        number("msvSDContainerNoHighlight", "TRUE"),
        number("msvSDContainerNoRibbon", "TRUE"),
        number("msvSDContainerMargin", MARGIN),
        number("msvSDContainerResize", "0"),
        number("msvSDMembersOnHiddenLayer", "TRUE"),
        number("visCFFStyle", "1"),
        number("msvSDContainerStyle", "1"),
        number("msvLayoutIncludeSubshapes", "FALSE"),
        number("ListDirection", direction),
        number("visShowPhase", "1"),
        text("visMasterStencil", STENCIL_FILE),
        number("LineWeight", "0.75 pt"),
        number("RTL", "0"),
        number("CFFVertical", "0"),
    ]
}

const fn entry(width: f64, height: f64, user: &'static [UserRow], points: u16, unknown: &'static [&'static str]) -> Catalog {
    Catalog { sizes: Sizes::Observed { us: None, metric: Some(mm(width, height)) }, user, points: Points::Observed(points), unknown, ..Catalog::NONE }
}

/// Whether a master is one whose drop is put in a structure (`cmd/shape.rs` gives it to `cmd/containers/swimlane.rs`).
pub fn is_part(master_id: &str) -> bool {
    matches!(master_id, SWIMLANE | SWIMLANE_VERTICAL | SEPARATOR | SEPARATOR_VERTICAL)
}
