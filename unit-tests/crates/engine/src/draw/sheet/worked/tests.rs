use diacraft_doc::{Cell as DocCell, Owner, RowKey, ShapeRef};
use diacraft_geom::GeomRow;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// The number cells of the `Theme` style that hold the marker (`theme/style.rs`): every one a shape of a themed page reads its look from, but the colours.
const THEMED_NUMBERS: [&str; 36] = [
    "LineWeight",
    "LinePattern",
    "LineCap",
    "Rounding",
    "BeginArrow",
    "EndArrow",
    "BeginArrowSize",
    "EndArrowSize",
    "LineColorTrans",
    "FillPattern",
    "FillForegndTrans",
    "FillGradientEnabled",
    "FillGradientDir",
    "FillGradientAngle",
    "RotateGradientWithShape",
    "ShdwForegndTrans",
    "ShdwPattern",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwScaleFactor",
    "ShapeShdwBlur",
    "GlowColorTrans",
    "GlowSize",
    "ReflectionTrans",
    "ReflectionSize",
    "ReflectionDist",
    "ReflectionBlur",
    "SoftEdgesSize",
    "BevelTopType",
    "BevelTopWidth",
    "BevelTopHeight",
    "BevelContourSize",
    "BevelMaterialType",
    "BevelLightingType",
    "BevelLightingAngle",
];

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn sheet(at: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), at))
}

/// A page of `n` shapes whose `PinX` is the formula `1+1` and no value.
fn page_of(n: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=n {
        page = page.shape(ShapeBuilder::new(id).set(CellAddr::direct("PinX"), DocCell::with_formula("1+1", None)));
    }
    DocBuilder::new().page(1, page).build()
}

fn pin_x() -> CellAddr {
    CellAddr::direct("PinX")
}

#[test]
fn a_cell_that_holds_a_formula_and_no_saved_value_is_what_the_formula_works_out_to_and_is_worked_out_once() {
    let doc = page_of(3);
    let res = Resolver::new(&doc);
    reset_counts();
    let worked = Worked::new(&doc);
    for _ in 0..5 {
        assert_eq!(worked.number_at(&res, &sheet(0), &pin_x()), Some(2.0));
    }
    assert_eq!(worked.number_at(&res, &sheet(1), &pin_x()), Some(2.0));
    let c = counts();
    assert_eq!((c.worked_out, c.found, c.evaluators), (2, 4, 1), "two cells run, the other reads found, and one evaluator for the page: {c:?}");
}

#[test]
fn a_cell_with_a_saved_value_stands_as_saved_and_one_found_nowhere_is_no_number() {
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(
                ShapeBuilder::new(1)
                    .cell("PinX", "4")
                    .set(CellAddr::direct("PinY"), DocCell::with_formula("1+1", Some(diacraft_doc::Value::from_text("9")))),
            ),
        )
        .build();
    let res = Resolver::new(&doc);
    reset_counts();
    let worked = Worked::new(&doc);
    assert_eq!(worked.number_at(&res, &sheet(0), &pin_x()), Some(4.0));
    assert_eq!(worked.number_at(&res, &sheet(0), &CellAddr::direct("PinY")), Some(9.0), "a formula with a value is read as saved");
    assert_eq!(worked.number_at(&res, &sheet(0), &CellAddr::direct("Height")), None, "no cell");
    assert_eq!(counts(), Counts::default(), "nothing was worked out, and no evaluator was made");
}

#[test]
fn a_formula_that_gives_no_number_is_no_answer_and_the_saved_reading_stands() {
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(
                ShapeBuilder::new(1)
                    .set(pin_x(), DocCell::with_formula("1/0", None))
                    .set(CellAddr::direct("PinY"), DocCell::with_formula("RGB(1,2,3)", None)),
            ),
        )
        .build();
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    assert_eq!(worked.number_at(&res, &sheet(0), &pin_x()), None);
    assert_eq!(worked.number_at(&res, &sheet(0), &CellAddr::direct("PinY")), None, "a colour is no number");
}

