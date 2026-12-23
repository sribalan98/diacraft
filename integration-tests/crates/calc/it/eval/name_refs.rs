//! `<name>.<id>!`: a shape whose own `NameU` is `<name>.<id>`, whatever its `ID` (read first), and a shape whose name repeats at its level, by that
//! name and its `ID`. The second and later instances of a master are named so (which calls that `NameU` the `<name>.<id>` form).

use std::sync::Arc;

use diacraft_calc::CellError::Ref;
use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::{E, eval_page, evaluate_at_probe, mismatch, probe_addr};

fn named(id: u32, name: &str, width: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).named(name, name).cell("Width", width)
}

/// The probe (shape 9) beside `others`, worked out for each formula; every row that does not give its value is reported.
fn check(others: &dyn Fn() -> Vec<ShapeBuilder>, rows: &[(&str, E)]) {
    let mut failures = Vec::new();
    for (formula, expected) in rows {
        let mut shapes = others();
        shapes.push(named(9, "Probe", "1"));
        let at = shapes.len() - 1;
        if let Some(why) = mismatch(&eval_page(shapes, at, formula), expected) {
            failures.push(format!("`{formula}`: {why}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_shapes_own_name_that_ends_in_its_id_reaches_it() {
    // The second Rectangle of a page is named "Rectangle.2" (instance-names).
    check(
        &|| vec![named(1, "Rectangle", "1"), named(2, "Rectangle.2", "3"), named(4, "Left Door.4", "5")],
        &[
            ("Rectangle.2!Width", E::Any(3.0)),
            ("'Rectangle.2'!Width", E::Any(3.0)),
            ("Rectangle!Width", E::Any(1.0)),
            ("'Left Door.4'!Width", E::Any(5.0)),
        ],
    );
}

#[test]
fn a_name_and_an_id_reach_a_shape_of_that_name_as_before() {
    check(
        &|| vec![named(5, "Door", "2"), named(7, "Door", "4")],
        &[("Door.7!Width", E::Any(4.0)), ("Door.5!Width", E::Any(2.0)), ("Door!Width", E::Any(2.0))],
    );
}

#[test]
fn a_shapes_whole_name_is_read_before_a_name_and_an_id() {
    // The shape named "Door.7" wins over "Door" of `ID` 7, whatever its own `ID`.
    check(&|| vec![named(7, "Door", "4"), named(12, "Door.7", "6")], &[("Door.7!Width", E::Any(6.0)), ("'Door.7'!Width", E::Any(6.0))]);
}

#[test]
fn the_vectors_of_a_page_of_four_rectangles_read_by_whole_name() {
    // `ID` 1 to 4, 30, 40, 50 and 60 wide, `ID` 1 named "Step.3"; `ID` 3 is then renamed "Step".
    let page = |third: &'static str| {
        move || vec![named(1, "Step.3", "30"), named(2, "Rectangle.2", "40"), named(3, third, "50"), named(4, "Rectangle.4", "60")]
    };
    let rows = [("Step.3!Width", E::Any(30.0)), ("'Step.3'!Width", E::Any(30.0)), ("Rectangle.4!Width", E::Any(60.0))];
    check(&page("Rectangle.3"), &rows);
    check(&page("Step"), &rows);
}

#[test]
fn a_whole_name_is_taken_as_it_is_written_and_needs_no_number_that_fits() {
    check(
        &|| vec![named(3, "Step.03", "2"), named(4, "Gate.99999999999", "5"), named(7, "Door", "6")],
        &[("Step.03!Width", E::Any(2.0)), ("Gate.99999999999!Width", E::Any(5.0)), ("Door.07!Width", E::Any(6.0))],
    );
}

#[test]
fn a_member_of_a_group_reads_its_peers_by_their_whole_names() {
    // A peer is a member of the same group; its whole name is read before a name and an `ID`.
    let member = named(13, "Probe", "1").row_formula("User", None, RowKey::name("Probe"), "Value", "Step.3!Width", "0");
    let group = ShapeBuilder::new(10).child(member).child(named(11, "Step.3", "8")).child(named(3, "Step", "5"));
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(group)).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0, 0] }), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Live, ..EvalOptions::default() }, Budget::default());
    assert_eq!(mismatch(&Evaluator::new(&doc, &mut ctx).evaluate(&at), &E::Any(8.0)), None);
}

