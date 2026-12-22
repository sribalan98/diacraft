use std::sync::Arc;

use diacraft_doc::alt_text::standard_row;
use diacraft_doc::{Row, Section, Sheet};

use super::*;

#[test]
fn content_escapes_what_xml_reserves_and_a_carriage_return_and_nothing_else() {
    assert_eq!(content("a & <b> \"c\" 'd'\te\nf"), "a &amp; &lt;b&gt; \"c\" 'd'\te\nf");
    assert_eq!(content("x\r\ny\r"), "x&#13;\ny&#13;");
    assert_eq!(content("  spaced  "), "  spaced  ");
    assert_eq!(content(""), "");
}

#[test]
fn an_element_is_made_under_the_prefix_and_refused_for_a_character_xml_cannot_hold() {
    assert_eq!(element("svg", "title", "A & B").unwrap(), "<svg:title>A &amp; B</svg:title>");
    assert_eq!(element("s1", "desc", "").unwrap(), "<s1:desc></s1:desc>");
    for bad in ["a\u{0}b", "a\u{1b}b", "a\u{fffe}b"] {
        assert!(matches!(element("svg", "title", bad), Err(WriteError::Unsupported(_))), "{bad:?}");
    }
    assert_eq!(local_of_row(TITLE_ROW), Some("title"));
    assert_eq!(local_of_row(DESCRIPTION_ROW), Some("desc"));
    assert_eq!(local_of_row("visDescription"), None);
}

fn sheet_with(rows: &[(&str, &str)]) -> Sheet {
    let mut section = Section::new("User", None);
    for (name, text) in rows {
        section.rows.push(Arc::new(standard_row(name, text)));
    }
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(section));
    sheet
}

#[test]
fn an_edit_is_the_text_of_each_own_row_that_changed_and_empty_for_one_that_is_gone() {
    let was = sheet_with(&[(TITLE_ROW, "Pump"), (DESCRIPTION_ROW, "Feeds")]);
    assert_eq!(edit_of(&was, &was), None);
    let now = sheet_with(&[(TITLE_ROW, "Valve"), (DESCRIPTION_ROW, "Feeds")]);
    assert_eq!(edit_of(&was, &now), Some(AltEdit { title: Some("Valve".to_owned()), description: None }));
    let cleared = sheet_with(&[(TITLE_ROW, ""), (DESCRIPTION_ROW, "Feeds")]);
    assert_eq!(edit_of(&was, &cleared), Some(AltEdit { title: Some(String::new()), description: None }));
    let gone = sheet_with(&[(DESCRIPTION_ROW, "Feeds")]);
    assert_eq!(edit_of(&was, &gone), Some(AltEdit { title: Some(String::new()), description: None }), "a row that is gone is an empty text");
    let added = sheet_with(&[(DESCRIPTION_ROW, "Feeds"), (TITLE_ROW, "New")]);
    assert_eq!(edit_of(&gone, &added), Some(AltEdit { title: Some("New".to_owned()), description: None }));
    assert_eq!(edit_of(&Sheet::default(), &Sheet::default()), None);
    // The same texts in rows of another order or form are no edit of the elements.
    let reordered = sheet_with(&[(DESCRIPTION_ROW, "Feeds"), (TITLE_ROW, "Pump")]);
    assert_eq!(edit_of(&was, &reordered), None);
}

#[test]
fn a_row_deleted_or_in_error_is_read_as_no_text_or_the_empty_text() {
    let changed = |change: &dyn Fn(&mut Row)| {
        let mut sheet = sheet_with(&[(TITLE_ROW, "Pump")]);
        let section = Arc::make_mut(sheet.sections.get_mut(0).unwrap());
        change(Arc::make_mut(section.rows.get_mut(0).unwrap()));
        sheet
    };
    assert_eq!(own(&changed(&|_| {}), TITLE_ROW), Some("Pump"));
    assert_eq!(own(&changed(&|row| row.del = true), TITLE_ROW), None);
    let in_error = changed(&|row| row.cells.get_mut("Value").unwrap().error = Some(Arc::from("#REF!")));
    assert_eq!(own(&in_error, TITLE_ROW), Some(""));
}

#[test]
fn the_rows_that_the_file_says_are_left_out_of_the_comparison_of_a_section() {
    let mut other = Row { name: Some(Arc::from("Other")), ..Row::default() };
    other.cells.insert("Value".into(), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
    let mut mixed = Section::new("User", None);
    mixed.rows.push(Arc::new(standard_row(TITLE_ROW, "Pump")));
    mixed.rows.push(Arc::new(other.clone()));
    let mut only = Section::new("User", None);
    only.rows.push(Arc::new(standard_row(DESCRIPTION_ROW, "Feeds")));
    let mut formula = Section::new("User", None);
    let mut computed = standard_row(TITLE_ROW, "x");
    computed.cells.insert("Value".into(), diacraft_doc::Cell::with_formula("Prop.Name", Some(diacraft_doc::Value::from_text("x"))).with_unit("STR"));
    formula.rows.push(Arc::new(computed));
    let kept = without_standard_rows(&[Arc::new(mixed), Arc::new(only), Arc::new(formula)]);
    assert_eq!(kept.len(), 2, "a section that holds nothing else is none");
    assert_eq!(kept.first().map(|s| s.rows.len()), Some(1));
    assert_eq!(kept.first().and_then(|s| s.rows.first()).and_then(|r| r.name.as_deref()), Some("Other"));
    assert_eq!(kept.get(1).map(|s| s.rows.len()), Some(1), "a row that is a formula is no row of the file's form");
}

#[test]
fn the_declaration_of_the_svg_prefix_is_found_among_those_made_and_empty_when_it_is_bound() {
    let pfx = |svg: &str, declare: &str| super::super::super::super::markup::emit::Pfx {
        draw: "draw".to_owned(),
        svg: svg.to_owned(),
        fo: "fo".to_owned(),
        style: "style".to_owned(),
        text: "text".to_owned(),
        declare: declare.to_owned(),
    };
    let declare = " xmlns:draw1=\"urn:d\" xmlns:svg1=\"urn:svg\" xmlns:fo1=\"urn:fo\"";
    assert_eq!(svg_declaration(&pfx("svg1", declare)), " xmlns:svg1=\"urn:svg\"");
    assert_eq!(svg_declaration(&pfx("svg", declare)), "");
    assert_eq!(svg_declaration(&pfx("svg", "")), "");
}