#[test]
fn a_cell_a_formula_reads_that_holds_no_saved_value_is_worked_out_first() {
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .shape(ShapeBuilder::new(1).set(user("A"), DocCell::with_formula("2+3", None)).set(pin_x(), DocCell::with_formula("User.A*2", None))),
        )
        .build();
    let res = Resolver::new(&doc);
    assert_eq!(Worked::new(&doc).number_at(&res, &sheet(0), &pin_x()), Some(10.0));
}

#[test]
#[ignore = "timed: what a cell costs in time, which the budget of steps and the cap of answers are chosen by; the counted tests hold the work"]
fn timed_what_a_cell_costs_in_time_and_in_steps() {
    let doc = page_of(100_000);
    let res = Resolver::new(&doc);
    reset_counts();
    let worked = Worked::new(&doc);
    let started = std::time::Instant::now();
    let answered = (0..100_000).filter(|at| worked.number_at(&res, &sheet(*at), &pin_x()) == Some(2.0)).count();
    let took = started.elapsed();
    let c = counts();
    eprintln!(
        "{answered} cells in {took:?}: {:?} a cell, {} steps a cell, {:?} a step; the answers are capped at {MAX_ANSWERS}, the steps of a command at {WORKED_STEPS}",
        took / 100_000,
        c.steps / c.worked_out.max(1),
        took / u32::try_from(c.steps.max(1)).unwrap_or(u32::MAX)
    );
    assert_eq!(answered, 100_000);
}

#[test]
fn the_steps_of_readers_made_in_one_scope_are_the_scopes_in_all_and_what_is_not_spent_is_given_back() {
    let doc = page_of(2_000);
    let res = Resolver::new(&doc);
    let budget = WorkedBudget::new(1_000_000);
    let _scope = budget.enter();
    {
        let worked = Worked::new(&doc);
        assert_eq!(worked.number_at(&res, &sheet(0), &pin_x()), Some(2.0));
        // It took a part and holds it: the budget is short of it.
        assert!(budget.left() < 1_000_000);
    }
    let spent = 1_000_000 - budget.left();
    assert!(spent > 0 && spent < 1_000, "a cell is some steps, and the rest of the part came back: {spent}");
}

#[test]
fn a_scope_that_runs_dry_leaves_the_cells_to_their_saved_reading_for_every_reader_after() {
    let doc = page_of(4_000);
    let res = Resolver::new(&doc);
    // Steps for some of the cells only: one cell takes about as many steps as `spent` says.
    let one = {
        let budget = WorkedBudget::new(1_000_000);
        let _scope = budget.enter();
        let worked = Worked::new(&doc);
        assert_eq!(worked.number_at(&res, &sheet(0), &pin_x()), Some(2.0));
        drop(worked);
        1_000_000 - budget.left()
    };
    assert!(one > 0);
    let budget = WorkedBudget::new(one * 10);
    let _scope = budget.enter();
    reset_counts();
    let first = Worked::new(&doc);
    let answered = (0..4_000).filter(|at| first.number_at(&res, &sheet(*at), &pin_x()) == Some(2.0)).count();
    assert!((5..200).contains(&answered), "ten cells' worth of steps answered some cells and not the page: {answered}");
    assert!(counts().unanswered > 0, "the rest were left, and counted");
    drop(first);
    // A reader made after the budget ran dry works nothing out.
    let second = Worked::new(&doc);
    let before = counts().worked_out;
    assert_eq!(second.number_at(&res, &sheet(3_999), &pin_x()), None);
    assert_eq!(counts().worked_out, before, "no formula ran");
}

#[test]
fn a_reader_made_while_another_is_alive_still_finds_steps() {
    let doc = page_of(10);
    let res = Resolver::new(&doc);
    let budget = WorkedBudget::new(WORKED_STEPS);
    let _scope = budget.enter();
    let outer = Worked::new(&doc);
    assert_eq!(outer.number_at(&res, &sheet(0), &pin_x()), Some(2.0));
    let inner = Worked::new(&doc);
    assert_eq!(inner.number_at(&res, &sheet(1), &pin_x()), Some(2.0), "the outer reader took a part, not all there was");
}

