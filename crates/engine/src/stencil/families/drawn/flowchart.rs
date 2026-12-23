//! The masters of Basic Flowchart: twenty-three symbols, DiaCraft's own drawings (`docs/commands/stencils.md`, "Basic Shapes and Basic Flowchart").
//! The names are the generic ones of the public notation; Start/End and Subprocess take the
//! reference's names, and their other names find them too. The nine extras (inventory R13) are symbols of <https://en.wikipedia.org/wiki/Flowchart>,
//! which names ISO 5807, and of general descriptions of it.
//!
//! The fourteen masters of the spec hold what it records, which their family registers (`family_flowchart.rs`); the
//! extras hold no data. The drawings are lines, circular arcs through three points and half-ellipses (`EllipticalArcTo`, which three points fix with
//! no sign convention), as formulas of `Width` and `Height`. A slant or a rounded end is a share of the height, so widening a symbol keeps its angles
//! and round ends; a bow or an inset a connection point sits on is a share of the width.

pub(in crate::stencil) mod figures;

use crate::draw::actions::{Behaviour, Literal, Local};
use crate::stencil::dress::{CharRow, Dress, FieldDef, FieldKind};
use crate::stencil::meta::{ActionRow, Catalog, Points, Size, Sizes, UserRow, UserValue, field, mm};
use crate::stencil::{Co, Flag, MasterSpec, More, Outline, PathSpec, SIDES, Seg, TextBox, Xy, fh, fw, mix, pc};

/// The cells the dresses of the spec's masters set besides their rows: `LockCalcWH` 1 and the theme's quick style (M13: the style variant `$v`, from 100), with a lock of the aspect where the master
/// holds one.
macro_rules! style_cells {
    ($v:literal $(, $lock:literal)?) => {
        &[
            $(($lock, 1.0),)?
            ("LockCalcWH", 1.0),
            ("QuickStyleType", 0.0),
            ("QuickStyleVariation", 0.0),
            ("QuickStyleFillColor", $v),
            ("QuickStyleLineColor", $v),
            ("QuickStyleFontColor", $v),
            ("QuickStyleLineMatrix", $v),
            ("QuickStyleFillMatrix", $v),
            ("QuickStyleEffectsMatrix", $v),
            ("QuickStyleFontMatrix", $v),
        ]
    };
}

/// The dress of one of the spec's masters: a shape people join, with a thin line, 8 pt text and the quick style of its variant.
macro_rules! dress {
    ($name:ident, $more:ident, $data:expr, $cells:expr) => {
        static $name: Dress = Dress { obj_type: Some(1), line_weight_pt: Some(0.24), chars: &EIGHT_POINT, data: $data, locks: $cells, ..Dress::NONE };
        static $more: More = More { dress: Some(&$name), hidden: false, brings: &[] };
    };
}

dress!(PROCESS_DRESS, PROCESS, &FLOW_DATA, style_cells!(100.0));
dress!(DECISION_DRESS, DECISION, &FLOW_DATA, style_cells!(102.0));
dress!(TERMINATOR_DRESS, TERMINATOR, &FLOW_DATA, style_cells!(102.0));
dress!(DATA_DRESS, DATA, &FLOW_DATA, style_cells!(103.0));
dress!(DOCUMENT_DRESS, DOCUMENT, &FLOW_DATA, style_cells!(101.0));
dress!(SUBPROCESS_DRESS, SUBPROCESS, &FLOW_DATA, style_cells!(101.0));
dress!(ON_PAGE_DRESS, ON_PAGE, &[], style_cells!(103.0, "LockAspect"));
dress!(OFF_PAGE_DRESS, OFF_PAGE, &[], style_cells!(103.0, "LockAspect"));
dress!(DATABASE_DRESS, DATABASE, &FLOW_DATA, style_cells!(103.0));
dress!(EXTERNAL_DRESS, EXTERNAL_DATA, &FLOW_DATA, style_cells!(103.0));
dress!(CUSTOM_DRESS, CUSTOM, &FLOW_DATA, style_cells!(100.0));

/// The seven Shape Data rows of a flowchart shape in order (the catalogue's first, M10). The items of `Status` start with an empty one.
pub(crate) const FLOW_DATA: [FieldDef; 7] = [
    field("Cost", "Cost", FieldKind::Currency),
    field("ProcessNumber", "Process Number", FieldKind::Number),
    field("Owner", "Owner", FieldKind::String),
    field("Function", "Function", FieldKind::String),
    field("StartDate", "Start Date", FieldKind::Date),
    field("EndDate", "End Date", FieldKind::Date),
    field("Status", "Status", FieldKind::VariableList(";Not Started;In Progress;Completed;Deferred;Waiting on Input")),
];

