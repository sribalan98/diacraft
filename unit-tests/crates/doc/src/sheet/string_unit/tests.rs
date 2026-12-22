use super::*;
use crate::sheet::cell::FormulaSlot;
use crate::sheet::name::CellName;
use crate::sheet::value::Value;
use crate::sheet::{Row, Section};

impl Sheet {
    fn lacks_string_units(&self) -> bool {
        sheet_lacks_with(self, lacks_any)
    }

    fn fit_untyped_string_units(&mut self) -> bool {
        self.fit_with(lacks_untyped)
    }
}

fn text(t: &str) -> Cell {
    Cell::constant(Value::from_text(t))
}

#[test]
fn a_text_cell_of_a_text_kind_holds_str_whatever_it_reads_as() {
    for t in ["Name", "", "0001", "1.5"] {
        assert!(text(t).lacks_string_unit(Some("Property"), "Label"), "{t:?}");
    }
    assert!(text("{<211>}").lacks_string_unit(Some("Field"), "Format"));
    assert!(!text("Name").with_unit("STR").lacks_string_unit(Some("Property"), "Label"), "it says it already");
    assert!(!text("Name").with_unit("IN").lacks_string_unit(Some("Property"), "Label"), "a unit that is there is not replaced");
    assert!(!Cell::new().lacks_string_unit(Some("Property"), "Label"), "no value, no text");
}

#[test]
fn a_value_of_any_kind_holds_str_when_it_reads_as_a_text() {
    assert!(text("Ann Lee").lacks_string_unit(Some("Property"), "Value"));
    assert!(text("Container").lacks_string_unit(Some("User"), "Value"));
    assert!(
        Cell { formula: FormulaSlot::Inherit, ..text("Chief") }.lacks_string_unit(Some("Field"), "Value"),
        "an inherited formula with a cached text"
    );
    assert!(text("x").lacks_string_unit(Some("Scratch"), "A"));
    for left in ["12", "", "1.#INF", "Themed", "#FF8000"] {
        assert!(!text(left).lacks_string_unit(Some("Property"), "Value"), "{left:?} is no text");
    }
    assert!(!text("x").lacks_string_unit(Some("Field"), "EditMode"));
}

#[test]
fn a_cell_of_another_kind_is_left_alone() {
    assert!(!text("abc").lacks_string_unit(None, "PinX"));
    assert!(!text("#FF0000").lacks_string_unit(None, "FillForegnd"));
    assert!(!text("abc").lacks_string_unit(Some("Property"), "Type"));
    assert!(!text("abc").lacks_string_unit(Some("Hyperlink"), "NoSuchCell"));
    assert!(!text("abc").lacks_string_unit(None, "TextColor"), "a cell under the sheet that is vAny is not a value");
}

#[test]
fn a_sheet_is_fitted_where_it_needs_it_and_shares_the_rest() {
    let mut row = Row { name: Some(Arc::from("Name")), ..Row::default() };
    row.cells.insert(CellName::new("Value"), text("Ann"));
    row.cells.insert(CellName::new("Label"), text("Name"));
    row.cells.insert(CellName::new("Type"), text("0"));
    let mut section = Section::new("Property", None);
    section.rows.push(Arc::new(row));
    let mut quiet = Section::new("Actions", None);
    quiet.rows.push(Arc::new(Row { name: Some(Arc::from("A")), ..Row::default() }));
    let quiet = Arc::new(quiet);
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    sheet.sections.push(Arc::clone(&quiet));
    assert!(sheet.fit_string_units());
    let held = sheet.sections.first().and_then(|s| s.rows.first()).expect("the row");
    let unit = |name: &str| held.cells.get(name).and_then(|c| c.unit.as_deref().map(str::to_owned));
    assert_eq!((unit("Value"), unit("Label"), unit("Type")), (Some("STR".to_owned()), Some("STR".to_owned()), None));
    assert!(sheet.sections.get(1).is_some_and(|s| Arc::ptr_eq(s, &quiet)), "a section that needs nothing is the same allocation");
    assert!(!sheet.fit_string_units(), "and a second pass changes nothing");
}