#[test]
fn an_evaluator_that_fills_its_memory_is_let_go_of_and_made_again_and_every_cell_is_still_answered() {
    // Memory for a hundred cells or so only: the page's 2,000 are worked out in pieces, with a new evaluator for each, and every one is answered.
    let doc = page_of(2_000);
    let res = Resolver::new(&doc);
    let worked = Worked::with_limits(&doc, CHUNK, 100_000, MAX_ANSWERS);
    reset_counts();
    for at in 0..2_000 {
        assert_eq!(worked.number_at(&res, &sheet(at), &pin_x()), Some(2.0), "shape {at}");
    }
    let c = counts();
    assert!(c.evaluators > 1 && c.evaluators <= u64::from(MAX_FLUSHES) + 1, "{c:?}");
    assert_eq!(c.unanswered, 0, "{c:?}");
}

#[test]
fn a_reader_whose_table_of_answers_is_full_works_no_more_out_and_what_it_holds_is_still_answered() {
    let doc = page_of(100);
    let res = Resolver::new(&doc);
    let worked = Worked::with_limits(&doc, CHUNK, WORKED_BYTES, 10);
    reset_counts();
    let answered = (0..100).filter(|at| worked.number_at(&res, &sheet(*at), &pin_x()) == Some(2.0)).count();
    assert_eq!(answered, 10, "ten answers kept, and the rest read as saved");
    let c = counts();
    assert_eq!((c.worked_out, c.unanswered), (10, 90), "{c:?}");
    assert_eq!(worked.number_at(&res, &sheet(3), &pin_x()), Some(2.0), "a cell it holds is found");
}

#[test]
fn a_reader_made_in_no_scope_has_a_budget_of_its_own() {
    let doc = page_of(2);
    let res = Resolver::new(&doc);
    assert_eq!(Worked::new(&doc).number_at(&res, &sheet(0), &pin_x()), Some(2.0));
}

#[test]
fn a_scope_inside_another_puts_the_outer_one_back_when_it_ends() {
    let (outer, inner) = (WorkedBudget::new(10), WorkedBudget::new(20));
    let _outer = outer.enter();
    assert_eq!(current().map(|b| b.left()), Some(10));
    {
        let _inner = inner.enter();
        assert_eq!(current().map(|b| b.left()), Some(20));
    }
    assert_eq!(current().map(|b| b.left()), Some(10));
    drop(_outer);
    assert!(current().is_none());
}

