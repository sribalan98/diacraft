use diacraft_doc::{Cell, Row, Section, Text, TextPart, Value};
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

/// A shape with a field that shows `shown` and whose row holds `formula` and its value `value`.
fn with_field(id: u32, formula: &str, value: &str, shown: &str) -> Shape {
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert("Value".into(), Cell::with_formula(formula, Some(Value::from_text(value))));
    row.cells.insert("Format".into(), Cell::constant(Value::from_text("esc(0)")).with_unit("STR"));
    let mut section = Section::new("Field", None);
    section.rows.push(Arc::new(row));
    let mut shape = Shape::new(id);
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Fld { ix: 0, text: Arc::from(shown) }], ..Text::default() }));
    shape
}

/// A drawing of one page that holds `shapes`.
fn page_of(shapes: Vec<Shape>) -> Document {
    let mut doc = DocBuilder::new().page(1, PageBuilder::new()).build();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

/// Puts `to` in the place of the shape `at` (a path) of page 1.
fn change(doc: &mut Document, at: &[u32], to: impl FnOnce(&mut Shape)) {
    to(crate::draw::shape_mut(doc, 1, at).unwrap());
}

fn set_value(shape: &mut Shape, value: &str) {
    let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Field", None)).unwrap();
    let row = Arc::make_mut(section.rows.iter_mut().next().unwrap());
    row.cells.insert("Value".into(), Cell::with_formula("2*1", Some(Value::from_text(value))));
}

fn paths(before: &Document, doc: &Document) -> Vec<Vec<u32>> {
    left_behind(before, doc).into_iter().flat_map(|(_, refs)| refs).map(|at| at.path).collect()
}

fn shown(doc: &Document, at: &[u32]) -> String {
    let shape = doc.shape(&ShapeRef { owner: Owner::Page(1), path: at.to_vec() }).unwrap();
    match shape.text.as_ref().unwrap().parts.first() {
        Some(TextPart::Fld { text, .. }) => text.to_string(),
        other => panic!("no field: {other:?}"),
    }
}

/// 200 shapes are four chunks: the rows that changed are found wherever they are, and no other shape is, whatever else of it the edit wrote.
#[test]
fn the_shapes_whose_field_rows_changed_are_found_and_no_other_is() {
    let before = page_of((1..=200).map(|id| with_field(id, "2*1", "1", "1")).collect());
    assert!(left_behind(&before, &before).is_empty());
    let mut doc = before.clone();
    for n in 0..200 {
        change(&mut doc, &[n], |shape| {
            Arc::make_mut(&mut shape.sheet).cells.insert("PinX".into(), Cell::constant(Value::from_text("7")));
        });
    }
    assert!(left_behind(&before, &doc).is_empty(), "a move changes no row of a field");
    for n in [3, 64, 199] {
        change(&mut doc, &[n], |shape| set_value(shape, "2"));
    }
    assert_eq!(paths(&before, &doc), [[3], [64], [199]]);
}

/// An edit that wrote a row and its text together, or a command that has refreshed the field already, is left as it is: the text shows what the row holds.
#[test]
fn a_text_that_shows_what_its_row_holds_is_not_behind_whatever_the_formula_gives() {
    let before = page_of(vec![with_field(1, "2*1", "1", "1"), with_field(2, "2*1", "1", "1")]);
    let mut doc = page_of(vec![with_field(1, "2*1", "7", "7"), with_field(2, "2*1", "7", "1")]);
    assert_eq!(paths(&before, &doc), [[1]]);
    follow_edit(&before, &mut doc);
    assert_eq!((shown(&doc, &[0]), shown(&doc, &[1])), ("7".to_owned(), "2".to_owned()));
}

/// The work of an edit that changed the rows of more shapes than it may refresh is bounded: the first of them are refreshed.
#[test]
fn an_edit_refreshes_the_first_10000_shapes_whose_rows_it_changed() {
    let count = u32::try_from(MAX_FOLLOWED).unwrap() + 5;
    let before = page_of((1..=count).map(|id| with_field(id, "2*1", "1", "1")).collect());
    let after = page_of((1..=count).map(|id| with_field(id, "2*1", "2", "1")).collect());
    let found = paths(&before, &after);
    assert_eq!((found.len(), found.last()), (MAX_FOLLOWED, Some(&vec![count - 6])));
}

/// A shape that is at another place in its list is compared with itself, and one the edit made is not compared.
#[test]
fn a_shape_is_found_by_its_id_where_the_list_changed_and_a_new_one_is_left_to_the_command_that_made_it() {
    let before = page_of((1..=130).map(|id| with_field(id, "2*1", "1", "1")).collect());
    let mut doc = before.clone();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.remove(0);
    assert!(left_behind(&before, &doc).is_empty(), "the shapes after the one taken out are what they were");
    change(&mut doc, &[0], |shape| set_value(shape, "2"));
    change(&mut doc, &[100], |shape| set_value(shape, "2"));
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).push_shape(Arc::new(with_field(900, "2*1", "2", "1")));
    assert_eq!(paths(&before, &doc), [[0], [100]]);
}

/// The members of a group are looked at, at any depth, and a shape that was given another master is not.
#[test]
fn a_member_is_found_in_its_group_and_a_shape_of_another_master_is_not() {
    let group = |id: u32, member: Shape| Shape { children: ShapeList::from_vec(vec![Arc::new(member)]), ..Shape::new(id) };
    let before = page_of(vec![group(1, group(2, with_field(3, "2*1", "1", "1"))), with_field(4, "2*1", "1", "1")]);
    let mut doc = before.clone();
    change(&mut doc, &[0, 0, 0], |shape| set_value(shape, "2"));
    change(&mut doc, &[1], |shape| {
        set_value(shape, "2");
        shape.master = Some(9);
    });
    assert_eq!(paths(&before, &doc), [vec![0, 0, 0]]);
    follow_edit(&before, &mut doc);
    assert_eq!(shown(&doc, &[0, 0, 0]), "2");
    assert_eq!(shown(&doc, &[1]), "1");
}

/// A shape with 1,000 `fld`s of one row, each showing `a`, whose row holds the text `value` and shows it as it is.
fn named_a_thousand_times(value: &str) -> Shape {
    let mut shape = with_field(1, "2*1", value, "a");
    let section = Arc::make_mut(&mut shape.sheet).section_mut(&SectionKey::new("Field", None)).unwrap();
    Arc::make_mut(section.rows.iter_mut().next().unwrap()).cells.insert("Format".into(), Cell::constant(Value::from_text("@")));
    Arc::make_mut(shape.text.as_mut().unwrap()).parts = vec![TextPart::Fld { ix: 0, text: Arc::from("a") }; 1_000];
    shape
}

/// A field named so often that its new text fits one text once and not as often as it is named keeps the text it shows, as a refresh leaves it: no edit after finds its shape behind again.
#[test]
fn a_field_too_long_for_all_its_places_is_not_found_behind_at_each_edit() {
    // One text takes 2,000 bytes and not 1,000 times 2,000 bytes. It takes 1,000 times 1,000 bytes.
    let holds = |value: &str| page_of(vec![named_a_thousand_times(value)]);
    let (before, first, second) = (holds("a"), holds(&"x".repeat(2_000)), holds(&"y".repeat(2_000)));
    assert_eq!([paths(&before, &first).len(), paths(&first, &second).len()], [0, 0], "a refresh keeps these texts, so none is asked for");
    assert_eq!(paths(&second, &holds(&"z".repeat(1_000))), [[0]], "all of these fit");
}
