use diacraft_doc::{Cell, Value};

use super::{length_cell, text_cell};

#[test]
fn a_length_cell_writes_a_negative_zero_as_zero_with_its_formula_or_without() {
    for value in [-0.0, -1.0e-12, 1.0e-12] {
        assert_eq!(length_cell(None, value), Cell::constant(Value::from_text("0")).with_unit("IN"), "{value:e}");
        assert_eq!(length_cell(Some("Width*0"), value), Cell::with_formula("Width*0", Some(Value::from_text("0"))).with_unit("IN"), "{value:e}");
    }
}

#[test]
fn a_text_with_a_quote_writes_the_quote_twice_in_its_formula() {
    let cell = text_cell("say \"hi\"");
    assert_eq!(cell.formula.text(), Some("\"say \"\"hi\"\"\""));
    assert_eq!(cell.value.as_ref().map(|value| value.text()), Some("say \"hi\""));
    assert_eq!(cell.unit.as_deref(), Some("STR"));
}