/// The three menu rows of the twelve main masters: Properties goes to the bottom and opens the Shape Data window; the two resize rows are hidden on a fresh drop, as the
/// reference's are (when they show is not known). `shape.restore_default_size` puts a shape back to its `User.DefaultWidth` and `User.DefaultHeight`.
pub(in crate::stencil) const FLOW_ACTIONS: [ActionRow; 3] = [
    ActionRow::new("Row_1", "%Properties").runs("DOCMD(1312)"),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
];

/// The one menu row of the On-Page Reference (M11).
const PROPERTIES: [ActionRow; 1] = [ActionRow::new("Row_1", "%Properties").runs("DOCMD(1312)")];

/// The five menu rows of the Off-Page Reference (M11): the four forms, one of them ticked, and Properties.
const OFF_PAGE_ACTIONS: [ActionRow; 5] = [
    form_choice("Row_1", "Outgoing", 1.0).checked(),
    form_choice("Row_2", "Incoming", 2.0),
    form_choice("Row_3", "Circle", 3.0),
    form_choice("Row_4", "Arrow", 4.0),
    ActionRow::new("Row_5", "%Properties").runs("DOCMD(1312)"),
];

/// The `User` rows of the default size: the size the master is built at.
const DEFAULT_SIZE: [UserRow; 3] = [
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
];

/// [`DEFAULT_SIZE`] with the `AntiScale` row Subprocess, Custom 1, Custom 2 and Custom 4 hold.
const DEFAULT_SIZE_ANTI: [UserRow; 4] = [
    UserRow { name: "AntiScale", value: UserValue::Formula("1") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
];

/// The Off-Page Reference's `User.ShapeAppearance`: 1 outgoing (a pentagon pointing down), 2 incoming (pointing up), 3 a circle and 4 an arrow.
const OFF_PAGE_USER: [UserRow; 1] = [UserRow { name: "ShapeAppearance", value: UserValue::Formula("1") }];

const FLOW_LAYERS: [&str; 1] = ["Flowchart"];
const REFERENCE_LAYERS: [&str; 2] = ["Connector", "Flowchart"];

/// What no source says of the twelve main masters.
const MAIN_UNKNOWN: [&str; 6] = [
    "default values of the shape data rows",
    "prompts of the shape data rows",
    "when the two resize rows show, and what Resize with Text does",
    "the US file's size",
    "what each control handle's drag does",
    "the theme's colours",
];

const OTHER_UNKNOWN: [&str; 3] = ["the US file's size", "double-click and link behaviour", "the theme's colours"];

/// The two sizes of Process and Decision: 1 by 0.75 inch in the US file and 25 by 15 mm in the metric one.
const US_AND_METRIC: Sizes = Sizes::Variants { us: Size { width: 1.0, height: 0.75 }, metric: mm(25.0, 15.0) };

/// The catalogue of the masters of this stencil, by identity.
pub(in crate::stencil) static CATALOGS: [((u16, u16), &Catalog); 14] = [
    ((2, 1), &main_catalog(US_AND_METRIC, &DEFAULT_SIZE, 4)),
    ((2, 2), &main_catalog(US_AND_METRIC, &DEFAULT_SIZE, 4)),
    ((2, 3), &main_catalog(metric_only(25.0, 10.0), &DEFAULT_SIZE, 4)),
    ((2, 4), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE, 4)),
    ((2, 5), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE, 4)),
    ((2, 7), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE_ANTI, 4)),
    ((2, 11), &reference_catalog(metric_only(9.0, 9.0), &PROPERTIES, &[])),
    ((2, 12), &reference_catalog(metric_only(12.0, 12.0), &OFF_PAGE_ACTIONS, &OFF_PAGE_USER)),
    ((2, 13), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE, 5)),
    ((2, 19), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE, 4)),
    ((2, 20), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE_ANTI, 4)),
    ((2, 21), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE_ANTI, 4)),
    ((2, 22), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE, 4)),
    ((2, 23), &main_catalog(metric_only(25.0, 15.0), &DEFAULT_SIZE_ANTI, 4)),
];

/// 8 pt text.
const EIGHT_POINT: [CharRow; 1] = [CharRow { size_pt: 8.0, style: 0, color: None }];

