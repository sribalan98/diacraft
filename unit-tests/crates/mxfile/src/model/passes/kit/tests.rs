use super::*;
use crate::{Limits, model::Builder};
use diacraft_doc::Document;

#[test]
fn a_formula_that_exceeds_the_available_nodes_is_never_cached() {
    let source = "Width*0.5";
    let limits = Limits { max_model_bytes: (2 * source.len() + FORMULA_NODE_BYTES) as u64, ..Limits::default() };
    let mut b = Builder::new(&mut Document::empty(), &limits);
    let err = b.forms().length(source, 1.0).unwrap_err();
    assert_eq!(err.class, "out_of_memory");
    assert!(err.words.contains(&format!(" {} bytes", limits.max_model_bytes)), "{err}");
    assert!(!b.parsed.contains_key(source), "a refused formula cannot retain a parse or a cache key");
    assert_eq!(b.tally.bytes(), 0);
}

#[test]
fn a_number_is_rounded_to_nine_places_and_is_never_not_a_number() {
    assert_eq!(Value::number9(0.1 + 0.2).text(), "0.3");
    assert_eq!(Value::number9(f64::NAN).text(), "0");
    assert_eq!(Value::number9(f64::INFINITY).text(), "0");
    assert_eq!(Value::number9(-0.0).text(), "0");
    assert_eq!(Value::number9(1.0 / 3.0).text(), "0.333333333");
    assert_eq!(Value::number9(1e300).text(), "1e300");
    assert_eq!(diacraft_doc::round9(120.30000000000001 / 100.0), 1.203);
}

#[test]
fn a_share_is_a_formula_of_the_box_a_bare_name_or_a_constant() {
    let mut b = Builder::new(&mut Document::empty(), &Limits::default());
    let mut forms = b.forms();
    let half = forms.share("Width", 0.5, 2.0).unwrap();
    assert_eq!((half.formula.text(), half.value.as_ref().map(Value::text)), (Some("Width*0.5"), Some("1")));
    let whole = forms.share("Height", 1.0, 3.0).unwrap();
    assert_eq!((whole.formula.text(), whole.value.as_ref().map(Value::text)), (Some("Height"), Some("3")));
    let none = forms.share("Width", 0.0, 2.0).unwrap();
    assert_eq!((none.formula.text(), none.value.as_ref().map(Value::text)), (None, Some("0")));
    // A share outside the box is held to it.
    assert_eq!(forms.share("Width", 7.0, 2.0).unwrap().formula.text(), Some("Width"));
    assert_eq!(forms.share("Width", -1.0, 2.0).unwrap().formula.text(), None);
    assert_eq!(forms.share("Width", f64::NAN, 2.0).unwrap().formula.text(), None);
}

#[test]
fn a_formula_is_parsed_once_and_shared() {
    let source = "Width*0.5";
    let FormulaSlot::Local(expected) = Cell::with_formula(source, None).formula else { panic!("local formula") };
    let cost = (2 * source.len() + expected.node_count() * FORMULA_NODE_BYTES) as u64;
    let limits = Limits { max_model_bytes: cost + 1, ..Limits::default() };
    let mut b = Builder::new(&mut Document::empty(), &limits);
    b.tally.charge(1).unwrap(); // A byte already held by the rest of the model.
    let first = b.forms().length(source, 1.0).unwrap();
    assert_eq!(b.tally.bytes(), cost + 1);
    let err = b.forms().length("Height", 2.0).unwrap_err();
    assert_eq!(err.class, "out_of_memory");
    assert!(err.words.contains(&format!(" {} bytes", limits.max_model_bytes)), "{err}");
    assert_eq!(b.parsed.len(), 1);
    let hit = b.forms().length(source, 2.0).unwrap();
    assert_eq!(b.tally.bytes(), cost + 1, "a cache hit needs no room");
    assert_eq!(hit.value.as_ref().unwrap().number(), Some(2.0));
    assert_eq!(first.formula, FormulaSlot::Local(expected));
    match (&first.formula, &hit.formula) {
        (FormulaSlot::Local(x), FormulaSlot::Local(y)) => assert!(Arc::ptr_eq(x, y)),
        _ => panic!("two local formulas"),
    }
}
