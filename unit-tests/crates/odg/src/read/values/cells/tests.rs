use super::*;

/// The text [`share_text`] gives is the formula of the cell [`share`] makes, for every kind of share.
#[test]
fn the_text_of_a_share_is_the_formula_of_its_cell() {
    let mut forms = Forms::default();
    for k in [0.0, 1.0, -1.0, 0.5, 0.25, -0.75, 0.123_456_789_4, 1e-10, 2.0] {
        assert_eq!(share_text("Width", k).as_deref(), share(&mut forms, "Width", k, 2.0, None).formula.text(), "{k}");
    }
}

#[test]
fn shares_take_the_basic_shapes_form() {
    let mut forms = Forms::default();
    let zero = share(&mut forms, "Width", 0.0, 2.0, Some("IN"));
    assert!(matches!(zero.formula, FormulaSlot::Absent));
    assert_eq!(zero.value.as_ref().map(Value::text), Some("0"));
    let whole = share(&mut forms, "Height", 1.0, 2.0, None);
    assert_eq!(whole.formula.text(), Some("Height"));
    assert_eq!(whole.value.as_ref().map(Value::text), Some("2"));
    let half = share(&mut forms, "Width", 0.5, 3.0, None);
    assert_eq!(half.formula.text(), Some("Width*0.5"));
    assert_eq!(half.value.as_ref().and_then(Value::number), Some(1.5));
    let less = share(&mut forms, "Width", -0.25, 4.0, None);
    assert_eq!(less.formula.text(), Some("-Width*0.25"));
    assert_eq!(less.value.as_ref().and_then(Value::number), Some(-1.0));
    let minus = share(&mut forms, "Width", -1.0, 4.0, None);
    assert_eq!(minus.formula.text(), Some("-Width"));
    assert_eq!(minus.value.as_ref().and_then(Value::number), Some(-4.0));
    assert_eq!(share(&mut forms, "Width", 0.123_456_789_4, 1.0, None).formula.text(), Some("Width*0.123456789"));
    // One parse for one text.
    let (a, b) = (forms.cell("Width*0.5", 1.0, None), forms.cell("Width*0.5", 2.0, None));
    match (a.formula, b.formula) {
        (FormulaSlot::Local(x), FormulaSlot::Local(y)) => assert!(Arc::ptr_eq(&x, &y)),
        other => panic!("{other:?}"),
    }
}

/// A tree is charged by its nodes and its text when it is parsed, and a text shared with an earlier cell is charged once.
#[test]
fn a_parsed_formula_is_charged_by_its_nodes_and_its_text() {
    // Text is charged at nine eighths of its length, rounded up (`cost::text`).
    use crate::read::cost::text;
    let nodes = |text: &str| diacraft_formula::parse(text).node_count();
    let mut forms = Forms::default();
    assert_eq!(forms.settle(), (0, 0));
    // A short text is kept for sharing: its text twice, and each node at the formula crate's bytes.
    forms.cell("Width*0.5", 1.0, None);
    let n = nodes("Width*0.5");
    assert!(n >= 3);
    assert_eq!(forms.settle(), (text(2 * 9) + n * FORMULA_NODE_BYTES, n as u64));
    // Nothing more is taken for it, and nothing is taken twice.
    forms.cell("Width*0.5", 2.0, None);
    assert_eq!(forms.settle(), (0, 0));
    // A text past the sharing limit is parsed for each cell, and charged for each, its text once.
    let long = format!("1{}", "+1".repeat(200));
    assert_eq!(long.len(), 401);
    forms.cell(&long, 1.0, None);
    let first = forms.settle();
    forms.cell(&long, 1.0, None);
    assert_eq!(forms.settle(), first);
    assert_eq!(first, (text(401) + 401 * FORMULA_NODE_BYTES, 401));
    // A text that does not parse costs its text alone.
    forms.cell("1+", 1.0, None);
    assert_eq!(forms.settle(), (text(4), 0));
}