#[test]
fn only_the_value_of_a_user_or_field_row_is_an_untyped_text() {
    for (section, name) in [("User", "Value"), ("Field", "Value")] {
        assert!(text("Container").lacks_untyped_string_unit(Some(section), name, None), "{section}/{name}");
        assert!(
            Cell { formula: FormulaSlot::Inherit, ..text("web-01") }.lacks_untyped_string_unit(Some(section), name, None),
            "an inherited formula with a cached text, {section}/{name}"
        );
    }
    // A `Property` row's `Value` is typed by its `Type`, and a cell of a text kind carries no unit in the files of the program that opens them: neither is one of these.
    assert!(!text("Ann").lacks_untyped_string_unit(Some("Property"), "Value", None));
    assert!(!text("Name").lacks_untyped_string_unit(Some("Property"), "Label", None));
    assert!(!text("a").lacks_untyped_string_unit(Some("User"), "Prompt", None));
    assert!(!text("a").lacks_untyped_string_unit(Some("Field"), "Format", None));
    assert!(!text("x").lacks_untyped_string_unit(Some("Scratch"), "A", None));
    assert!(!text("x").lacks_untyped_string_unit(None, "Value", None), "a cell under the sheet is no row's value");
    // What is no text, and what says a unit already, is left as it is.
    for left in ["12", "", "1.#INF", "Themed", "#FF8000"] {
        assert!(!text(left).lacks_untyped_string_unit(Some("User"), "Value", None), "{left:?} is no text");
    }
    assert!(!text("Container").with_unit("STR").lacks_untyped_string_unit(Some("User"), "Value", None));
    assert!(!text("Container").with_unit("IN").lacks_untyped_string_unit(Some("User"), "Value", None));
    assert!(!Cell::new().lacks_untyped_string_unit(Some("User"), "Value", None), "no value, no text");
}

#[test]
fn a_sheet_is_given_the_unit_of_its_untyped_texts_alone_and_shares_the_rest() {
    let row_of = |name: &str, cells: &[(&str, &str)]| {
        let mut row = Row { name: Some(Arc::from(name)), ..Row::default() };
        for (cell, value) in cells {
            row.cells.insert(CellName::new(cell), text(value));
        }
        Arc::new(row)
    };
    let mut user = Section::new("User", None);
    user.rows.push(row_of("msvStructureType", &[("Value", "Container"), ("Prompt", "kind")]));
    let mut property = Section::new("Property", None);
    property.rows.push(row_of("Name", &[("Value", "Ann"), ("Label", "Name")]));
    let property = Arc::new(property);
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(user));
    sheet.sections.push(Arc::clone(&property));
    assert!(sheet.lacks_untyped_string_units());
    assert!(sheet.fit_untyped_string_units());
    let unit = |section: usize, name: &str| {
        sheet.sections.get(section).and_then(|s| s.rows.first()).and_then(|r| r.cells.get(name)).and_then(|c| c.unit.as_deref().map(str::to_owned))
    };
    assert_eq!((unit(0, "Value"), unit(0, "Prompt")), (Some("STR".to_owned()), None), "the value of the user row, and not its prompt");
    assert_eq!((unit(1, "Value"), unit(1, "Label")), (None, None), "the property row is not touched");
    assert!(sheet.sections.get(1).is_some_and(|s| Arc::ptr_eq(s, &property)), "a section that needs nothing is the same allocation");
    assert!(!sheet.lacks_untyped_string_units() && !sheet.fit_untyped_string_units(), "and a second pass changes nothing");
    // The pass for every text is another pass: it still finds the property row and the prompt.
    assert!(sheet.lacks_string_units());
}

fn row_of(cells: &[(&str, &str)]) -> Row {
    let mut row = Row { name: Some(Arc::from("r")), ..Row::default() };
    for (name, value) in cells {
        row.cells.insert(CellName::new(name), text(value));
    }
    row
}

