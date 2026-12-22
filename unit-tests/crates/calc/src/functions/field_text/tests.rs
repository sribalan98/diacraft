use std::sync::Arc;

use super::*;

// ---- a text inherited from a master ------------------------------------------------------------------------------------------------------

use diacraft_doc::{Cell, Document, Owner, Resolver, RowKey, TextPart, Value as Held};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

fn text(s: &str) -> Value {
    Value::Text(Arc::from(s))
}

#[test]
fn a_text_is_itself_with_no_picture_and_a_number_is_plain_digits() {
    assert_eq!(field_text(&text("Ann"), "", None).as_deref(), Some("Ann"));
    assert_eq!(field_text(&text("Ann"), "  ", None).as_deref(), Some("Ann"));
    assert_eq!(field_text(&Value::Number(Quantity::new(3.0, Unit::Unitless)), "", None).as_deref(), Some("3"));
    assert_eq!(field_text(&Value::Number(Quantity::new(2.5, Unit::Unitless)), "", None).as_deref(), Some("2.5"));
}

#[test]
fn a_length_in_the_drawings_default_unit_shows_in_inches() {
    let width = Value::Number(Quantity::new(3.0, Unit::DrawingDefault));
    assert_eq!(field_text(&width, "0.00 u", None), field_text(&Value::Number(Quantity::new(3.0, Unit::Inch)), "0.00 u", None));
    assert!(field_text(&width, "0.00 u", None).is_some_and(|s| s.starts_with("3.00")));
}

#[test]
fn a_picture_shapes_the_value() {
    assert_eq!(field_text(&Value::Number(Quantity::new(12.4321, Unit::Unitless)), "0.00", None).as_deref(), Some("12.43"));
    assert_eq!(field_text(&text("ann"), "@", None).as_deref(), Some("ann"));
    // 2025-01-02 as a serial.
    let serial = crate::iso_to_serial("2025-01-02T00:00:00").expect("a date");
    let date = Value::date(serial);
    assert_eq!(field_text(&date, "yyyy-MM-dd", None).as_deref(), Some("2025-01-02"));
    assert_eq!(field_text(&date, "MMMM d, yyyy", None).as_deref(), Some("January 2, 2025"));
    assert_eq!(field_text(&date, &field_picture(204), None).as_deref(), Some("2025-01-02"));
}

#[test]
fn the_clock_and_the_property_text_of_a_unix_time_are_the_utc_calendar_shifted_by_the_offset() {
    // 2026-01-01T00:00:00Z.
    let seconds = 1_767_225_600;
    assert_eq!(utc_iso(seconds).as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(clock_at(seconds, 0).now.map(|d| d.to_string()).as_deref(), Some("2026-01-01T00:00:00"));
    assert_eq!(clock_at(seconds, 3_600).now.map(|d| d.to_string()).as_deref(), Some("2026-01-01T01:00:00"));
    assert_eq!(clock_at(seconds, -3_600).now.map(|d| d.to_string()).as_deref(), Some("2025-12-31T23:00:00"));
    assert_eq!(clock_at(seconds, 3_600).utc_offset_seconds, 3_600);
    // Past the years the calendar holds there is no time, and no panic.
    assert_eq!(utc_iso(i64::MAX), None);
    assert_eq!(clock_at(i64::MIN, 0).now, None);
}

#[test]
fn a_date_with_no_picture_and_a_value_with_no_text_say_nothing() {
    let date = Value::date(crate::iso_to_serial("2025-01-02T00:00:00").expect("a date"));
    assert_eq!(field_text(&date, "", None), None);
    assert_eq!(field_text(&Value::Error(crate::CellError::Na), "0", None), None);
    assert_eq!(field_text(&Value::unsupported("NOW"), "yyyy", None), None);
    // A picture that is not one is no text, not a panic.
    assert_eq!(field_text(&text("x"), &"0".repeat(5_000), None), None);
}

fn addr(ix: u32, cell: &str) -> diacraft_doc::CellAddr {
    diacraft_doc::CellAddr::in_row("Field", None, RowKey::Ix(ix), cell)
}

fn fld(ix: u32, shown: &str) -> TextPart {
    TextPart::Fld { ix, text: Arc::from(shown) }
}

/// A master shape 6 whose text is `parts`, with `Field` rows `(ix, formula, cached, format, type)`, and on page 1 instance 10 of it with the cells `own` (address, cell).
fn instance(parts: Vec<TextPart>, rows: &[(u32, &str, &str, &str, &str)], own: Vec<(diacraft_doc::CellAddr, Cell)>) -> Document {
    let mut master = ShapeBuilder::new(6).cell("Width", "2").cell("Height", "1").text_parts(parts);
    for (ix, formula, cached, format, kind) in rows {
        master = master
            .set(addr(*ix, "Value"), Cell::with_formula(formula, Some(Held::from_text(cached))))
            .set(addr(*ix, "Format"), Cell::constant(Held::from_text(format)))
            .set(addr(*ix, "Type"), Cell::constant(Held::from_text(kind)));
    }
    let mut shape = ShapeBuilder::new(10).master(1).cell("PinX", "2").cell("PinY", "2");
    for (at, cell) in own {
        shape = shape.set(at, cell);
    }
    DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, PageBuilder::new().shape(shape)).build()
}

