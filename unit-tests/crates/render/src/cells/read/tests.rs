use diacraft_doc::{Cell, Owner};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

#[test]
fn a_formula_that_gives_no_value_reads_as_a_cell_that_holds_none_which_is_the_root_styles_value_for_a_shape_and_the_answer_when_it_works_out() {
    // The one rule, `Resolver::root_standin`, which the commands' reader (`Worked`) reads a failed formula by as well.
    let weight = CellAddr::direct("LineWeight");
    let doc_of = |formula: &str| {
        let shape = ShapeBuilder::new(1).set(weight.clone(), Cell::with_formula(formula, None));
        DocBuilder::new().root(|r| r.cell("LineWeight", "0.0625")).page(1, PageBuilder::new().shape(shape)).build()
    };
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    assert_eq!(read_cell(&doc_of("1/0"), &sheet, &weight), Val::Num(0.0625), "an error");
    assert_eq!(read_cell(&doc_of("NOSUCHFUNCTION(1)"), &sheet, &weight), Val::Num(0.0625), "a function the evaluator lacks");
    assert_eq!(read_cell(&doc_of("0.5+0.5"), &sheet, &weight), Val::Num(1.0), "a formula that works out is its answer");
    assert_eq!(read_cell_within(&doc_of("0.5+0.5"), &sheet, &weight, 0), Val::Num(0.0625), "steps that ran out read by the same rule");
}