const SMALL: (f64, f64) = inches(25.0, 15.0);

/// The right and the top of the box.
const W: Co = fw(1.0);
const H: Co = fh(1.0);
/// The left and the bottom.
const Z: Co = fw(0.0);

/// The box as a closed path.
const BOX: PathSpec = solid(&[mv(Z, Z), ln(W, Z), ln(W, H), ln(Z, H), ln(Z, Z)]);

/// The whole ellipse of the box.
const OVAL: PathSpec = solid(&[Seg::Ellipse]);

/// Half the height, as an x: the radius of a round end.
const CAP: Co = y(0.5);
/// `Width` less half the height: where a round end on the right begins.
const CAP_AT_RIGHT: Co = mix(1.0, -0.5);

/// The step of a stack of three documents: each sheet 0.07 of the width to the right of the one before it, and 0.08 of the height above it.
const SHEET_X: f64 = 0.07;

/// The slant of a data symbol, as an x that grows with the height.
const SLANT: Co = y(0.25);

pub(in crate::stencil) static FLOWCHART: [MasterSpec; 23] = [
    MasterSpec {
        identity: (2, 1),
        more: &PROCESS,
        id: "process",
        name: crate::stencil::names::master("process"),
        width: 1.0,
        height: 0.75,
        outline: Outline::Paths { paths: &[BOX], text: TextBox::FULL },
        points: &figures::SIDE_POINTS,
    },
    MasterSpec {
        identity: (2, 2),
        more: &DECISION,
        id: "decision",
        name: crate::stencil::names::master("decision"),
        width: 1.0,
        height: 0.75,
        outline: Outline::Paths {
            paths: &[solid(&[mv(x(0.5), Z), ln(W, y(0.5)), ln(x(0.5), H), ln(Z, y(0.5)), ln(x(0.5), Z)])],
            text: figures::DECISION_TEXT,
        },
        points: &figures::DECISION_POINTS,
    },
    MasterSpec {
        identity: (2, 3),
        more: &TERMINATOR,
        id: "terminator",
        name: crate::stencil::names::master("terminator"),
        width: inches(25.0, 10.0).0,
        height: inches(25.0, 10.0).1,
        outline: Outline::Paths {
            // A stadium: straight top and bottom, and a half circle of radius half the height at each end.
            paths: &[solid(&[mv(CAP, Z), ln(CAP_AT_RIGHT, Z), arc((CAP_AT_RIGHT, H), (W, y(0.5))), ln(CAP, H), arc((CAP, Z), (Z, y(0.5)))])],
            text: TextBox::FULL,
        },
        points: &figures::END_POINTS,
    },
    MasterSpec {
        identity: (2, 4),
        more: &DATA,
        id: "data",
        name: crate::stencil::names::master("data"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths {
            // A parallelogram leaning right, the slant a quarter of the height.
            paths: &[solid(&[mv(Z, Z), ln(mix(1.0, -0.25), Z), ln(W, H), ln(SLANT, H), ln(Z, Z)])],
            text: figures::DATA_TEXT,
        },
        points: &figures::SIDE_POINTS,
    },
    MasterSpec {
        identity: (2, 5),
        more: &DOCUMENT,
        id: "document",
        name: crate::stencil::names::master("document"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::DOCUMENT], text: figures::UPPER_TEXT },
        points: &figures::DOCUMENT_POINTS,
    },
    MasterSpec {
        identity: (2, 6),
        more: &More::PLACEABLE,
        id: "multiple_documents",
        name: crate::stencil::names::master("multiple_documents"),
        width: 1.5,
        height: 1.0,
        outline: Outline::Paths {
            // Three sheets stepped up and to the right. The front one is a whole document; the two behind it are the strips that show
            // above and beside the one in front, so that no region is in two paths (the fill is odd crossings).
            paths: &[
                solid(&[
                    mv(Z, y(0.08)),
                    ln(Z, y(0.84)),
                    ln(x(0.86), y(0.84)),
                    ln(x(0.86), y(0.08)),
                    arc((x(0.43), y(0.08)), (x(0.645), Z)),
                    arc((Z, y(0.08)), (x(0.215), y(0.16))),
                ]),
                solid(&[
                    mv(x(SHEET_X), y(0.84)),
                    ln(x(SHEET_X), y(0.92)),
                    ln(x(0.93), y(0.92)),
                    ln(x(0.93), y(0.16)),
                    ln(x(0.86), y(0.16)),
                    ln(x(0.86), y(0.84)),
                    ln(x(SHEET_X), y(0.84)),
                ]),
                solid(&[
                    mv(x(2.0 * SHEET_X), y(0.92)),
                    ln(x(2.0 * SHEET_X), H),
                    ln(W, H),
                    ln(W, y(0.24)),
                    ln(x(0.93), y(0.24)),
                    ln(x(0.93), y(0.92)),
                    ln(x(2.0 * SHEET_X), y(0.92)),
                ]),
            ],
            text: text(0.0, 0.16, 0.86, 0.68),
        },
        points: &[pc(x(0.5), H, 0.0, 1.0), pc(Z, y(0.46), -1.0, 0.0), pc(x(0.43), y(0.08), 0.0, -1.0), pc(W, y(0.62), 1.0, 0.0)],
    },
    MasterSpec {
        identity: (2, 7),
        more: &SUBPROCESS,
        id: "predefined_process",
        name: crate::stencil::names::master("predefined_process"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths {
            // A rectangle with a line near each end, which the control handle moves (the family's finisher writes the lines' places).
            paths: &[BOX, open(&[mv(x(0.12), Z), ln(x(0.12), H), mv(x(0.88), Z), ln(x(0.88), H)])],
            text: figures::BANDS_TEXT,
        },
        points: &figures::SIDE_POINTS,
    },
    MasterSpec {
        identity: (2, 8),
        more: &More::PLACEABLE,
        id: "manual_input",
        name: crate::stencil::names::master("manual_input"),
        width: 1.5,
        height: 0.8,
        outline: Outline::Paths {
            // A rectangle whose top slopes up to the right from four fifths of the height.
            paths: &[solid(&[mv(Z, Z), ln(W, Z), ln(W, H), ln(Z, y(0.8)), ln(Z, Z)])],
            text: text(0.0, 0.0, 1.0, 0.8),
        },
        points: &[pc(x(0.5), y(0.9), 0.0, 1.0), pc(Z, y(0.4), -1.0, 0.0), pc(x(0.5), Z, 0.0, -1.0), pc(W, y(0.5), 1.0, 0.0)],
    },
    MasterSpec {
        identity: (2, 9),
        more: &More::PLACEABLE,
        id: "manual_operation",
        name: crate::stencil::names::master("manual_operation"),
        width: 1.5,
        height: 0.8,
        outline: Outline::Paths {
            // A trapezoid wide at the top, each side slanting in by a quarter of the height.
            paths: &[solid(&[mv(Z, H), ln(W, H), ln(mix(1.0, -0.25), Z), ln(SLANT, Z), ln(Z, H)])],
            text: text(0.14, 0.0, 0.72, 1.0),
        },
        points: &[pc(x(0.5), H, 0.0, 1.0), pc(y(0.125), y(0.5), -1.0, 0.0), pc(x(0.5), Z, 0.0, -1.0), pc(mix(1.0, -0.125), y(0.5), 1.0, 0.0)],
    },
    MasterSpec {
        identity: (2, 10),
        more: &More::PLACEABLE,
        id: "preparation",
        name: crate::stencil::names::master("preparation"),
        width: 1.5,
        height: 0.8,
        outline: Outline::Paths {
            // An elongated hexagon with a point at each end, each slanting in by two fifths of the height.
            paths: &[solid(&[
                mv(Z, y(0.5)),
                ln(y(0.4), H),
                ln(mix(1.0, -0.4), H),
                ln(W, y(0.5)),
                ln(mix(1.0, -0.4), Z),
                ln(y(0.4), Z),
                ln(Z, y(0.5)),
            ])],
            text: text(0.15, 0.0, 0.7, 1.0),
        },
        points: &SIDES,
    },
    MasterSpec {
        identity: (2, 11),
        more: &ON_PAGE,
        id: "on_page_reference",
        name: crate::stencil::names::master("on_page_reference"),
        width: inches(9.0, 9.0).0,
        height: inches(9.0, 9.0).1,
        outline: Outline::Paths { paths: &[OVAL], text: TextBox::FULL },
        points: &figures::ON_PAGE_POINTS,
    },
    MasterSpec {
        identity: (2, 12),
        more: &OFF_PAGE,
        id: "off_page_reference",
        name: crate::stencil::names::master("off_page_reference"),
        width: inches(12.0, 12.0).0,
        height: inches(12.0, 12.0).1,
        outline: Outline::Paths { paths: &figures::OFF_PAGE_PATHS, text: figures::UPPER_TEXT },
        points: &figures::OFF_PAGE_POINTS,
    },
    MasterSpec {
        identity: (2, 13),
        more: &DATABASE,
        id: "database",
        name: crate::stencil::names::master("database"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::DATABASE_BODY, figures::DATABASE_RIM], text: figures::BODY_TEXT },
        points: &figures::DATABASE_POINTS,
    },
    MasterSpec {
        identity: (2, 14),
        more: &More::PLACEABLE,
        id: "internal_storage",
        name: crate::stencil::names::master("internal_storage"),
        width: 1.0,
        height: 1.0,
        outline: Outline::Paths {
            // A rectangle with a vertical line and a horizontal line, each 0.15 in from the left and the top.
            paths: &[BOX, open(&[mv(x(0.15), Z), ln(x(0.15), H), mv(Z, y(0.85)), ln(W, y(0.85))])],
            text: text(0.15, 0.0, 0.85, 0.85),
        },
        points: &SIDES,
    },
    MasterSpec {
        identity: (2, 15),
        more: &More::PLACEABLE,
        id: "delay",
        name: crate::stencil::names::master("delay"),
        width: 1.2,
        height: 0.8,
        outline: Outline::Paths {
            // A rectangle with a half circle for its right end.
            paths: &[solid(&[mv(Z, Z), ln(CAP_AT_RIGHT, Z), arc((CAP_AT_RIGHT, H), (W, y(0.5))), ln(Z, H), ln(Z, Z)])],
            text: text(0.0, 0.0, 0.75, 1.0),
        },
        points: &[pc(mix(0.5, -0.25), H, 0.0, 1.0), pc(Z, y(0.5), -1.0, 0.0), pc(mix(0.5, -0.25), Z, 0.0, -1.0), pc(W, y(0.5), 1.0, 0.0)],
    },
    MasterSpec {
        identity: (2, 16),
        more: &More::PLACEABLE,
        id: "display",
        name: crate::stencil::names::master("display"),
        width: 1.5,
        height: 0.8,
        outline: Outline::Paths {
            // A point at the left, slanting out by three tenths of the height, and a half circle at the right.
            paths: &[solid(&[mv(Z, y(0.5)), ln(y(0.3), H), ln(CAP_AT_RIGHT, H), arc((CAP_AT_RIGHT, Z), (W, y(0.5))), ln(y(0.3), Z), ln(Z, y(0.5))])],
            text: text(0.15, 0.0, 0.7, 1.0),
        },
        points: &[pc(mix(0.5, -0.1), H, 0.0, 1.0), pc(Z, y(0.5), -1.0, 0.0), pc(mix(0.5, -0.1), Z, 0.0, -1.0), pc(W, y(0.5), 1.0, 0.0)],
    },
    MasterSpec {
        identity: (2, 17),
        more: &More::PLACEABLE,
        id: "summing_junction",
        name: crate::stencil::names::master("summing_junction"),
        width: 0.5,
        height: 0.5,
        outline: Outline::Paths {
            // A circle crossed by its two diagonals; the ends of the diagonals are on the circle at 45 degrees.
            paths: &[
                OVAL,
                open(&[
                    mv(x(0.1464466), y(0.1464466)),
                    ln(x(0.8535534), y(0.8535534)),
                    mv(x(0.1464466), y(0.8535534)),
                    ln(x(0.8535534), y(0.1464466)),
                ]),
            ],
            text: text(0.2, 0.2, 0.6, 0.6),
        },
        points: &SIDES,
    },
    MasterSpec {
        identity: (2, 18),
        more: &More::PLACEABLE,
        id: "or",
        name: crate::stencil::names::master("or"),
        width: 0.5,
        height: 0.5,
        outline: Outline::Paths {
            // A circle crossed by its horizontal and vertical diameters.
            paths: &[OVAL, open(&[mv(x(0.5), Z), ln(x(0.5), H), mv(Z, y(0.5)), ln(W, y(0.5))])],
            text: text(0.2, 0.2, 0.6, 0.6),
        },
        points: &SIDES,
    },
    MasterSpec {
        identity: (2, 19),
        more: &EXTERNAL_DATA,
        id: "external_data",
        name: crate::stencil::names::in_table(&crate::stencil::family_flowchart::basic::NAMES, "external_data"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::EXTERNAL], text: figures::BODY_TEXT },
        points: &figures::EXTERNAL_POINTS,
    },
    MasterSpec {
        identity: (2, 20),
        more: &CUSTOM,
        id: "custom_1",
        name: crate::stencil::names::in_table(&crate::stencil::family_flowchart::basic::NAMES, "custom_1"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::DIP], text: figures::LOW_TEXT },
        points: &figures::DIP_POINTS,
    },
    MasterSpec {
        identity: (2, 21),
        more: &CUSTOM,
        id: "custom_2",
        name: crate::stencil::names::in_table(&crate::stencil::family_flowchart::basic::NAMES, "custom_2"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::WAIST], text: figures::NARROW_TEXT },
        points: &figures::WAIST_POINTS,
    },
    MasterSpec {
        identity: (2, 22),
        more: &CUSTOM,
        id: "custom_3",
        name: crate::stencil::names::in_table(&crate::stencil::family_flowchart::basic::NAMES, "custom_3"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &[figures::CUT], text: figures::CUT_TEXT },
        points: &figures::SIDE_POINTS,
    },
    MasterSpec {
        identity: (2, 23),
        more: &CUSTOM,
        id: "custom_4",
        name: crate::stencil::names::in_table(&crate::stencil::family_flowchart::basic::NAMES, "custom_4"),
        width: SMALL.0,
        height: SMALL.1,
        outline: Outline::Paths { paths: &figures::BAND_PATHS, text: figures::NARROW_TEXT },
        points: &figures::SIDE_POINTS,
    },
];