#[test]
fn a_name_and_an_id_that_match_neither_stay_a_lost_reference() {
    check(
        // "Rectangle.2" is reached by its whole name whatever its `ID`; no shape is "Box" or "Nothing" with `ID` 5 or 12, or "Rectangle" with `ID` 9.
        &|| vec![named(1, "Rectangle", "1"), named(5, "Rectangle.2", "3")],
        &[("Rectangle.2!Width", E::Any(3.0)), ("Rectangle.9!Width", E::Err(Ref)), ("Box.5!Width", E::Err(Ref)), ("Nothing.12!Width", E::Err(Ref))],
    );
}

#[test]
fn the_name_is_the_name_u_and_a_page_qualifier_finds_it_too() {
    // `NameU` is what a file's formulas name: the `Name` a person reads is not looked at where there is a `NameU`.
    let shapes = || {
        vec![
            ShapeBuilder::new(2).named("Rechteck.2", "Rectangle.2").cell("Width", "3"),
            ShapeBuilder::new(4).named("Rectangle.4", "Box").cell("Width", "5"),
        ]
    };
    check(&shapes, &[("Rectangle.2!Width", E::Any(3.0)), ("Rechteck.2!Width", E::Err(Ref)), ("Rectangle.4!Width", E::Err(Ref))]);
    // `Pages[..]!` looks in the page's top level. The probe is the first shape of page 1 (`evaluate_at_probe`).
    let probe = named(9, "Probe", "1").row_formula("User", None, RowKey::name("Probe"), "Value", "Pages[There]!Rectangle.8!Width", "0");
    let doc = DocBuilder::new()
        .page(1, PageBuilder::new().name("Here").shape(probe))
        .page(2, PageBuilder::new().name("There").shape(named(8, "Rectangle.8", "7")))
        .build();
    assert_eq!(mismatch(&evaluate_at_probe(&doc), &E::Any(7.0)), None);
}

#[test]
fn a_page_qualifier_reads_a_whole_name_whose_number_is_not_the_id() {
    let probe = named(9, "Probe", "1").row_formula("User", None, RowKey::name("Probe"), "Value", "Pages[There]!Step.3!Width", "0");
    let doc = DocBuilder::new()
        .page(1, PageBuilder::new().name("Here").shape(probe))
        .page(2, PageBuilder::new().name("There").shape(named(8, "Step.3", "7")).shape(named(3, "Step", "5")))
        .build();
    assert_eq!(mismatch(&evaluate_at_probe(&doc), &E::Any(7.0)), None);
}

#[test]
fn a_page_qualifier_reads_the_page_by_its_name_u_before_an_earlier_pages_name() {
    // `Pages[There]!` is the page whose `NameU` is "There". The page before it in the list has "There" as its `Name` alone.
    let probe = named(9, "Probe", "1").row_formula("User", None, RowKey::name("Probe"), "Value", "Pages[There]!Sheet.1!Width", "0");
    let mut doc = DocBuilder::new()
        .page(1, PageBuilder::new().name("Here").shape(probe))
        .page(2, PageBuilder::new().name("There").shape(named(1, "Box", "3")))
        .page(3, PageBuilder::new().name("Other").shape(named(1, "Box", "7")))
        .build();
    Arc::make_mut(doc.pages.get_mut(1).unwrap()).name_u = Some(Arc::from("Site-2"));
    Arc::make_mut(doc.pages.get_mut(2).unwrap()).name_u = Some(Arc::from("There"));
    assert_eq!(mismatch(&evaluate_at_probe(&doc), &E::Any(7.0)), None);
}

#[test]
fn a_master_qualifier_reads_the_master_by_its_name_u_before_an_earlier_masters_name() {
    // `Masters[Door]!` is the master whose `NameU` is "Door". The master before it in the list has "Door" as its `Name` alone.
    let probe = named(9, "Probe", "1").row_formula("User", None, RowKey::name("Probe"), "Value", "Masters[Door]!Sheet.5!Width", "0");
    let doc = DocBuilder::new()
        .master(1, MasterBuilder::new().named("Door", "Gate").shape(ShapeBuilder::new(5).cell("Width", "3")))
        .master(2, MasterBuilder::new().named("Leaf", "Door").shape(ShapeBuilder::new(5).cell("Width", "7")))
        .page(1, PageBuilder::new().shape(probe))
        .build();
    assert_eq!(mismatch(&evaluate_at_probe(&doc), &E::Any(7.0)), None);
}