fn shown_on(doc: &Document) -> Vec<String> {
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(1), 10).expect("the instance");
    let parts = res.master_step(&at).ok().flatten().and_then(|step| res.shape(&step.shape)).and_then(|m| m.text.clone()).expect("the master's text");
    inherited_parts(&res, &at, &parts.parts)
        .iter()
        .filter_map(|p| match p {
            TextPart::Chars(c) => Some(c.to_string()),
            TextPart::Fld { text, .. } => Some(text.to_string()),
            _ => None,
        })
        .collect()
}

fn cached(v: &str) -> Cell {
    Cell::inherited(Some(Held::from_text(v)))
}

#[test]
fn an_inherited_field_shows_the_instances_own_row_through_the_masters_format() {
    // The instance's cache, not the master's characters.
    let doc = instance(
        vec![fld(0, "Plain tag")],
        &[(0, "Prop.Label", "Plain tag", "@", "0")],
        vec![(addr(0, "Value"), cached("Amber parcel").with_unit("STR"))],
    );
    assert_eq!(shown_on(&doc), ["Amber parcel"]);
    // A second field with a number picture shows the instance's 7 as `7.0`, beside the characters between.
    let doc = instance(
        vec![fld(0, "Plain tag"), TextPart::Chars(Arc::from(" ")), fld(1, "1.0")],
        &[(0, "Prop.Label", "Plain tag", "@", "0"), (1, "Prop.Size", "1", "0.0", "2")],
        vec![(addr(0, "Value"), cached("Amber parcel").with_unit("STR")), (addr(1, "Value"), cached("7"))],
    );
    assert_eq!(shown_on(&doc), ["Amber parcel", " ", "7.0"]);
}

#[test]
fn a_date_row_cached_as_a_plain_number_is_a_date_serial() {
    // `Type` 5, the instance's 46000 with no unit, through the date picture.
    let doc = instance(vec![fld(0, "1/1/2020")], &[(0, "NOW()", "43831", "{{yyyy-MM-dd}}", "5")], vec![(addr(0, "Value"), cached("46000"))]);
    assert_eq!(shown_on(&doc), ["2025-12-09"]);
    assert_eq!(as_field_value(Value::num(46000.0), Some(5.0)), Value::date(46000.0));
    assert_eq!(as_field_value(Value::num(46000.0), Some(2.0)), Value::num(46000.0), "only a date row");
    assert_eq!(as_field_value(text("x"), Some(5.0)), text("x"));
}

