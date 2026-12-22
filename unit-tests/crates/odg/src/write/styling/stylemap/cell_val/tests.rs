use super::super::*;
use super::*;

#[test]
fn a_line_end_cell_that_says_254_is_the_custom_end_with_a_formula_or_without_and_no_other_cell_is() {
    let custom = |name: &str, formula: Option<&str>, value: &str| {
        let cell = Cell::read(formula, Some(value), None, None, &mut 100);
        (is_custom_end(name, &cell), CellVal::of(&cell))
    };
    for name in ["BeginArrow", "EndArrow"] {
        // 254 by a formula or plain, on either end's cell: the custom end (a new shape writes number 4's marker for it and carries the cell as tier 2).
        for formula in [Some(r#"USE("Fancy end")"#), None] {
            let (is, _) = custom(name, formula, "254");
            assert!(is, "{name} {formula:?}");
        }
        // Any other value with a formula is a formula like any other, and any other number is a number.
        let (is, named) = custom(name, Some("THEMEVAL()"), "4");
        assert!(!is && named.unwrap_err().contains("holds a formula"), "{name}");
        assert_eq!(custom(name, None, "4").1.map(|v| v.number), Ok(Some(4.0)), "{name}");
        assert!(!custom(name, None, "253").0 && !custom(name, None, "255").0, "{name}: only 254");
    }
    // The size cell and any other cell that says 254 are no custom end: a formula is a formula like any other, a number is a number.
    for name in ["EndArrowSize", "LineWeight", "FillPattern"] {
        let (is, named) = custom(name, Some("THEMEVAL()"), "254");
        assert!(!is && named.unwrap_err().contains("holds a formula"), "{name}");
        assert_eq!(custom(name, None, "254").1.map(|v| v.number), Ok(Some(254.0)), "{name}");
    }
    // What the custom end is written as is number 4.
    assert_eq!(CellVal::stand_in().number, Some(4.0));
    assert_eq!(CellVal::stand_in().text, "4");
}