/// The texts kept for sharing are at most `MOST_FORMS`: the one past it is parsed for its cell alone and its text is charged once.
#[test]
fn the_texts_kept_for_sharing_are_charged_twice_up_to_the_cap() {
    // Text is charged at nine eighths of its length, rounded up (`cost::text`).
    use crate::read::cost::text;
    let mut forms = Forms::default();
    for i in 0..MOST_FORMS - 1 {
        forms.cell(&format!("{i}+1"), 1.0, None);
    }
    forms.settle();
    // The last one that is kept: its text twice.
    forms.cell("a+1", 1.0, None);
    let n = diacraft_formula::parse("a+1").node_count();
    assert_eq!(forms.settle(), (text(2 * 3) + n * FORMULA_NODE_BYTES, n as u64));
    // The next is not kept: its text once, and it is parsed again for the next cell that holds it.
    forms.cell("b+1", 1.0, None);
    assert_eq!(forms.settle(), (text(3) + n * FORMULA_NODE_BYTES, n as u64));
    forms.cell("b+1", 1.0, None);
    assert_eq!(forms.settle(), (text(3) + n * FORMULA_NODE_BYTES, n as u64));
}

/// A document's budget of nodes: a tree is not built past it, and a formula past it is a formula that did not parse.
#[test]
fn a_tree_is_not_built_past_the_budget_of_nodes() {
    let mut forms = Forms::with_budget(10);
    let parsed = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if f.is_parsed());
    assert!(parsed(&forms.cell("1+1", 1.0, None)), "3 nodes of 10, and 7 are left");
    assert!(!parsed(&forms.cell("1+1+1+1+1", 1.0, None)), "9 nodes are past the 7 that are left");
    assert!(parsed(&forms.cell("1+1+1+1", 1.0, None)), "7 nodes are the 7 that are left");
    let refused = forms.cell("1-1", 1.0, None);
    assert!(!parsed(&refused), "no room is left");
    // The source of a refused formula is kept as it was given.
    assert_eq!(refused.formula.text(), Some("1-1"));
    assert_eq!(forms.settle().1, 3 + 7);
    assert!(forms.over_budget());
    // A formula that is too large for the formula crate's own limit is not the budget's refusal.
    let mut roomy = Forms::default();
    let too_many = (0..17).fold("1".to_owned(), |s, _| format!("({s}+{s})"));
    let cell = roomy.cell(&too_many, 1.0, None);
    assert!(matches!(&cell.formula, FormulaSlot::Local(f) if matches!(&f.ast, Err(e) if e.kind == diacraft_formula::ParseErrorKind::TooManyNodes)));
    assert!(!roomy.over_budget());
    // A budget as large as the formula crate's own limit is that limit: its refusal is not the budget's.
    let mut equal = Forms::with_budget(diacraft_formula::MAX_NODES);
    equal.cell(&too_many, 1.0, None);
    assert!(!equal.over_budget());
    let mut under = Forms::with_budget(diacraft_formula::MAX_NODES - 1);
    under.cell(&too_many, 1.0, None);
    assert!(under.over_budget());
    // Nor is a budget that was not reached.
    let mut spare = Forms::with_budget(10);
    spare.cell("1+1", 1.0, None);
    assert!(!spare.over_budget());
}

/// A formula text of up to 256 bytes is parsed once and shared; a longer one is parsed for its cell alone and no copy is kept.
#[test]
fn a_long_formula_text_is_not_kept_for_sharing() {
    let mut forms = Forms::default();
    let same = |forms: &mut Forms, text: &str| match (forms.cell(text, 1.0, None).formula, forms.cell(text, 1.0, None).formula) {
        (FormulaSlot::Local(a), FormulaSlot::Local(b)) => Arc::ptr_eq(&a, &b),
        other => panic!("{other:?}"),
    };
    let at_the_limit = format!("10{}", "+1".repeat(127));
    let past_it = format!("100{}", "+1".repeat(127));
    assert_eq!((at_the_limit.len(), past_it.len()), (MOST_FORM_BYTES, MOST_FORM_BYTES + 1));
    assert!(same(&mut forms, &at_the_limit));
    assert!(!same(&mut forms, &past_it));
    assert_eq!(forms.parsed.len(), 1, "only the short one is kept");
}
