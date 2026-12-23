use super::*;

#[test]
fn a_standard_row_is_the_form_of_the_files_and_only_that_reads_back_as_one() {
    let row = standard_row(TITLE_ROW, "  Pump ");
    assert_eq!(standard_text(&row), Some("  Pump "));
    assert_eq!(row.cells.get(VALUE_CELL).and_then(|c| c.unit.as_deref()), Some("STR"));
    assert_eq!(row.cells.get(PROMPT_CELL).and_then(|c| c.value.as_ref()).map(Value::text), Some(""));
    assert_eq!(standard_text(&standard_row(DESCRIPTION_ROW, "")), Some(""));
    // Anything more or other is not the standard form.
    let mut no_unit = row.clone();
    no_unit.cells.insert(CellName::new(VALUE_CELL), Cell::constant(Value::from_text("  Pump ")));
    let mut formula = row.clone();
    formula.cells.insert(CellName::new(VALUE_CELL), Cell::with_formula("Prop.Name", Some(Value::from_text("  Pump "))).with_unit("STR"));
    let mut prompt = row.clone();
    prompt.cells.insert(CellName::new(PROMPT_CELL), Cell::constant(Value::from_text("x")));
    let mut no_prompt = row.clone();
    no_prompt.cells.remove(PROMPT_CELL);
    let mut extra = row.clone();
    extra.cells.insert(CellName::new("Other"), Cell::constant(Value::from_text("1")));
    let mut error = row.clone();
    if let Some(c) = error.cells.get_mut(VALUE_CELL) {
        c.error = Some(Arc::from("#REF!"));
    }
    let mut deleted = row.clone();
    deleted.del = true;
    let mut by_index = row.clone();
    by_index.ix = Some(3);
    for (what, other) in [
        ("no unit", no_unit),
        ("a formula", formula),
        ("a prompt", prompt),
        ("no prompt", no_prompt),
        ("another cell", extra),
        ("an error", error),
        ("deleted", deleted),
        ("an index", by_index),
    ] {
        assert_eq!(standard_text(&other), None, "{what}");
    }
    assert_eq!(standard_text(&Row::default()), None, "no name, no value");
}

#[test]
fn the_row_names_are_the_two_the_files_use() {
    assert_eq!((TITLE_ROW, DESCRIPTION_ROW, SECTION), ("visAltText", "visAltDescription", "User"));
    assert_ne!(TITLE_ROW, "visDescription");
}
