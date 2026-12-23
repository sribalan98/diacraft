//! The residential electrical family: the stencil Residential Equipment (`residential-equipment`, series 1070) in Engineering, Electrical
//! Engineering, with its enclosures of 8, 12 and 24 spaces, breakers, filler plate, symbols, named load and panel directory (of
//!). The drawings are DiaCraft's own ([`figures`]), and the sizes the design's.
//!
//! The panel rules (`solutions::panel`) read the cells written here, never the master: each part's `User.DiaCraftPart` word and its `User.Spaces` or
//! `User.Conflict`, the red line of a part with no space, the texts, and a connection point in the
//! middle of each side of a one-shape master whose pin is the middle of its box.

mod figures;

use std::sync::Arc;

use diacraft_doc::{Cell, Row, SectionKey, Shape, Value};

use crate::draw::actions::Dialog;
use crate::stencil::dress::{CellSet, RowCell};
use crate::stencil::family::Family;
use crate::stencil::kit::SIDES;
use crate::stencil::meta::{Catalog, Units};
use crate::stencil::{
    CharRow, Dress, FieldDef, FieldKind, FieldText, MasterSpec, More, Outline, StencilSpec, TextBox, TextSpec, names, plain, put, tree,
};
use figures::{ENCLOSURE_WIDTH, enclosure_height};

/// The series of the family's identities.
const SERIES: u16 = 1070;
const STENCIL: &str = "residential-equipment";
/// The row that says which part a shape is.
const PART_ROW: &str = "DiaCraftPart";
/// The line of a breaker and of a filler.
const PART_LINE: &str = "IF(User.Conflict=1,RGB(200,30,30),RGB(40,40,40))";

static STENCIL_NAMES: [(&str, &str); 1] = [(STENCIL, "Residential Equipment")];

/// The display names of the masters, in the order of the stencil.
static MASTER_NAMES: [(&str, &str); 11] = [
    ("residential-equipment.enclosure-8", "Panel Enclosure, 8 Spaces"),
    ("residential-equipment.enclosure-12", "Panel Enclosure, 12 Spaces"),
    ("residential-equipment.enclosure-24", "Panel Enclosure, 24 Spaces"),
    ("residential-equipment.breaker", "Single-Pole Breaker"),
    ("residential-equipment.test-button-breaker", "Test-Button Breaker"),
    ("residential-equipment.double-pole-breaker", "Double-Pole Breaker"),
    ("residential-equipment.filler-plate", "Filler Plate"),
    ("residential-equipment.single-pole-symbol", "Single-Pole Breaker Symbol"),
    ("residential-equipment.double-pole-symbol", "Double-Pole Breaker Symbol"),
    ("residential-equipment.load", "Load"),
    ("residential-equipment.panel-directory", "Panel Directory"),
];

/// Of each master, in the order of its ordinals (from 1): its marker word and what it is.
static KINDS: [(&str, Kind); 11] = [
    ("enclosure-8", Kind::Enclosure(8)),
    ("enclosure-12", Kind::Enclosure(12)),
    ("enclosure-24", Kind::Enclosure(24)),
    ("breaker-1", Kind::Breaker),
    ("breaker-1", Kind::Breaker),
    ("breaker-2", Kind::Breaker),
    ("filler", Kind::Filler),
    ("symbol-1", Kind::Symbol),
    ("symbol-2", Kind::Symbol),
    ("load", Kind::Load),
    ("directory", Kind::Directory),
];

// ---- the Shape Data ----------------------------------------------------------------------------------------------------------------

const CIRCUIT: FieldDef = FieldDef {
    row: "Circuit",
    label: "Circuit",
    kind: FieldKind::String,
    value: "",
    prompt: "The circuit's name, such as Kitchen outlets. A symbol with the same name belongs to this breaker.",
};

static BREAKER_DATA: [FieldDef; 3] = [
    CIRCUIT,
    FieldDef { row: "Rating", label: "Rating", kind: FieldKind::String, value: "", prompt: "The breaker's rating, such as 20 A." },
    FieldDef { row: "Load", label: "Load", kind: FieldKind::String, value: "", prompt: "What the circuit feeds." },
];

