use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::say_none;
use crate::ext::native::Display;
use crate::read::values::names::Ns;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

fn op(local: &'static str, value: &str) -> Op {
    Op { prop: GRAPHIC, ns: Ns::Draw, local, val: Val::Text(value.to_owned()) }
}

/// The attributes, the cells written natively and what the reader makes, for a connector whose sheet holds `LinePattern` as `pattern`.
fn said(pattern: Option<&str>, ops: Vec<Op>) -> (Vec<Op>, Vec<&'static str>, Display) {
    let mut sheet = Sheet::default();
    if let Some(value) = pattern {
        sheet.cells.insert(CellName::new("LinePattern"), Cell::constant(Value::from_text(value)));
    }
    let (mut ops, mut names, mut display) = (ops, vec!["LineColor", "LinePattern"], Display::default());
    say_none(&sheet, &mut ops, &mut names, &mut display);
    (ops, names, display)
}

#[test]
fn a_dashed_line_is_said_to_be_none_and_its_pattern_is_carried_against_the_readers_cell() {
    let (ops, names, display) = said(Some("2"), vec![op("stroke", "dash"), op("stroke-dash", "Dash_20_2"), op("fill", "none")]);
    assert_eq!(ops, [op("fill", "none"), op("stroke", "none")]);
    assert_eq!(names, ["LineColor"]);
    let zero = Value::from_number(0.0).map(Cell::constant);
    assert_eq!((display.native, display.adds), (vec![("LinePattern", zero)], Vec::new()));
}

#[test]
fn a_connector_with_no_pattern_of_its_own_has_the_readers_cell_taken_out_again() {
    let (ops, _, display) = said(None, Vec::new());
    assert_eq!((ops, display.adds), (vec![op("stroke", "none")], vec!["LinePattern"]));
}

#[test]
fn a_line_that_is_none_already_is_left_as_it_is() {
    let (ops, names, display) = said(Some("0"), vec![op("stroke", "none")]);
    assert_eq!((ops, names, display), (vec![op("stroke", "none")], vec!["LineColor", "LinePattern"], Display::default()));
}