/// One of the Off-Page Reference's forms: the row chooses `User.ShapeAppearance` `value`, which the geometry reads (the numbers are DiaCraft's).
const fn form_choice(row: &'static str, menu: &'static str, value: f64) -> ActionRow {
    ActionRow::new(row, menu).does(Behaviour::Choose { cell: Local::User("ShapeAppearance"), value: Literal::Number(value) })
}

/// The size observed in the metric file, of a master whose US size is not known.
const fn metric_only(width_mm: f64, height_mm: f64) -> Sizes {
    Sizes::Observed { us: None, metric: Some(mm(width_mm, height_mm)) }
}

/// What the catalogue holds of one of the twelve main masters.
const fn main_catalog(sizes: Sizes, user: &'static [UserRow], points: u16) -> Catalog {
    Catalog {
        sizes,
        data: &FLOW_DATA,
        actions: &FLOW_ACTIONS,
        user,
        layers: &FLOW_LAYERS,
        points: Points::Observed(points),
        unknown: &MAIN_UNKNOWN,
        ..Catalog::NONE
    }
}

/// What the catalogue holds of the two references.
const fn reference_catalog(sizes: Sizes, actions: &'static [ActionRow], user: &'static [UserRow]) -> Catalog {
    Catalog { sizes, data: &[], actions, user, layers: &REFERENCE_LAYERS, points: Points::Observed(4), unknown: &OTHER_UNKNOWN, ..Catalog::NONE }
}

