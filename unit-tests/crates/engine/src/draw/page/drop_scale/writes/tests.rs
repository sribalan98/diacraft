use super::*;

/// The factor and a length are written with all their digits, the factor as a plain value with no unit and no formula.
#[test]
fn the_factor_is_a_plain_value_with_all_its_digits_and_a_length_has_the_unit() {
    let r = 1.0 / 96.0;
    let cell = factor_cell(r);
    assert!(cell.unit.is_none() && matches!(cell.formula, FormulaSlot::Absent));
    assert_eq!(cell.value.as_ref().and_then(Value::number), Some(r));
    let width = exact_length(r * 3.0);
    assert_eq!(width.unit.as_deref(), Some("IN"));
    assert_eq!(width.value.as_ref().and_then(Value::number), Some(r * 3.0));
}