#[test]
fn a_field_row_whose_type_says_it_is_no_string_is_typed_by_it() {
    // A date field caches a date: its `Value` is the date's to say, and is no string whatever its text reads as.
    for (ty, string) in [("0", true), ("5", false), ("2", false), ("6", false), ("7", false), ("3", false)] {
        let row = row_of(&[("Type", ty), ("Value", "27 novembre 2026")]);
        let value = row.cells.get("Value").expect("the value");
        assert_eq!(value.lacks_untyped_string_unit(Some("Field"), "Value", Some(&row)), string, "Type {ty}");
    }
    // A row with no `Type` (the cell an instance holds over its master's row), one whose `Type` is no number and the cell asked of with no row say nothing: a text is a string.
    let none = row_of(&[("Value", "web-01")]);
    assert!(none.cells.get("Value").is_some_and(|c| c.lacks_untyped_string_unit(Some("Field"), "Value", Some(&none))));
    let odd = row_of(&[("Type", "five"), ("Value", "web-01")]);
    assert!(odd.cells.get("Value").is_some_and(|c| c.lacks_untyped_string_unit(Some("Field"), "Value", Some(&odd))));
    assert!(text("web-01").lacks_untyped_string_unit(Some("Field"), "Value", None));
}

#[test]
fn a_sheet_leaves_the_value_of_a_typed_field_row_and_gives_the_unit_to_the_string_rows_beside_it() {
    let mut field = Section::new("Field", None);
    field.rows.push(Arc::new(row_of(&[("Type", "5"), ("Value", "27 novembre 2026")])));
    field.rows.push(Arc::new(row_of(&[("Type", "0"), ("Value", "plan.odg")])));
    field.rows.push(Arc::new(row_of(&[("Value", "web-01")])));
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(field));
    assert!(sheet.fit_untyped_string_units());
    let unit = |at: usize| {
        sheet.sections.first().and_then(|s| s.rows.get(at)).and_then(|r| r.cells.get("Value")).and_then(|c| c.unit.as_deref().map(str::to_owned))
    };
    assert_eq!((unit(0), unit(1), unit(2)), (None, Some("STR".to_owned()), Some("STR".to_owned())), "the date row stays, the others are strings");
    assert!(!sheet.lacks_untyped_string_units() && !sheet.fit_untyped_string_units());
}

/// A drawing that came from a package of a VSDX file whose extended properties say `application` (or say none).
fn from_a_package(application: Option<&str>) -> crate::parts::document::Document {
    use crate::parts::package::{Kept, VsdxHeld};
    use crate::sheet::raw::{Passthrough, Placed, RawAttrs, RawElement, RawNode};
    let mut held = VsdxHeld::default();
    let mut kept = Kept::default();
    if let Some(name) = application {
        let element = RawElement { name: Arc::from("Application"), attrs: RawAttrs::new(), children: vec![RawNode::Text(Arc::from(name))] };
        kept.kept = Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element(element) }]);
    }
    held.props_rest.push((Arc::from("Properties"), kept));
    let mut doc = crate::parts::document::Document::empty();
    doc.vsdx = Some(Arc::new(held));
    doc
}

#[test]
fn the_units_are_diacraft_s_to_state_in_a_drawing_of_no_package_or_of_a_package_that_names_diacraft() {
    assert!(units_are_ours_to_state(&crate::parts::document::Document::empty()), "a drawing that came from no package");
    assert!(units_are_ours_to_state(&from_a_package(Some("DiaCraft"))));
    assert!(units_are_ours_to_state(&from_a_package(Some("  DiaCraft\n"))), "white space round the name is none");
    for other in ["Other Writer 9", "Quill Draw 3", "diacraft", "DiaCraft 2", ""] {
        assert!(!units_are_ours_to_state(&from_a_package(Some(other))), "{other:?}");
    }
    assert!(!units_are_ours_to_state(&from_a_package(None)), "a package whose properties name no program is another program's");
}

#[test]
fn the_application_a_package_names_is_read_from_what_the_reader_held_of_it() {
    assert_eq!(
        from_a_package(Some("Other Writer 9")).vsdx.as_deref().and_then(crate::parts::package::VsdxHeld::application).as_deref(),
        Some("Other Writer 9")
    );
    assert_eq!(from_a_package(None).vsdx.as_deref().and_then(crate::parts::package::VsdxHeld::application), None);
    // A name is cut to 64 characters, as the report of a read is.
    let long = "x".repeat(200);
    assert_eq!(
        from_a_package(Some(&long)).vsdx.as_deref().and_then(crate::parts::package::VsdxHeld::application).map(|n| n.chars().count()),
        Some(64)
    );
}