#[test]
fn a_row_the_instance_does_not_hold_and_a_value_with_no_text_show_the_masters_characters() {
    // No cell of the row on the instance: the master's displayed form stands, and the parts are the master's own.
    let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "@", "0")], vec![]);
    assert_eq!(shown_on(&doc), ["Plain tag"]);
    let res = Resolver::new(&doc);
    let at = doc.find_shape(Owner::Page(1), 10).expect("the instance");
    let parts = vec![fld(0, "Plain tag")];
    assert!(matches!(inherited_parts(&res, &at, &parts), Cow::Borrowed(_)), "nothing changed is nothing copied");
    assert_eq!(saved_field_text(&res, &at, 0, None), None);
    // An error and a colour that no number names have no text.
    let error = Cell { error: Some(Arc::from("#REF!")), ..cached("x") };
    let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "@", "0")], vec![(addr(0, "Value"), error)]);
    assert_eq!(shown_on(&doc), ["Plain tag"]);
    let doc = instance(vec![fld(0, "Plain tag")], &[(0, "Prop.Label", "Plain tag", "0", "2")], vec![(addr(0, "Value"), cached("#123456"))]);
    assert_eq!(shown_on(&doc), ["Plain tag"]);
    // A text with no field is borrowed whatever the instance holds.
    let plain = vec![TextPart::Chars(Arc::from("Tag"))];
    assert!(matches!(inherited_parts(&res, &at, &plain), Cow::Borrowed(_)));
}

#[test]
fn an_inherited_field_that_caches_a_colour_shows_the_number_that_names_it() {
    // The fixed palette's 0 to 23, else the `IX` of the `Colors` entry that holds the colour, through the `Format` as any number.
    let colours = |cached_value: &str, unit: Option<&str>, format: &str| {
        let value = cached(cached_value);
        let value = match unit {
            Some(u) => value.with_unit(u),
            None => value,
        };
        let mut doc = instance(vec![fld(0, "<missing>")], &[(0, "User.Swatch", "0", format, "2")], vec![(addr(0, "Value"), value)]);
        doc.colors = Arc::new(vec![
            diacraft_doc::ColorEntry { ix: 24, rgb: Arc::from("#FFFFFF") },
            diacraft_doc::ColorEntry { ix: 57, rgb: Arc::from("#245887") },
            diacraft_doc::ColorEntry { ix: 58, rgb: Arc::from("#245887") },
        ]);
        shown_on(&doc)
    };
    assert_eq!(colours("#245887", Some("COLOR"), "0"), ["57"], "the first entry that holds it");
    assert_eq!(colours("#245887", None, "0.0"), ["57.0"], "through the picture");
    assert_eq!(colours("#FF0000", Some("COLOR"), "0"), ["2"]);
    assert_eq!(colours("#ffffff", Some("COLOR"), "0"), ["1"], "the palette's number, though the table holds it too");
    assert_eq!(colours("#245887", Some("COLOR"), ""), ["57"], "no format");
    assert_eq!(colours("#123456", Some("COLOR"), "0"), ["<missing>"], "no number names it");
    assert_eq!(colours("5", Some("COLOR"), "0"), ["5"], "a colour written as its number");
}

#[test]
fn a_text_of_more_fields_than_are_worked_out_shows_the_masters_characters_past_them() {
    let count = u32::try_from(MAX_INHERITED_FIELDS).expect("fits") + 2;
    let parts: Vec<TextPart> = (0..count).map(|ix| fld(ix, "m")).collect();
    let rows: Vec<(u32, String)> = (0..count).map(|ix| (ix, format!("{ix}"))).collect();
    let mut own = Vec::new();
    for (ix, v) in &rows {
        own.push((addr(*ix, "Value"), cached(v)));
    }
    let doc = instance(parts, &[(0, "1", "1", "0", "2")], own);
    let shown = shown_on(&doc);
    assert_eq!(shown.len(), count as usize);
    assert_eq!(shown.first().map(String::as_str), Some("0"));
    assert_eq!(shown.last().map(String::as_str), Some("m"), "past the cap the master's characters stand");
}