static SYMBOL_DATA: [FieldDef; 1] = [FieldDef {
    row: "Circuit",
    label: "Circuit",
    kind: FieldKind::String,
    value: "",
    prompt: "The circuit this symbol stands for: the name its breaker has.",
}];

// ---- the dresses -------------------------------------------------------------------------------------------------------------------

static CIRCUIT_TEXT: [FieldText; 1] = [FieldText { formula: "Prop.Circuit", shown: "", char_row: 0, line_after: false }];
static BREAKER_CHARS: [CharRow; 1] = [CharRow { size_pt: 7.0, style: 0, color: Some("RGB(25,25,25)") }];
static LABEL_CHARS: [CharRow; 1] = [CharRow { size_pt: 8.0, style: 0, color: Some("RGB(25,25,25)") }];
static LOAD_CHARS: [CharRow; 1] = [CharRow { size_pt: 10.0, style: 0, color: Some("RGB(25,25,25)") }];
static DIRECTORY_CHARS: [CharRow; 1] = [CharRow { size_pt: 9.0, style: 0, color: Some("RGB(25,25,25)") }];

/// The directory's lines: left aligned, with a tab stop after the number.
static DIRECTORY_ROWS: [RowCell; 3] = [
    RowCell { section: "Paragraph", ix: 0, cell: "HorzAlign", set: CellSet::Number(0.0) },
    RowCell { section: "Tabs", ix: 0, cell: "Position0", set: CellSet::Number(0.35) },
    RowCell { section: "Tabs", ix: 0, cell: "Alignment0", set: CellSet::Number(0.0) },
];

static ENCLOSURE_DRESS: Dress = Dress { obj_type: Some(4), no_rounding: true, ..Dress::NONE };

static BREAKER_DRESS: Dress =
    Dress { data: &BREAKER_DATA, text: TextSpec::Fields(&CIRCUIT_TEXT), chars: &BREAKER_CHARS, no_rounding: true, ..Dress::NONE };

static FILLER_DRESS: Dress = Dress { no_rounding: true, ..Dress::NONE };
static SYMBOL_DRESS: Dress = Dress { data: &SYMBOL_DATA, chars: &LABEL_CHARS, obj_type: Some(1), no_rounding: true, ..Dress::NONE };
static LOAD_DRESS: Dress = Dress { text: TextSpec::Plain("Load"), chars: &LOAD_CHARS, obj_type: Some(1), ..Dress::NONE };

static DIRECTORY_DRESS: Dress = Dress {
    text: TextSpec::Plain("Panel Directory"),
    chars: &DIRECTORY_CHARS,
    rows: &DIRECTORY_ROWS,
    locks: &[("LockTextEdit", 1.0)],
    no_rounding: true,
    ..Dress::NONE
};

static ENCLOSURE: More = More { dress: Some(&ENCLOSURE_DRESS), hidden: false, brings: &[] };
static BREAKER: More = More { dress: Some(&BREAKER_DRESS), hidden: false, brings: &[] };
static FILLER: More = More { dress: Some(&FILLER_DRESS), hidden: false, brings: &[] };
static SYMBOL: More = More { dress: Some(&SYMBOL_DRESS), hidden: false, brings: &[] };
static LOAD: More = More { dress: Some(&LOAD_DRESS), hidden: false, brings: &[] };
static DIRECTORY: More = More { dress: Some(&DIRECTORY_DRESS), hidden: false, brings: &[] };

// ---- the masters -------------------------------------------------------------------------------------------------------------------

/// The text block of a breaker: between its toggle and its screws.
const BREAKER_TEXT: TextBox = TextBox { x: 0.213, y: 0.0, w: 0.648, h: 1.0 };
const TEST_BUTTON_TEXT: TextBox = TextBox { x: 0.213, y: 0.0, w: 0.574, h: 1.0 };
const DOUBLE_TEXT: TextBox = TextBox { x: 0.213, y: 0.0, w: 0.648, h: 1.0 };
/// A symbol's label stands below its box, twice as wide, 0.4 inch tall at the default size and 0.03 clear of the box.
const SINGLE_LABEL: TextBox = TextBox { x: -0.5, y: -0.716_667, w: 2.0, h: 0.666_667 };
const DOUBLE_LABEL: TextBox = TextBox { x: -0.5, y: -0.43, w: 2.0, h: 0.4 };

