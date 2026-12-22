use std::sync::Arc;

use diacraft_doc::{Cell, Document, Shape, ShapeList, Value};

use super::super::tests::{drawing, instance, master, naming};
use super::Uses;

/// A cell of page `at` of `doc` holding `formula`.
fn page_cell(doc: &mut Document, at: usize, cell: &str, formula: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    Arc::make_mut(&mut page.sheet).cells.insert(cell.into(), Cell::with_formula(formula, Value::from_number(1.0)));
}

#[test]
fn a_deleted_shape_and_what_is_below_it_use_nothing() {
    let mut gone = instance(1, 1);
    gone.del = true;
    let mut kept = Shape::new(2);
    let mut below = instance(3, 1);
    below.del = false;
    kept.children = ShapeList::from_vec(vec![Arc::new(below)]);
    kept.del = true;
    let doc = drawing(vec![master(1, "Box")], vec![gone, kept]);
    assert_eq!(Uses::scan(&doc).of(1), None);
}

#[test]
fn a_name_that_finds_a_master_by_its_universal_name_is_said_and_one_by_its_id_is_not() {
    let mut dash = master(1, "Dash");
    dash.unique_id = Some(Arc::from("{AAAAAAAA-0000-0000-0000-000000000001}"));
    let doc = drawing(vec![dash], vec![naming(1, "LinePattern", "{aaaaaaaa-0000-0000-0000-000000000001}")]);
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1).map(|u| u.shapes), Some(1));
    assert!(!uses.is_named_by_universal_name(1));
    let doc = drawing(vec![master(1, "Dash")], vec![naming(1, "LinePattern", "dash")]);
    assert!(Uses::scan(&doc).is_named_by_universal_name(1));
    let plain = drawing(vec![master(1, "Dash")], vec![instance(1, 1)]);
    assert!(!Uses::scan(&plain).is_named_by_universal_name(1));
}

#[test]
fn a_page_that_names_a_colour_set_uses_it() {
    let mut doc = drawing(vec![master(1, "Palette"), master(2, "Other")], vec![]);
    page_cell(&mut doc, 0, "ColorSchemeIndex", "USE(\"Palette\")+65281");
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1).map(|u| (u.pages, u.shapes, u.styles)), Some((1, 0, 0)));
    assert_eq!(uses.of(2), None);
}

#[test]
fn a_use_in_any_cell_or_inside_a_longer_formula_or_in_another_letter_case_counts() {
    let mut inside = Shape::new(1);
    Arc::make_mut(&mut inside.sheet).cells.insert("LineColor".into(), Cell::with_formula("IF(Width>1,USE(\"dash\"),0)", Value::from_number(1.0)));
    let doc = drawing(vec![master(1, "Dash")], vec![inside, naming(2, "Width", "DASH")]);
    assert_eq!(Uses::scan(&doc).of(1).map(|u| u.shapes), Some(2));
}

#[test]
fn another_master_that_names_a_master_uses_it_and_a_master_that_names_itself_does_not() {
    let mut doc = drawing(vec![master(1, "Dash"), master(2, "Box")], vec![]);
    let boxed = Arc::make_mut(doc.masters.get_mut(1).unwrap());
    boxed.shapes = ShapeList::from_vec(vec![Arc::new(naming(5, "LinePattern", "Dash")), Arc::new(naming(6, "LinePattern", "Box"))]);
    Arc::make_mut(&mut boxed.sheet).cells.insert("ColorSchemeIndex".into(), Cell::with_formula("USE(\"Dash\")", Value::from_number(1.0)));
    let uses = Uses::scan(&doc);
    assert_eq!(uses.of(1).map(|u| (u.shapes, u.masters)), Some((1, 1)));
    assert_eq!(uses.of(2), None, "a master's own shapes do not use it");
}
