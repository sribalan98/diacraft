//! A row of `Controls`, `Connections` or `Actions` named by its number (vectors): `Controls.X2`, `Controls.XDyn[2]`, `Actions.C2`, `Connections.X`.
//! A row's name is read first; the number is the row's `IX` plus one for a row keyed by `IX`, and its place in the section as the sheet sees it for a row with a name.

use diacraft_calc::CellError::Ref;
use diacraft_calc::{CellAddress, EvalCtx, Evaluator};
use diacraft_doc::{Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::{E, check_table_on, evaluate_at_probe, mismatch, probe_addr};

const TABLE: &str = include_str!("row_numbers.tsv");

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
                "any" => E::Any(r.f64("number")),
                "err" => E::Err(diacraft_calc::CellError::from_text(r.get("text")).unwrap()),
                other => panic!("row_numbers.tsv: unknown result {other:?}"),
            };
            (leak(r.id()), formula, expected)
        })
        .collect()
}

/// Two `Control` rows on a shape `width` inches wide, under the keys `first` and `second`.
fn controls(shape: ShapeBuilder, first: &RowKey, second: &RowKey, width: &str) -> ShapeBuilder {
    shape
        .cell("Width", width)
        .row_formula("Control", None, first.clone(), "X", "Width*0.25", "0")
        .row_cell("Control", None, first.clone(), "YDyn", "0.5")
        .row_cell("Control", None, first.clone(), "XDyn", "0.1")
        .row_formula("Control", None, second.clone(), "X", "Width*0.5", "0")
        .row_cell("Control", None, second.clone(), "YDyn", "0.75")
        .row_cell("Control", None, second.clone(), "XDyn", "0.2")
}

/// The answers V65 gives for a shape 4 inches wide.
fn v65_rows() -> Vec<(&'static str, &'static str, E)> {
    vectors("v65_rows", 13)
}

#[test]
fn a_row_of_controls_is_read_by_its_number_whatever_its_key() {
    let keyed = |first: RowKey, second: RowKey| move |shape: ShapeBuilder| controls(shape, &first, &second, "4");
    check_table_on(keyed(RowKey::Ix(0), RowKey::Ix(1)), &v65_rows());
    // The rows under names in place of their `IX`: the number is then the row's place in the section.
    check_table_on(keyed(RowKey::name("Row_5"), RowKey::name("tail")), &v65_rows());
}

#[test]
fn a_number_reads_the_rows_cells_as_they_are_worked_out_when_the_shape_is_resized() {
    let rows = [("V65", "Controls.X1", E::Any(2.0)), ("V65", "Controls.X2", E::Any(4.0))];
    check_table_on(|shape| controls(shape, &RowKey::Ix(0), &RowKey::Ix(1), "8"), &rows);
    check_table_on(|shape| controls(shape, &RowKey::name("a"), &RowKey::name("b"), "8"), &rows);
}

#[test]
fn a_rows_name_is_read_before_its_number() {
    // Rows named `X2` (`X` 1) and `a` (`X` 2), in that order.
    let setup =
        |shape: ShapeBuilder| shape.row_cell("Control", None, RowKey::name("X2"), "X", "1").row_cell("Control", None, RowKey::name("a"), "X", "2");
    check_table_on(setup, &vectors("a_rows_name_is_read_before_its_number", 5));
}

/// The page of V67: a master whose shape holds `Control` rows `a` (`X` 1) and `b` (`X` 2), and an instance holding `b` (`X` 5) and a new row `c` (`X` 3), with the probe.
fn merged(formula: &str, delete_first: bool) -> Document {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).row_cell("Control", None, RowKey::name("a"), "X", "1").row_cell(
        "Control",
        None,
        RowKey::name("b"),
        "X",
        "2",
    ));
    let instance = ShapeBuilder::new(10)
        .master(1)
        .row_cell("Control", None, RowKey::name("b"), "X", "5")
        .row_cell("Control", None, RowKey::name("c"), "X", "3")
        .row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let instance = if delete_first { instance.del_row("Control", None, RowKey::name("a")) } else { instance };
    DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance)).build()
}