static MASTERS: [MasterSpec; 11] = [
    master(1, "residential-equipment.enclosure-8", (ENCLOSURE_WIDTH, enclosure_height(8)), figures::enclosure_8, TextBox::FULL, &ENCLOSURE),
    master(2, "residential-equipment.enclosure-12", (ENCLOSURE_WIDTH, enclosure_height(12)), figures::enclosure_12, TextBox::FULL, &ENCLOSURE),
    master(3, "residential-equipment.enclosure-24", (ENCLOSURE_WIDTH, enclosure_height(24)), figures::enclosure_24, TextBox::FULL, &ENCLOSURE),
    master(4, "residential-equipment.breaker", (1.08, 0.48), figures::breaker, BREAKER_TEXT, &BREAKER),
    master(5, "residential-equipment.test-button-breaker", (1.08, 0.48), figures::test_button_breaker, TEST_BUTTON_TEXT, &BREAKER),
    master(6, "residential-equipment.double-pole-breaker", (1.08, 1.0), figures::double_pole_breaker, DOUBLE_TEXT, &BREAKER),
    master(7, "residential-equipment.filler-plate", (1.08, 0.48), figures::filler_plate, TextBox::FULL, &FILLER),
    master(8, "residential-equipment.single-pole-symbol", (1.2, 0.6), figures::single_pole_symbol, SINGLE_LABEL, &SYMBOL),
    master(9, "residential-equipment.double-pole-symbol", (1.2, 1.0), figures::double_pole_symbol, DOUBLE_LABEL, &SYMBOL),
    master(10, "residential-equipment.load", (1.4, 0.6), figures::load, TextBox::FULL, &LOAD),
    master(11, "residential-equipment.panel-directory", (3.0, 5.0), figures::directory, TextBox::FULL, &DIRECTORY),
];

static STENCILS: [StencilSpec; 1] = [StencilSpec::closed(STENCIL, names::in_table(&STENCIL_NAMES, STENCIL), &tree::ELECTRICAL, &MASTERS).quick(&[
    "residential-equipment.enclosure-12",
    "residential-equipment.breaker",
    "residential-equipment.double-pole-breaker",
    "residential-equipment.filler-plate",
])];

// ---- what the catalogue knows ------------------------------------------------------------------------------------------------------

/// A drop a person makes of a breaker or a symbol asks for its circuit.
static BREAKER_CATALOG: Catalog = Catalog { data: &BREAKER_DATA, on_drop: Some(Dialog::ShapeData(&["Circuit"])), ..Catalog::NONE };
static SYMBOL_CATALOG: Catalog = Catalog { data: &SYMBOL_DATA, on_drop: Some(Dialog::ShapeData(&["Circuit"])), ..Catalog::NONE };

static CATALOG: [((u16, u16), &Catalog); 5] = [
    ((SERIES, 4), &BREAKER_CATALOG),
    ((SERIES, 5), &BREAKER_CATALOG),
    ((SERIES, 6), &BREAKER_CATALOG),
    ((SERIES, 8), &SYMBOL_CATALOG),
    ((SERIES, 9), &SYMBOL_CATALOG),
];

pub(in crate::stencil) static FAMILY: Family = Family {
    stencils: &STENCILS,
    stencil_names: &STENCIL_NAMES,
    master_names: &MASTER_NAMES,
    series: &[(STENCIL, SERIES)],
    catalog: &CATALOG,
    keywords,
    finish: Some(finish),
    ..Family::EMPTY
};

/// What a master is, which says what its finisher writes.
#[derive(Clone, Copy)]
enum Kind {
    /// An enclosure of this many spaces.
    Enclosure(u8),
    Breaker,
    Filler,
    Symbol,
    Load,
    Directory,
}

const fn master(
    at: u16,
    id: &'static str,
    (width, height): (f64, f64),
    build: fn() -> Vec<crate::stencil::OwnedPath>,
    text: TextBox,
    more: &'static More,
) -> MasterSpec {
    MasterSpec {
        identity: (SERIES, at),
        id,
        name: names::in_table(&MASTER_NAMES, id),
        width,
        height,
        outline: Outline::Code { build, text },
        points: &SIDES,
        more,
    }
}

