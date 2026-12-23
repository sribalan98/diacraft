//! **Raised Bed**: its dress, its catalogue entry and what the finisher writes on the master.
//!
//! * **Size** (ours): `Width` is `GUARD(IF(Prop.BedLength>0,Prop.BedLength,<starting length>))` and `Height` the same of `BedWidth`, so the bed is as long and as wide as its data say, in
//!   drawing units, whatever the page's scale, and a handle does not resize it. A length that is cleared, zero or negative leaves the bed at its starting size, which is 6 by 3 feet or 1.8 by
//!   0.9 metres.
//! * **Words** (ours): the words are two fields, the length and the width with an x between ("8 ft x 4 ft"), below the bed, where no plant stands on them. They follow the data.
//! * **Look** (ours): a pale soil colour, so that the dark words of the plants on it can be read, a brown edge, and the inner edge of boards 1.5 inches thick.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Row, RowKey, Section, Shape, Sheet, Text, TextPart, Value};

use crate::draw::actions::Dialog;
use crate::stencil::dress::{Dress, FieldDef, FieldKind, Role};
use crate::stencil::meta::{Catalog, Size, Sizes, mm};
use crate::stencil::{MasterSpec, Units, flagged_section, number_text, put, row};

/// The starting size of a bed, in inches: 6 by 3 feet.
pub(super) const US_SIZE: (f64, f64) = (72.0, 36.0);

/// The picture a Shape Data value shows a length by: up to two decimals and the unit.
const LENGTH_FORMAT: &str = "0.## u";

/// The picture of the words: the same, with the unit's plain name (`ft`, `m`), no point.
const WORDS_FORMAT: &str = "0.## uuu";

/// The thickness of a board of the frame, in drawing inches; never more than a quarter of a side.
const BOARD: f64 = 1.5;

static DATA: [FieldDef; 2] = [
    FieldDef { row: "BedLength", label: "Length", kind: FieldKind::Number, value: "0", prompt: "The length of the bed, such as 8 ft or 2.4 m." },
    FieldDef { row: "BedWidth", label: "Width", kind: FieldKind::Number, value: "0", prompt: "The width of the bed, such as 4 ft or 1.2 m." },
];

pub(super) static DRESS: Dress = Dress {
    fill: Some("RGB(236,224,200)"),
    line_weight_pt: Some(1.5),
    data: &DATA,
    user: &[("DiaCraftPart", "bed")],
    // Neither placeable nor routable: a bed lies under what grows on it, and no connector joins it or goes round it.
    obj_type: Some(4),
    role: Role::Pointless,
    ..Dress::NONE
};

pub(super) static CATALOG: Catalog = Catalog {
    sizes: Sizes::Variants { us: Size { width: US_SIZE.0, height: US_SIZE.1 }, metric: mm(1800.0, 900.0) },
    data: &DATA,
    on_drop: Some(Dialog::ShapeData(&["BedLength", "BedWidth"])),
    ..Catalog::NONE
};

/// A cell holding a number with all its digits, shown in `unit`.
fn held(n: f64, unit: &'static str) -> Cell {
    Cell::constant(Value::from_number(n).unwrap_or_else(|| Value::from_text(&number_text(n)))).with_unit(unit)
}

fn string(text: &str) -> Cell {
    Cell::constant(Value::from_text(text)).with_unit("STR")
}

/// A formula with no value yet, which the build of the master works out.
fn formula(text: &str, unit: &'static str) -> Cell {
    Cell::with_formula(text, None).with_unit(unit)
}

/// Writes a cell of a Shape Data row the dress made.
fn set_data(sheet: &mut Sheet, data_row: &str, cell: &str, value: Cell) {
    let written = sheet.set_cell(&CellAddr::in_row("Property", None, RowKey::name(data_row), cell), value);
    debug_assert!(written.is_ok(), "{data_row}.{cell}: {written:?}");
}