/// The metric size of a master whose US size is not known, in inches: what a drop gives on any page.
const fn inches(width_mm: f64, height_mm: f64) -> (f64, f64) {
    let size = mm(width_mm, height_mm);
    (size.width, size.height)
}

/// A share of `Width`, used as an x.
const fn x(share: f64) -> Co {
    fw(share)
}

/// A share of `Height`, used as a y (or, with a slant, as an x that grows with the height).
const fn y(share: f64) -> Co {
    fh(share)
}

const fn mv(x: Co, y: Co) -> Seg {
    Seg::Move(x, y)
}

const fn ln(x: Co, y: Co) -> Seg {
    Seg::Line(x, y)
}

/// A circular arc from the pen to `to`, through `via`.
const fn arc(to: Xy, via: Xy) -> Seg {
    Seg::Arc { to, via }
}

/// An arc of the ellipse with semi-axes `rx` and `ry` along the box's, from the pen to `to`, through `via`.
const fn half(to: Xy, via: Xy, rx: Co, ry: Co) -> Seg {
    Seg::Half { to, via, rx, ry }
}

/// A path that takes the fill.
const fn solid(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: true, segs, no_show: Flag::Off, no_line: Flag::Off }
}

/// A path that only strokes (`NoFill` 1), drawn inside the fill of another.
const fn open(segs: &'static [Seg]) -> PathSpec {
    PathSpec { fill: false, segs, no_show: Flag::Off, no_line: Flag::Off }
}

const fn text(x: f64, y: f64, w: f64, h: f64) -> TextBox {
    TextBox { x, y, w, h }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/flowchart/b01_tests.rs"]
pub(crate) mod b01_tests;
