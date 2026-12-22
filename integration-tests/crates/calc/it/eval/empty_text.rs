//! An empty text cell given to a function that wants a number.
//!
//! `unknown`: "An empty cell with no `U` given to `MAX` raises no error in 2 cells (1 file, 1 source), and may
//! count as no value at all." Since catalogued the `User` and `Property` rows, an empty `Prompt` is the empty string where it was
//! a bare 0, and `MAX` given it was `#VALUE!` where the file's cached value says 2. **Project rule:** an empty string given to a function by
//! `vDouble` is 0, the typed empty value names (reads an empty slot the same way). The rows below say what
//! 0 (and not "no value at all") gives under `MIN` and `MAX`, and that the operators, a word and a string of spaces are as they were.

use diacraft_doc::RowKey;
use diacraft_testkit::build::ShapeBuilder;

use crate::{E, check_table_on};

const TABLE: &str = include_str!("empty_text.tsv");

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

fn vectors(case: &str, count: usize) -> Vec<(&'static str, &'static str, E)> {
    let rows: Vec<_> = diacraft_testkit_base::tsv::rows(TABLE).into_iter().filter(|r| r.get("case") == case).collect();
    assert_eq!(rows.len(), count, "{case}");
    rows.into_iter()
        .map(|r| {
            let formula = leak(r.get("formula"));
            let expected = match r.get("result") {
                "n" => E::N(r.f64("number")),
                "b" => E::B(r.bool("text")),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("empty_text.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

/// A shape with the `User` row of the sample case: `Zed`, whose `Value` is 0 and whose `Prompt` is the empty string.
fn zed(shape: ShapeBuilder) -> ShapeBuilder {
    shape.row_cell("User", None, RowKey::name("Zed"), "Value", "0").row_cell("User", None, RowKey::name("Zed"), "Prompt", "")
}

#[test]
fn max_takes_an_empty_text_cell_as_0() {
    check_table_on(zed, &vectors("max_takes_an_empty_text_cell_as_0", 6));
}

#[test]
fn min_takes_an_empty_text_cell_as_0() {
    check_table_on(zed, &vectors("min_takes_an_empty_text_cell_as_0", 5));
}

#[test]
fn sum_and_the_functions_of_one_number_take_an_empty_text_cell_as_0() {
    check_table_on(zed, &vectors("sum_and_the_functions_of_one_number_take_an_empty_text_cell_as_0", 11));
}

#[test]
fn the_empty_cell_is_a_reference_and_a_string_is_a_string() {
    // A cell that holds a string of letters or of spaces still cannot convert, and only the empty string is the empty value.
    check_table_on(
        |s| zed(s).row_cell("User", None, RowKey::name("Word"), "Prompt", "goat").row_cell("User", None, RowKey::name("Blank"), "Prompt", "  "),
        &vectors("the_empty_cell_is_a_reference_and_a_string_is_a_string", 5),
    );
}

#[test]
fn the_operators_keep_the_project_rule_of_a_string_that_cannot_convert() {
    // `+ - * /`, the unary signs and `%` give `#VALUE!`, and files the empty string with them. The empty cell
    // given to a function is the only case this fix changes.
    check_table_on(zed, &vectors("the_operators_keep_the_project_rule_of_a_string_that_cannot_convert", 9));
}

#[test]
fn a_comparison_still_counts_the_empty_cell_as_0() {
    // Unchanged, and the reason the empty value is 0 here too.
    check_table_on(
        zed,
        &[("ALL", "User.Zed.Prompt=0", E::B(true)), ("ALL", "User.Zed.Prompt<1", E::B(true)), ("ALL", "User.Zed.Prompt>-1", E::B(true))],
    );
}