/// The search words of a master. They stay narrow: a word such as `branch`, `legend` or `index` is one that other stencils' masters are found by.
fn keywords(id: &str) -> &'static str {
    match id {
        "residential-equipment.enclosure-8" | "residential-equipment.enclosure-12" | "residential-equipment.enclosure-24" => {
            "electrical panel load center centre breaker box fuse box consumer unit"
        }
        "residential-equipment.breaker" => "circuit breaker single pole panel",
        "residential-equipment.test-button-breaker" => "circuit breaker test button ground fault arc fault gfci afci rcd",
        "residential-equipment.double-pole-breaker" => "circuit breaker double pole two pole tied handle panel",
        "residential-equipment.filler-plate" => "blank cover unused space panel",
        "residential-equipment.single-pole-symbol" | "residential-equipment.double-pole-symbol" => "schematic one line circuit breaker",
        "residential-equipment.load" => "schematic fed circuit panel",
        "residential-equipment.panel-directory" => "circuit list panel",
        _ => "",
    }
}

// ---- the finisher ------------------------------------------------------------------------------------------------------------------

/// A constant colour.
fn color(formula: &str) -> Cell {
    Cell::with_formula(formula, None)
}

/// A text cell.
fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// Appends the `User` row `name` with `value` to the shape, in a section that is made if there is none.
fn user_row(shape: &mut Shape, name: &str, value: Cell) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The name is one of ours (`User`), so the sheet finds or makes the section.
    if let Ok(section) = sheet.section_mut(&SectionKey::new("User", None)) {
        let mut row = Row { name: Some(name.into()), ..Row::default() };
        put(&mut row.cells, "Value", value);
        section.append_row(Arc::new(row));
    }
}

/// Fill, line and line weight (in points) of the shape.
fn look(shape: &mut Shape, fill: &str, line: &str, weight_pt: f64) {
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    put(cells, "FillForegnd", color(fill));
    put(cells, "FillPattern", plain(1.0));
    put(cells, "LineColor", color(line));
    put(cells, "LineWeight", Cell::constant(Value::from_text(&crate::stencil::number_text(weight_pt / 72.0))).with_unit("PT"));
}

fn finish(spec: &MasterSpec, _: Units, shape: &mut Shape) {
    let (series, at) = spec.identity;
    if series != SERIES {
        return;
    }
    let Some(&(word, kind)) = at.checked_sub(1).and_then(|at| KINDS.get(usize::from(at))) else { return };
    // The outline's shares are written to nine places, and so is the value the build cached beside each: a recalculation on a far drop scale gives the formula's own value, a hair
    // from the cached one. Forgetting the cached values makes the build work every one out from its formula, so that the two are one.
    crate::stencil::meta::forget_values(shape);
    user_row(shape, PART_ROW, string(word));
    match kind {
        Kind::Enclosure(spaces) => {
            user_row(shape, "Spaces", plain(f64::from(spaces)));
            look(shape, "RGB(204,208,212)", "RGB(60,64,68)", 0.75);
        }
        Kind::Breaker => {
            user_row(shape, "Conflict", plain(0.0));
            look(shape, "RGB(240,240,236)", PART_LINE, 1.0);
        }
        Kind::Filler => {
            user_row(shape, "Conflict", plain(0.0));
            look(shape, "RGB(176,180,184)", PART_LINE, 1.0);
        }
        Kind::Symbol => {
            user_row(shape, "Spaces", string(""));
            look(shape, "RGB(255,255,255)", "RGB(40,40,40)", 0.75);
            put(&mut Arc::make_mut(&mut shape.sheet).cells, "VerticalAlign", plain(0.0));
        }
        Kind::Load => look(shape, "RGB(255,255,255)", "RGB(40,40,40)", 1.0),
        Kind::Directory => {
            look(shape, "RGB(255,255,255)", "RGB(90,90,90)", 0.75);
            let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
            put(cells, "VerticalAlign", plain(0.0));
            for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
                put(cells, margin, Cell::constant(Value::from_text(&crate::stencil::number_text(8.0 / 72.0))).with_unit("PT"));
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/families/drawn/family_residential/tests.rs"]
mod tests;
