//! `*` and `/` rank alike and run left to right, so a number with a unit that follows a division binds to
//! the division and the product takes the quotient: `Width/1 in*12` with a Width of 4 inches is `(4 in/1 in)*12`, 48.

use crate::{E, check_table_on};

const TABLE: &str = include_str!("unit_divide.tsv");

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
                "u" => E::U(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap()),
                "d" => E::D(r.f64("number"), diacraft_units::parse_unit(r.get("unit")).unwrap(), i8::try_from(r.i64("dim")).unwrap()),
                other => panic!("unit_divide.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

/// `WIDTH` is the cell `Width`, and not a cell that is not there (0): the reference application reads it so (observed on the project's test PC,
/// 2026-11-27, `User.Score = WIDTH/1 in*12` with a Width of 4 in giving 48). A cell the catalogue lists is named in any letter case.
#[test]
fn a_cell_the_catalogue_lists_is_named_in_any_letter_case() {
    check_table_on(
        |s| s.cell_u("Width", "4", "IN").cell_u("Height", "3", "IN").cell_u("PinX", "2", "IN"),
        &vectors("a_cell_the_catalogue_lists_is_named_in_any_letter_case", 11),
    );
}

/// A shape 4 inches wide.
fn four_inches(s: diacraft_testkit::build::ShapeBuilder) -> diacraft_testkit::build::ShapeBuilder {
    s.cell_u("Width", "4", "IN")
}

#[test]
fn a_length_over_a_length_with_a_unit_is_a_plain_number_that_a_product_goes_on_with() {
    check_table_on(four_inches, &vectors("a_length_over_a_length_with_a_unit_is_a_plain_number_that_a_product_goes_on_with", 22));
}
