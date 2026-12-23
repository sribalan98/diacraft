use diacraft_doc::Document;

use super::*;

#[test]
fn a_formula_that_calls_a_function_the_evaluator_does_not_have_is_found() {
    let parse = |t: &str| diacraft_formula::parse(t);
    assert!(!calls_unknown_function(&parse("IF(Width>1, GUARD(2), MAX(1,2))")));
    assert!(calls_unknown_function(&parse("1+FOOBAR(2)")));
    assert!(calls_unknown_function(&parse("IF(1, 2, nosuchthing(3))")), "in any letter case, nested");
    assert!(!calls_unknown_function(&parse("1 +* 2")), "a formula that does not parse is not a call of anything");
    assert!(!calls_unknown_function(&parse("Width*2")));
}

/// A shape of a document with `n` cells `User.R<i>` that each hold `2+3` and no value.
fn doc_with_unsaved(n: u32) -> (Document, SheetRef) {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let mut shape = ShapeBuilder::new(1);
    for i in 0..n {
        shape = shape.set(CellAddr::in_row("User", None, RowKey::name(&format!("R{i}")), "Value"), diacraft_doc::Cell::with_formula("2+3", None));
    }
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    (doc, SheetRef::Shape(diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(1), 0)))
}

fn shown(ctx: &Ctx<'_, '_>, i: u32) -> String {
    let addr = CellAddr::in_row("User", None, RowKey::name(&format!("R{i}")), "Value");
    view(ctx, &addr, "Value", None, None, &mut Counts::default()).unwrap().shown
}

#[test]
fn the_steps_of_a_read_run_out_and_the_cells_past_them_show_as_they_did_before() {
    // Counted: what one cell costs is measured, and a read with the steps for two and a half shows the first two worked out and the rest with the default of their kind.
    let (doc, sheet) = doc_with_unsaved(6);
    let res = Resolver::new(&doc);
    let one = {
        let mut eval = read_eval_ctx();
        let ctx = Ctx::new(&res, &sheet, &mut eval);
        assert_eq!(shown(&ctx, 0), "5");
        drop(ctx);
        READ_UNSAVED_STEPS - eval.steps_left()
    };
    assert!(one > 0);
    let mut eval = EvalCtx::new(EvalOptions::default(), Budget::with_steps(one * 2 + one / 2));
    let ctx = Ctx::new(&res, &sheet, &mut eval);
    let shown: Vec<String> = (0..6).map(|i| shown(&ctx, i)).collect();
    assert_eq!(shown[..2], ["5", "5"], "{shown:?}");
    assert!(shown[2..].iter().all(|s| s == "0"), "past the steps, the default: {shown:?}");
}

/// A read of many cells that a style and a master give looks each of them up in a table made once, however many styles and masters the drawing holds.
#[test]
fn the_names_of_where_a_cell_comes_from_are_found_without_a_scan_of_the_styles_and_masters() {
    const STYLES: u32 = 2_000;
    const MASTERS: u32 = 2_000;
    const READS: u32 = 300;
    let mut doc = Document::new_blank();
    for n in 1..=STYLES {
        let mut sheet = diacraft_doc::Sheet::default();
        sheet.set_cell(&CellAddr::direct("LineWeight"), diacraft_doc::Cell::number(0.02)).unwrap();
        let name: std::sync::Arc<str> = std::sync::Arc::from(format!("Style {n}").as_str());
        let style =
            diacraft_doc::Style { id: 100 + n, name: Some(name.clone()), sheet: std::sync::Arc::new(sheet), ..diacraft_doc::Style::default() };
        doc.add_style(style).unwrap();
    }
    for n in 1..=MASTERS {
        let mut shape = diacraft_doc::Shape::new(1);
        std::sync::Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct("PinX"), diacraft_doc::Cell::number(1.0)).unwrap();
        let shapes = diacraft_doc::ShapeList::from_vec(vec![std::sync::Arc::new(shape)]);
        let master = diacraft_doc::Master { id: n, name: Some(std::sync::Arc::from(format!("Master {n}").as_str())), shapes, ..Default::default() };
        doc.add_master(master).unwrap();
    }
    let mut shape = diacraft_doc::Shape::new(1);
    shape.master = Some(MASTERS);
    std::sync::Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links { line: Some(100 + STYLES), fill: None, text: None };
    std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = diacraft_doc::ShapeList::from_vec(vec![std::sync::Arc::new(shape)]);
    let sheet = SheetRef::Shape(diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(1), 0));
    let res = Resolver::new(&doc);
    let mut eval = read_eval_ctx();
    let ctx = Ctx::new(&res, &sheet, &mut eval);
    diacraft_doc::work::reset();
    for _ in 0..READS {
        for name in ["LineWeight", "PinX"] {
            let view = view(&ctx, &CellAddr::direct(name), name, None, None, &mut Counts::default()).unwrap();
            assert!(view.from.and_then(|from| from.name).is_some(), "{name} comes from a named style or master");
        }
    }
    let reads = diacraft_doc::work::list_reads();
    let linear = 10 * u64::from(STYLES + MASTERS + READS);
    assert!(reads <= linear, "{READS} reads of two inherited cells read {reads} list elements, more than {linear}");
}
