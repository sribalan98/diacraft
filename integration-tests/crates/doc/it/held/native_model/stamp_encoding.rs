//! The stamps' bytes are the encoding `stamp.rs` documents, for each of the five kinds of stamp.

use std::sync::Arc;

use diacraft_doc::stamp::{Stamp, stamp_cells, stamp_row, stamp_rows_named, stamp_sections};
use diacraft_doc::test_support::stamp_section;
use diacraft_doc::{Cell, CellExtra, CellName, Passthrough, RawAttrs, RawElement, RawNode, Row, Section, Sheet, Value};

use super::{Fields, constant, kept_attr, sheet_of, sheet_with, text};

/// A `cells` stamp: the domain, the number of names, then for each name (sorted, once) the name and the cell: a presence byte, then the
/// formula's tag byte (0 none, 1 a formula of its own, 2 `Inh`, 3 `No Formula`), and after it for tags 0 and 3 the value as an option (0
/// none, 1 a number and its 8 bytes, 2 any other text and the text), for tag 1 the formula's text, and for tag 2 nothing; then the cell's
/// other attributes (their number, and each name and value) and what it keeps inside it (a presence byte, then the text as an option, the
/// nodes, the extension slot). No unit, no error and no cached result is hashed.
pub(super) fn stamp_cells_encoding() {
    let sheet = sheet_with(&[("LineWeight", constant("0.01").with_unit("IN"))]);
    let expected = Fields::of("cells").count(1).text("LineWeight").flag(true).bytes(&[0]).number(0.01).bare().stamp();
    assert_eq!(stamp_cells(&sheet, &["LineWeight"]), expected);
    assert_eq!(stamp_cells(&sheet, &["LineWeight"]).text(), format!("{:016x}", expected.0));
    // An absent cell, a formula of its own (its cached result, unit and error are left out), an inherited formula, a `No Formula` constant that is a
    // number, a constant that is a word, a negative zero, a cell with nothing, and two cells that keep things beside and inside them.
    let mut formula = Cell::with_formula("1+1", Some(Value::from_text("2"))).with_unit("IN");
    formula.error = Some(text("#N/A"));
    let no_formula = Cell { formula: diacraft_doc::FormulaSlot::NoFormula, value: Some(Value::from_text("7")), ..Cell::new() };
    // `H`: a formula with an attribute of its own and, inside it, a text and one kept element that holds one attribute and one text.
    let mut kept = Passthrough::new();
    kept.push(
        1,
        RawNode::Element(RawElement {
            name: text("e"),
            attrs: RawAttrs::from_pairs([("a", "b")]),
            children: vec![RawNode::Text(text("z")), RawNode::Comment(text("c")), RawNode::Pi { target: text("t"), data: text("d") }],
        }),
    );
    let inside = CellExtra { text: Some(text("t")), passthrough: kept, ..CellExtra::default() };
    let mut with_both = Cell::with_formula("x", None);
    with_both.raw = RawAttrs::from_pairs([("k", "v")]);
    with_both.extra = Some(Arc::new(inside));
    // `I`: a constant whose extension slot holds a native attribute and a VSDX element.
    let mut ext_cell = constant("1");
    let mut extra = CellExtra::default();
    extra.ext.make_mut().native = kept_attr("n", "1");
    extra.ext.make_mut().vsdx.0.push((text("V"), kept_attr("m", "2")));
    ext_cell.extra = Some(Arc::new(extra));
    let sheet = sheet_with(&[
        ("B", formula),
        ("C", Cell::inherited(Some(Value::from_text("5"))).with_unit("IN")),
        ("D", no_formula),
        ("E", constant("abc")),
        ("F", Cell { value: Some(Value::from_text("-0")), ..Cell::new() }),
        ("G", Cell::new()),
        ("H", with_both),
        ("I", ext_cell),
    ]);
    let expected = cells_stamp();
    assert_eq!(stamp_cells(&sheet, &["I", "H", "G", "F", "E", "D", "C", "B", "A"]), expected);
}

/// The fields of the cells A to G of the cells stamp.
fn cells_fields_first() -> Fields {
    Fields::of("cells")
        .count(9)
        .text("A")
        .flag(false) // absent
        .text("B")
        .flag(true)
        .bytes(&[1])
        .text("1+1")
        .bare() // a formula of its own
        .text("C")
        .flag(true)
        .bytes(&[2])
        .bare() // inherited
        .text("D")
        .flag(true)
        .bytes(&[3])
        .number(7.0)
        .bare() // No Formula, a constant that is a number
        .text("E")
        .flag(true)
        .bytes(&[0])
        .bytes(&[2])
        .text("abc")
        .bare() // a constant that is a word
        .text("F")
        .flag(true)
        .bytes(&[0])
        .number(0.0)
        .bare() // a negative zero is a zero
        .text("G")
        .flag(true)
        .bytes(&[0])
        .bytes(&[0])
        .bare() // no formula and no value
}

/// The expected stamp of the nine cells of the cells stamp.
fn cells_stamp() -> Stamp {
    cells_fields_first()
        .text("H")
        .flag(true)
        .bytes(&[1])
        .text("x")
        .count(1)
        .text("k")
        .text("v") // its other attributes
        .flag(true) // it keeps something inside it
        .flag(true)
        .text("t") // its text
        .count(1)
        .bytes(&1_u32.to_le_bytes()) // one node, after one typed child
        .bytes(&[0])
        .text("e")
        .count(1)
        .text("a")
        .text("b")
        .count(3) // an element, its name, its attributes, three children
        .bytes(&[1])
        .text("z")
        .bytes(&[2])
        .text("c")
        .bytes(&[3])
        .text("t")
        .text("d")
        .flag(false) // and no extension data
        .text("I")
        .flag(true)
        .bytes(&[0])
        .number(1.0)
        .count(0) // no other attributes
        .flag(true)
        .flag(false)
        .count(0) // it keeps something: no text, no nodes
        .flag(true) // an extension slot
        .count(0)
        .count(0) // its ODF side: no attributes, no nodes
        .count(1)
        .text("V")
        .count(1)
        .text("m")
        .text("2")
        .count(0) // one VSDX element, with one attribute
        .count(1)
        .text("n")
        .text("1")
        .count(0) // its native side: one attribute
        .stamp()
}