/// What the finisher writes on the bed's master: the starting lengths in the units of the page, the guarded size, the inner edge of the boards and the words.
pub(super) fn finish(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let (length, width) = spec.size_in(units);
    // The unit the data are shown and typed in, the unit the sheet's lengths are shown in, and the words the starting lengths show.
    let (data_unit, unit, said) = match units {
        Units::Us => ("FT", "IN", ["6 ft", "3 ft"]),
        Units::Metric => ("M", "MM", ["1.8 m", "0.9 m"]),
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (data_row, side, start) in [("BedLength", "Width", length), ("BedWidth", "Height", width)] {
        set_data(sheet, data_row, "Value", held(start, data_unit));
        set_data(sheet, data_row, "Format", string(LENGTH_FORMAT));
        put(&mut sheet.cells, side, formula(&format!("GUARD(IF(Prop.{data_row}>0,Prop.{data_row},{start}))"), unit));
    }
    put(&mut sheet.cells, "LineColor", Cell::with_formula("RGB(139,100,60)", None));
    inner_edge(sheet, unit);
    words(sheet, unit);
    let mut parts = Vec::with_capacity(3);
    for (ix, shown) in (0_u32..).zip(said) {
        if ix > 0 {
            parts.push(TextPart::Chars(Arc::from(" x ")));
        }
        parts.push(TextPart::Fld { ix, text: Arc::from(shown) });
    }
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
}

/// The inner edge of the boards: a second path, with no fill, inset from each side.
fn inner_edge(sheet: &mut Sheet, unit: &'static str) {
    let across = format!("MIN({BOARD},Width*0.25)");
    let up = format!("MIN({BOARD},Height*0.25)");
    let (x0, x1) = (across.clone(), format!("Width-{across}"));
    let (y0, y1) = (up.clone(), format!("Height-{up}"));
    let mut section = flagged_section(1, false);
    for (ix, (kind, x, y)) in
        (1_u32..).zip([("MoveTo", &x0, &y0), ("LineTo", &x1, &y0), ("LineTo", &x1, &y1), ("LineTo", &x0, &y1), ("LineTo", &x0, &y0)])
    {
        section.append_row(row(ix, Some(kind), vec![("X", formula(x, unit)), ("Y", formula(y, unit))]));
    }
    // After the first path, where the other `Geometry` section is.
    let after = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").map_or(usize::MAX, |at| at.saturating_add(1));
    sheet.insert_section(after, Arc::new(section));
}

/// The two fields and the text block below the bed.
fn words(sheet: &mut Sheet, unit: &'static str) {
    let mut fields = Section::new("Field", None);
    for (ix, data_row) in (0_u32..).zip(["BedLength", "BedWidth"]) {
        let mut field = Row { ix: Some(ix), ..Row::default() };
        put(&mut field.cells, "Value", Cell::with_formula(&format!("Prop.{data_row}"), None));
        put(&mut field.cells, "Format", string(WORDS_FORMAT));
        put(&mut field.cells, "Type", Cell::constant(Value::from_text("2")));
        fields.append_row(Arc::new(field));
    }
    sheet.insert_section(usize::MAX, Arc::new(fields));
    // The block hangs below the bed: its top is the bed's lower side.
    put(&mut sheet.cells, "VerticalAlign", Cell::constant(Value::from_text("0")));
    put(&mut sheet.cells, "TxtPinX", formula("Width*0.5", unit));
    put(&mut sheet.cells, "TxtPinY", held(0.0, unit));
    put(&mut sheet.cells, "TxtWidth", formula("MAX(TEXTWIDTH(TheText),Width)", unit));
    put(&mut sheet.cells, "TxtHeight", formula("TEXTHEIGHT(TheText,TxtWidth)", unit));
    put(&mut sheet.cells, "TxtLocPinX", formula("TxtWidth*0.5", unit));
    put(&mut sheet.cells, "TxtLocPinY", formula("TxtHeight", unit));
}
