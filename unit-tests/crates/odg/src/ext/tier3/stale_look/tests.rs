//! Which inherited cells of a look another program's edit makes stale.

use diacraft_doc::{Cell, CellName, FormulaSlot, Sheet, Value};

use super::*;

/// What the cell `name`, inherited with the value `was`, is judged beside a markup that says `now`.
fn judged(name: &'static str, formula: FormulaSlot, was: f64, now: Option<f64>) -> Vec<&'static str> {
    let constant = |v: f64| Cell::constant(Value::from_number(v).unwrap());
    let mut t = Tier2::default();
    t.cells.insert(CellName::new(name), Cell { formula, ..constant(was) });
    let mut native = Sheet::default();
    if let Some(now) = now {
        native.cells.insert(CellName::new(name), constant(now));
    }
    stale_look(&t, &native)
}

#[test]
fn an_inherited_look_is_stale_when_the_markup_says_another_value() {
    for name in ["LineWeight", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin"] {
        assert_eq!(judged(name, FormulaSlot::Inherit, 0.03, Some(0.0304)), Vec::<&str>::new(), "{name}: the grid of another program");
        assert_eq!(judged(name, FormulaSlot::Inherit, 0.03, Some(0.032)), [name], "{name}: another length");
    }
    for name in ["FillForegndTrans", "LineColorTrans"] {
        assert_eq!(judged(name, FormulaSlot::Inherit, 0.335, Some(0.34)), Vec::<&str>::new(), "{name}: a whole hundredth");
        assert_eq!(judged(name, FormulaSlot::Inherit, 0.33, Some(0.34)), [name], "{name}: another share");
    }
    assert_eq!(judged("VerticalAlign", FormulaSlot::Inherit, 1.0, Some(2.0)), ["VerticalAlign"]);
}

#[test]
fn what_the_markup_does_not_say_and_what_a_shape_says_itself_is_not_stale() {
    assert_eq!(judged("LineWeight", FormulaSlot::Inherit, 0.03, None), Vec::<&str>::new(), "no attribute");
    assert_eq!(judged("LineWeight", Cell::with_formula("0.01*3", None).formula, 0.03, Some(0.2)), Vec::<&str>::new(), "a formula of its own");
    assert_eq!(judged("FillForegnd", FormulaSlot::Inherit, 1.0, Some(2.0)), Vec::<&str>::new(), "a cell with a fingerprint");
}