/// A `row` stamp: the domain, a Del byte, T as an option, the number of cells, then name and cell for each, in the cells' order.
pub(super) fn stamp_row_encoding() {
    let mut row = Row { del: true, row_type: Some(text("LineTo")), ..Row::default() };
    row.cells.insert(CellName::new("X"), constant("1"));
    let expected = Fields::of("row").flag(true).flag(true).text("LineTo").count(1).text("X").flag(true).bytes(&[0]).number(1.0).bare().stamp();
    assert_eq!(stamp_row(&row), expected);
}

/// A `sections` stamp: the domain, the number of names, each name, then for each section that matches, in the sheet's order: its name, its IX
/// as an option (4 bytes, little-endian), Del, its other attributes and its kept nodes, the number of cells and the cells, the number of rows,
/// and each row (IX, N and LocalName as options, T, Del, its other attributes and kept nodes, cells).
pub(super) fn stamp_sections_encoding() -> (Sheet, Fields) {
    let mut section = Section::new("Geometry", Some(2));
    section.cells.insert(CellName::new("NoFill"), constant("0"));
    section.raw = RawAttrs::from_pairs([("k", "v")]);
    section.passthrough.push(3, RawNode::Comment(text("c")));
    let mut row = Row { ix: Some(0), name: None, local_name: Some(text("L")), row_type: Some(text("MoveTo")), ..Row::default() };
    row.raw = RawAttrs::from_pairs([("a", "b")]);
    row.passthrough.push(0, RawNode::Comment(text("d")));
    row.cells.insert(CellName::new("X"), constant("1"));
    section.rows.push(Arc::new(row));
    let sheet = sheet_of(vec![Arc::new(section)]);
    let fields = Fields::of("sections")
        .count(1)
        .text("Geometry") // the domain and the names
        .text("Geometry")
        .flag(true)
        .bytes(&2_u32.to_le_bytes())
        .flag(false) // the section: name, IX, Del
        .count(1)
        .text("k")
        .text("v") // its other attributes
        .count(1)
        .bytes(&3_u32.to_le_bytes())
        .bytes(&[2])
        .text("c") // its kept node: after 3 typed children, a comment
        .count(1)
        .text("NoFill")
        .flag(true)
        .bytes(&[0])
        .number(0.0)
        .bare() // its cells
        .count(1) // its rows
        .flag(true)
        .bytes(&0_u32.to_le_bytes())
        .flag(false) // the row: IX, no N
        .flag(true)
        .text("L") // LocalName
        .flag(true)
        .text("MoveTo")
        .flag(false) // T, Del
        .count(1)
        .text("a")
        .text("b") // its other attributes
        .count(1)
        .bytes(&0_u32.to_le_bytes())
        .bytes(&[2])
        .text("d") // its kept node
        .count(1)
        .text("X")
        .flag(true)
        .bytes(&[0])
        .number(1.0)
        .bare(); // its cell
    assert_eq!(stamp_sections(&sheet, &["Geometry"]), fields.stamp());
    (sheet, fields)
}

/// A `section` stamp: the domain, the name asked for, the `IX` asked for as an option, and then, if there is such a section, it as
/// `sections` has it (the fields after the domain, the number of names and the name above). None found is the three fields alone.
pub(super) fn stamp_section_encoding(sheet: &Sheet, fields: &Fields) {
    let mut one = Fields::of("section").text("Geometry").flag(true).bytes(&2_u32.to_le_bytes());
    one.0.extend(fields.0[3..].iter().cloned());
    assert_eq!(stamp_section(sheet, "Geometry", Some(2)), one.stamp());
    assert_eq!(stamp_section(sheet, "Geometry", Some(9)), Fields::of("section").text("Geometry").flag(true).bytes(&9_u32.to_le_bytes()).stamp());
    assert_eq!(stamp_section(sheet, "Scratch", None), Fields::of("section").text("Scratch").flag(false).stamp());
}

/// A `rows` stamp: the domain, the section's name, the prefix, each row that matches as a row of a section, then their number.
pub(super) fn stamp_rows_encoding() {
    let mut user = Section::new("User", None);
    for (name, value) in [("ODFEq1", "1"), ("ODFMod1", "2"), ("Other", "3")] {
        let mut row = Row { name: Some(text(name)), ..Row::default() };
        row.cells.insert(CellName::new("Value"), constant(value));
        user.rows.push(Arc::new(row));
    }
    let sheet = sheet_of(vec![Arc::new(user)]);
    let expected = Fields::of("rows")
        .text("User")
        .text("ODFEq") // the domain, the section, the prefix
        .flag(false)
        .flag(true)
        .text("ODFEq1")
        .flag(false) // no LocalName
        .flag(false)
        .flag(false) // no T, no Del
        .count(0)
        .count(0) // no other attributes, no kept nodes
        .count(1)
        .text("Value")
        .flag(true)
        .bytes(&[0])
        .number(1.0)
        .bare() // the one row
        .count(1) // how many
        .stamp();
    assert_eq!(stamp_rows_named(&sheet, "User", "ODFEq"), expected);
}
