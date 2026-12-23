//! An empty text cell given to a function that wants a number.
//!
//! `unknown`: "An empty cell with no `U` given to `MAX` raises no error in 2 cells (1 file, 1 source), and may
//! count as no value at all." An empty `Prompt` of the `User` and `Property` rows is the empty string,
//! and the file's cached value of `MAX` given it says 2. **Project rule:** an empty string given to a function by
//! `vDouble` is 0, the typed empty value names (reads an empty slot the same way). The rows below say what
//! 0 (and not "no value at all") gives under `MIN` and `MAX`, and that the rule leaves the operators, a word and a string of spaces alone.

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

/// For the project rule: a `User` row whose `Prompt` is empty.
#[test]
fn a_user_row_with_an_empty_prompt_reads_as_0_in_a_function_and_is_a_string_to_the_operators() {
    let pad = |s: ShapeBuilder| s.row_cell("User", None, RowKey::name("Pad"), "Value", "0").row_cell("User", None, RowKey::name("Pad"), "Prompt", "");
    check_table_on(
        pad,
        &[
            ("ALL", "MAX(2,User.Pad.Prompt)", E::N(2.0)),
            ("ALL", "MIN(5,User.Pad.Prompt)", E::N(0.0)),
            ("ALL", "SUM(4,User.Pad.Prompt)", E::N(4.0)),
            ("ALL", "ABS(User.Pad.Prompt)", E::N(0.0)),
            ("ALL", "MAX(2,\"\")", E::N(2.0)),
            ("ALL", "4+User.Pad.Prompt", E::Err(diacraft_calc::CellError::Value)),
            ("ALL", "4+\"\"", E::Err(diacraft_calc::CellError::Value)),
            ("ALL", "User.Pad.Prompt=0", E::B(true)),
            ("ALL", "MAX(2,\" \")", E::Err(diacraft_calc::CellError::Value)),
            ("ALL", "MAX(2,\"abc\")", E::Err(diacraft_calc::CellError::Value)),
        ],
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