/// A formula that costs a good many steps: a chain of `n` cells each reading the one before.
fn chain(n: u32) -> Document {
    let mut shape = ShapeBuilder::new(1).set(user("C0"), DocCell::with_formula("1", None));
    for i in 1..=n {
        shape = shape.set(user(&format!("C{i}")), DocCell::with_formula(&format!("User.C{}+1", i - 1), None));
    }
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

#[test]
fn a_formula_that_needs_more_steps_than_a_part_is_given_up_on_once_and_the_reader_goes_on() {
    // A chain of 300 cells costs more than a part of 500 steps. It is no answer and is not tried again; the reader gives it up and answers other cells.
    let doc = chain(300);
    let res = Resolver::new(&doc);
    let worked = Worked::with_limits(&doc, 500, WORKED_BYTES, MAX_ANSWERS);
    reset_counts();
    let last = user("C300");
    assert_eq!(worked.number_at(&res, &sheet(0), &last), None, "too long for a part: read as saved, and so no number");
    let after = counts();
    assert_eq!(worked.number_at(&res, &sheet(0), &last), None);
    assert_eq!(counts().worked_out, after.worked_out, "and not worked out again");
    assert_eq!(worked.number_at(&res, &sheet(0), &user("C5")), Some(6.0), "a short cell is still answered");
}

#[test]
fn a_reader_that_gives_up_on_too_many_cells_works_no_more_out() {
    let doc = chain(300);
    let res = Resolver::new(&doc);
    let worked = Worked::with_limits(&doc, 500, WORKED_BYTES, MAX_ANSWERS);
    for i in 0..u64::from(MAX_GIVE_UPS) {
        // A different long cell each time: the chain's own last cells, each past the part.
        assert_eq!(worked.number_at(&res, &sheet(0), &user(&format!("C{}", 300 - i))), None);
    }
    reset_counts();
    assert_eq!(worked.number_at(&res, &sheet(0), &user("C3")), None, "it has stopped");
    assert_eq!(counts().worked_out, 0);
}

/// A `PolylineTo` row at the end of a path of one `MoveTo`, whose `A` is `a`.
fn polyline_doc(a: DocCell) -> Document {
    let at = |ix: u32, name: &str| CellAddr::in_row("Geometry", Some(0), RowKey::Ix(ix), name);
    let shape = ShapeBuilder::new(1)
        .row_type("Geometry", Some(0), RowKey::Ix(1), "MoveTo")
        .set(at(1, "X"), DocCell::constant(diacraft_doc::Value::from_text("0")))
        .set(at(1, "Y"), DocCell::constant(diacraft_doc::Value::from_text("0")))
        .row_type("Geometry", Some(0), RowKey::Ix(2), "PolylineTo")
        .set(at(2, "X"), DocCell::with_formula("1+1", None))
        .set(at(2, "Y"), DocCell::constant(diacraft_doc::Value::from_text("1")))
        .set(at(2, "A"), a);
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

fn geom_of(doc: &Document) -> Vec<GeomRow> {
    let res = Resolver::new(doc);
    let key = SectionKey::new("Geometry", Some(0));
    let rows = res.effective_rows(&sheet(0), &key).unwrap();
    Worked::new(doc).geom_rows(&sheet(0), &key, &rows).0
}

#[test]
fn a_constructor_that_is_a_formula_and_no_saved_value_is_the_polyline_the_formula_gives() {
    let text = "POLYLINE(0,0,0.5,0.5)";
    let saved = geom_of(&polyline_doc(DocCell::constant(diacraft_doc::Value::from_text(text))));
    let formula = geom_of(&polyline_doc(DocCell::with_formula(&format!("\"{text}\""), None)));
    assert!(matches!(saved.last(), Some(GeomRow::PolylineTo { polyline: Some(_), .. })), "the control reads a polyline: {saved:?}");
    assert_eq!(formula, saved, "a formula that gives the text is the text, and the `X` that is a formula is worked out too");
    // A formula that gives no text is no polyline, and nothing else changes.
    let failed = geom_of(&polyline_doc(DocCell::with_formula("1/0", None)));
    assert!(matches!(failed.last(), Some(GeomRow::PolylineTo { polyline: None, .. })), "{failed:?}");
}

#[test]
fn a_text_longer_than_the_most_an_answer_keeps_is_no_answer_and_is_read_by_the_rule_for_a_formula_that_gave_none() {
    let long = "a".repeat(MAX_ANSWER_TEXT + 1);
    let fits = "a".repeat(MAX_ANSWER_TEXT);
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(
                ShapeBuilder::new(1)
                    .set(user("Long"), DocCell::with_formula(&format!("\"{long}\""), None))
                    .set(user("Fits"), DocCell::with_formula(&format!("\"{fits}\""), None)),
            ),
        )
        .build();
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    let found = |name: &str| res.resolve(&sheet(0), &user(name)).unwrap();
    assert_eq!(worked.text_of(&sheet(0), &user("Fits"), &found("Fits")).map(|t| t.len()), Some(MAX_ANSWER_TEXT), "the most is kept");
    assert_eq!(worked.text_of(&sheet(0), &user("Long"), &found("Long")), None, "one byte more is no answer");
}

#[test]
fn the_text_a_reader_keeps_is_bounded_in_all_and_past_it_the_rest_is_read_as_saved() {
    // 300 cells of 60 KB each is 18 MB of answers against the 16 MB a reader holds: it stops, and says so.
    let text = format!("\"{}\"", "a".repeat(60_000));
    let mut page = PageBuilder::new();
    for id in 1..=300 {
        page = page.shape(ShapeBuilder::new(id).set(user("T"), DocCell::with_formula(&text, None)));
    }
    let doc = DocBuilder::new().page(1, page).build();
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    reset_counts();
    let answered = (0..300)
        .filter(|at| {
            let found = res.resolve(&sheet(*at), &user("T")).unwrap();
            worked.text_of(&sheet(*at), &user("T"), &found).is_some()
        })
        .count();
    assert!(answered * 60_000 < MAX_ANSWER_BYTES + 60_000 * 2, "at most the bytes a reader holds were kept: {answered} answers");
    assert!(answered > 100 && answered < 300, "some were answered and the rest were not: {answered}");
    assert!(counts().unanswered > 0);
}

/// A number cell whose value is the marker `Themed` reads as the picture reads it: a Process of a Basic Flowchart drawing and a connector reach some
/// thirty of them through the `Theme` style, and each is the number the renderer draws with. The marker has no number of its own: read as none, it would make the draw.io writer
/// write a shape with no fill and no line, and the snap and the window would take a themed shape for one that draws no line.
#[test]
fn a_number_that_holds_the_theme_marker_reads_as_the_picture_reads_it() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"template": "basic_flowchart", "units": "us"})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let mut drop = |x: f64| {
        let made =
            s.execute("shape.drop", &serde_json::json!({"master": "Process", "stencil": "flowchart", "page": page, "x": x, "y": 3.0})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b) = (drop(2.0), drop(5.0));
    let made = s.execute("connector.add", &serde_json::json!({"page": page, "from": {"id": a}, "to": {"id": b}})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let doc = s.document().unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut themed = 0;
    for id in [a, connector] {
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
        for name in THEMED_NUMBERS {
            let addr = CellAddr::direct(name);
            let Some(found) = res.resolve(&sheet, &addr) else { continue };
            if !found.value.cell.and_then(|c| c.value.as_ref()).is_some_and(|v| v.is_themed()) {
                continue;
            }
            themed += 1;
            let picture = match diacraft_render::read_cell(doc, &sheet, &addr) {
                CellValue::Num(n) => Some(n),
                _ => None,
            };
            assert_eq!(worked.number_of(&sheet, &addr, &found), picture, "shape {id}, {name}");
        }
    }
    assert!(themed >= 20, "the shapes read their look from the theme: {themed} cells");
    for (id, name) in [(a, "FillPattern"), (a, "LinePattern"), (connector, "LinePattern")] {
        let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
        let addr = CellAddr::direct(name);
        let found = res.resolve(&sheet, &addr).unwrap();
        assert!(worked.number_of(&sheet, &addr, &found).is_some_and(|n| n != 0.0), "shape {id} draws its {name}");
    }
}

/// Where the theme gives no answer for a cell that holds the marker (a formula the evaluator cannot work out), the cell reads as the root style's of the same name, as the picture
/// reads it; a page with no theme answers `THEMEVAL()` with the root's cell itself.
#[test]
fn a_marker_the_theme_gives_no_answer_for_reads_as_the_root_styles_cell() {
    use diacraft_testkit::build::StyleBuilder;
    let theme = StyleBuilder::new()
        .name("Theme")
        .links(Some(0), Some(0), Some(0))
        .formula("LinePattern", "THEMEVAL()", "Themed")
        .formula("LineWeight", "NOSUCHFUNCTION()", "Themed")
        .formula("FillPattern", "THEMEVAL()", "Themed");
    let doc = DocBuilder::new()
        .root(|r| r.cell("LinePattern", "1").cell("LineWeight", "0.03").cell("FillPattern", "1"))
        .style(1, theme)
        .page(1, PageBuilder::new().shape(ShapeBuilder::new(1).links(Some(1), Some(1), Some(1))))
        .build();
    let res = Resolver::new(&doc);
    let worked = Worked::new(&doc);
    for (name, want) in [("LinePattern", 1.0), ("LineWeight", 0.03), ("FillPattern", 1.0)] {
        let addr = CellAddr::direct(name);
        let found = res.resolve(&sheet(0), &addr).unwrap();
        assert_eq!(worked.number_of(&sheet(0), &addr, &found), Some(want), "{name}");
        assert_eq!(diacraft_render::read_cell(&doc, &sheet(0), &addr), CellValue::Num(want), "{name}: the picture reads it so");
    }
}