#[test]
fn the_number_of_a_row_counts_the_masters_rows_first_and_then_the_sheets_own() {
    // On the instance `Controls.X1` is the master's `a`, `X2` its `b` (the instance's value), and `X3` the instance's own `c`.
    for (formula, expected) in [("Controls.X1", 1.0), ("Controls.X2", 5.0), ("Controls.X3", 3.0)] {
        let value = evaluate_at_probe(&merged(formula, false));
        assert_eq!(mismatch(&value, &E::Any(expected)), None, "`{formula}`: {value:?}");
    }
    assert_eq!(mismatch(&evaluate_at_probe(&merged("Controls.X4", false)), &E::Err(Ref)), None);
    // With `a` deleted on the instance a deleted row is not counted: the rows are `b` and `c`.
    for (formula, expected) in [("Controls.X1", 5.0), ("Controls.X2", 3.0)] {
        let value = evaluate_at_probe(&merged(formula, true));
        assert_eq!(mismatch(&value, &E::Any(expected)), None, "`{formula}`, `a` deleted: {value:?}");
    }
    assert_eq!(mismatch(&evaluate_at_probe(&merged("Controls.X3", true)), &E::Err(Ref)), None);
}

/// The sections of V68: `Connection` rows `a` and `b`, `Actions` rows `m` and `k`, `User` rows `p` and `q`.
fn v68(shape: ShapeBuilder) -> ShapeBuilder {
    shape
        .row_cell("Connection", None, RowKey::name("a"), "X", "1")
        .row_cell("Connection", None, RowKey::name("a"), "DirX", "7")
        .row_cell("Connection", None, RowKey::name("b"), "X", "2")
        .row_cell("Connection", None, RowKey::name("b"), "DirX", "8")
        .row_cell("Actions", None, RowKey::name("m"), "Action", "11")
        .row_cell("Actions", None, RowKey::name("m"), "Checked", "1")
        .row_cell("Actions", None, RowKey::name("m"), "Disabled", "0")
        .row_cell("Actions", None, RowKey::name("k"), "Action", "12")
        .row_cell("Actions", None, RowKey::name("k"), "Checked", "0")
        .row_cell("Actions", None, RowKey::name("k"), "Disabled", "1")
        .row_cell("User", None, RowKey::name("p"), "Value", "3")
        .row_cell("User", None, RowKey::name("q"), "Value", "4")
}

#[test]
fn connections_and_actions_are_read_by_the_number_of_a_row_that_has_a_name() {
    check_table_on(v68, &vectors("connections_and_actions_are_read_by_the_number_of_a_row_that_has_a_name", 15));
}

#[test]
fn rows_of_user_and_prop_and_hyperlink_stay_read_by_name_only() {
    check_table_on(v68, &vectors("rows_of_user_and_prop_and_hyperlink_stay_read_by_name_only", 6));
}

#[test]
fn a_connections_row_keyed_by_ix_is_read_as_it_was() {
    // A `Connection` row keyed by `IX`: `Connections.X1` is the row of `IX` 0, a row with no number is row 1, and the number past the last is lost.
    let setup = |shape: ShapeBuilder| {
        shape.row_cell("Connection", None, RowKey::Ix(0), "X", "1").row_cell("Connection", None, RowKey::Ix(1), "X", "2").row_cell(
            "Connection",
            None,
            RowKey::Ix(1),
            "DirX",
            "8",
        )
    };
    check_table_on(setup, &vectors("a_connections_row_keyed_by_ix_is_read_as_it_was", 6));
}

#[test]
fn a_row_named_for_a_cell_of_the_section_is_read_by_its_name_first() {
    // A `Control` row that is called `YDyn` has its default cell `X` read by `Controls.YDyn`; the number reading is for a section that has no such row.
    let setup = |shape: ShapeBuilder| {
        shape.row_cell("Control", None, RowKey::name("YDyn"), "X", "9").row_cell("Control", None, RowKey::name("YDyn"), "YDyn", "0.5").row_cell(
            "Control",
            None,
            RowKey::name("other"),
            "X",
            "4",
        )
    };
    check_table_on(setup, &[("V66", "Controls.YDyn", E::Any(9.0)), ("V66", "Controls.X2", E::Any(4.0))]);
}

/// A page of two shapes: shape 5 with the rows of V65 and shape 6 with `formula` in its probe.
fn two_shapes(formula: &str) -> Document {
    let rows = controls(ShapeBuilder::new(5), &RowKey::name("p"), &RowKey::name("q"), "4");
    let reader = ShapeBuilder::new(6).row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    DocBuilder::new().page(1, PageBuilder::new().shape(reader).shape(rows)).build()
}

#[test]
fn a_row_of_another_shape_is_counted_on_that_shape() {
    // `Sheet.5!Controls.X1`: the rows counted are those of shape 5, not of the shape that reads.
    for (_, formula, expected) in vectors("a_row_of_another_shape_is_counted_on_that_shape", 4) {
        let value = Evaluator::new(&two_shapes(formula), &mut EvalCtx::default())
            .evaluate(&CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr()));
        assert_eq!(mismatch(&value, &expected), None, "`{formula}`: {value:?}");
    }
}
