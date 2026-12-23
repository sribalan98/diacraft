//! What one reading spends on the cells whose value is the theme's. It has no clock (an `.odg` save reads every shape of a drawing with one), so the steps are all that bounds it.

use diacraft_doc::{Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::theme::ThemeXml;

use super::super::eval_ctx;
use super::*;

/// The cells of the shape that is read. Each holds a number, 0 in the root style.
const CELLS: [&str; 6] = ["LineCap", "Rounding", "BeginArrow", "EndArrow", "ShdwPattern", "CompoundType"];

/// What the six cells of a shape read as, where each holds `formula` and the theme's marker, with the steps the formulas took and those that the answers kept by look took.
fn read(formula: &str) -> (Vec<Val>, u64, u64) {
    let shape = CELLS.iter().fold(ShapeBuilder::new(1), |shape, cell| shape.formula(cell, formula, "Themed"));
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    let mut ctx = eval_ctx();
    let had = ctx.steps_left();
    let reader = Reader::new(&doc, &mut ctx);
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0));
    let read = CELLS.iter().map(|cell| reader.val(&sheet, &CellAddr::direct(cell))).collect();
    let (left, by_look) = (reader.ev.borrow().steps_left(), reader.look_steps.get());
    (read, had - left, MAX_THEME_STEPS_PER_FRAME - by_look)
}

#[test]
fn a_long_formula_of_a_themed_cell_ends_at_the_steps_of_one_shape() {
    // A little over a million steps, and 7: a text of a thousand letters grown to a million, and each letter of that replaced.
    let thousand = "a".repeat(1_000);
    let (read, formulas, by_look) = read(&format!("LEN(SUBSTITUTE(SUBSTITUTE(\"{thousand}\",\"a\",\"{thousand}\"),\"a\",\"b\"))*0+7"));
    assert_eq!(read.iter().filter(|val| **val == Val::Num(7.0)).count(), 3, "the cells that four million steps answer: {read:?}");
    assert!(formulas <= diacraft_render::limits::MAX_THEME_STEPS_PER_SHAPE, "{formulas} steps");
    assert_eq!(by_look, 0, "no answer was the theme's own");
}

#[test]
fn an_answer_of_the_theme_itself_takes_nothing_from_the_formulas() {
    let (_, formulas, by_look) = read("THEMEVAL()");
    assert_eq!(formulas, 0);
    assert!((CELLS.len() as u64..1_000).contains(&by_look), "{by_look} steps for the theme's own answers");
}

/// A save reads every shape of a drawing with one reading, and a box that finds no steps left is written without its theme for good. The reading has fewer steps here than the page has themed
/// cells, so the theme's own answers cannot come out of them.
#[test]
fn every_box_of_a_long_page_has_the_theme_s_own_answers_from_one_reading() {
    const BOXES: u32 = 2_000;
    let page = (0..BOXES).fold(PageBuilder::new(), |page, i| {
        let schemes = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];
        let shape = schemes.iter().fold(ShapeBuilder::new(i + 1), |shape, cell| shape.cell(cell, "40"));
        let shape = shape.cell("QuickStyleLineMatrix", "2").cell("QuickStyleFillMatrix", "1");
        let cells = CELLS.iter().chain(&["LineWeight", "LineColor", "FillForegnd", "FillBkgnd"]);
        page.shape(cells.fold(shape, |shape, cell| shape.formula(cell, "THEMEVAL()", "Themed")))
    });
    let mut doc = DocBuilder::new().page(1, page).build();
    let of_no_theme = weights(&doc, 1);
    doc.themes.push(ThemeXml::default().part());
    let of_the_theme = weights(&doc, 1);
    assert_ne!(of_the_theme, of_no_theme, "the theme gives the line a weight of its own");
    let all = weights(&doc, BOXES);
    let lost = all.iter().filter(|weight| **weight != of_the_theme[0]).count();
    assert_eq!(lost, 0, "boxes of {BOXES} that have lost the theme's line");
}

/// The line weight of each of the first `n` boxes of page 1, read after the box's other themed cells, by a reading with 5,000 steps.
fn weights(doc: &Document, n: u32) -> Vec<Val> {
    let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(5_000));
    let reader = Reader::new(doc, &mut ctx);
    (0..n)
        .map(|at| {
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), at));
            for cell in CELLS.iter().chain(&["LineColor", "FillForegnd", "FillBkgnd"]) {
                reader.val(&sheet, &CellAddr::direct(cell));
            }
            reader.val(&sheet, &CellAddr::direct("LineWeight"))
        })
        .collect()
}
