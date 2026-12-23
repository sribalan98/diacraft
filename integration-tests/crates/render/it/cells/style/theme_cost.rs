//! What the cells of a theme cost a frame, counted in the steps it may spend on them (`Limits::max_theme_steps`): a page of shapes of one look is themed whole in some tens of steps a shape,
//! and one whose shapes all differ in some hundreds. The numbers beside `MAX_THEME_STEPS_PER_FRAME` and in `docs/commands/themes.md` stand on these.

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_render::{Limits, Parallel, Renderer, SkipKind};
use diacraft_testkit::build::ShapeBuilder;
use diacraft_testkit::theme::ThemeXml;

use crate::support::*;

/// The cells that select a theme, the one the document holds (`ThemeXml`).
const SCHEMES: [&str; 5] = ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"];

/// The cells of a shape that a drawing under a theme gives the theme to answer.
const THEMED: [&str; 26] = [
    "FillPattern",
    "FillForegnd",
    "FillBkgnd",
    "FillForegndTrans",
    "FillBkgndTrans",
    "FillGradientEnabled",
    "FillGradientDir",
    "FillGradientAngle",
    "RotateGradientWithShape",
    "LinePattern",
    "LineColor",
    "LineWeight",
    "LineColorTrans",
    "LineCap",
    "Rounding",
    "CompoundType",
    "LineGradientEnabled",
    "ShdwPattern",
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwBlur",
    "GlowSize",
    "SoftEdgesSize",
    "SketchEnabled",
];

/// The columns of the grid the shapes stand in, 0.05 inch apart.
const COLUMNS: u32 = 80;

fn marker() -> Cell {
    Cell::with_formula("THEMEVAL()", Some(Value::from_text("Themed")))
}

/// Shape number `i` of the grid, a small square with a label, whose cells are the theme's. Its `QuickStyleType` is `kind`, a number of the look that changes no answer.
fn themed_square(i: u32, kind: u32) -> ShapeBuilder {
    let (column, row) = (f64::from(i % COLUMNS), f64::from(i / COLUMNS));
    let shape = SCHEMES.iter().fold(rect(i + 1, column * 0.05, row * 0.05, 0.04, 0.04), |shape, name| shape.cell(name, "40"));
    let shape = shape
        .cell("QuickStyleFillColor", "2")
        .cell("QuickStyleFillMatrix", "1")
        .cell("QuickStyleLineColor", "2")
        .cell("QuickStyleLineMatrix", "1")
        .cell("QuickStyleType", &kind.to_string());
    let shape = THEMED.iter().fold(shape, |shape, name| shape.set(CellAddr::direct(name), marker()));
    ["Color", "Font", "Style"]
        .iter()
        .fold(shape.text("a"), |shape, name| shape.set(CellAddr::in_row("Character", None, RowKey::Ix(0), name), marker()))
        .row_cell("Character", None, RowKey::Ix(0), "Size", "0.02")
}

/// A page of `n` squares: of one look, or each of a look of its own.
pub(crate) fn themed_page(n: u32, one_look: bool) -> Document {
    let squares = (0..n).map(|i| themed_square(i, if one_look { 0 } else { i + 10 }));
    let height = f64::from(n.div_ceil(COLUMNS)) * 0.05;
    let page = squares.fold(page(f64::from(COLUMNS) * 0.05, height), |page, shape| page.shape(shape));
    let mut doc = base().page(1, page).build();
    let colours = ["111111", "fefefe", "44546a", "e7e6e6", "5b9bd5", "ed7d31", "a5a5a5", "ffc000", "4472c4", "70ae47", "0563c1", "954f72"];
    doc.themes.push(ThemeXml { colours, ..ThemeXml::default() }.part());
    doc
}

/// How many cells a frame of `doc` left without the theme's answer, with `steps` for them all.
fn unanswered(doc: &Document, steps: u64) -> usize {
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits { max_theme_steps: steps, ..Limits::unlimited_time() });
    draw_with(&mut renderer, doc).r.count(SkipKind::ThemeUnanswered)
}

/// The fewest steps that answer every themed cell of `doc`, to the nearest `fine`.
fn steps_needed(doc: &Document, fine: u64) -> u64 {
    let (mut short, mut enough) = (0, 64_000_000);
    assert_eq!(unanswered(doc, enough), 0, "the theme answers every cell asked");
    while enough - short > fine {
        let middle = short.midpoint(enough);
        if unanswered(doc, middle) == 0 { enough = middle } else { short = middle }
    }
    enough
}

#[test]
fn a_shape_of_a_look_the_page_has_already_costs_some_tens_of_steps_and_one_of_its_own_some_hundreds() {
    const SHAPES: u32 = 800;
    let each = |one_look: bool| {
        // What the first shape costs is not a shape's share: the page of one shape is taken off.
        let (first, all) = (steps_needed(&themed_page(1, one_look), 64), steps_needed(&themed_page(SHAPES, one_look), 1_024));
        all.saturating_sub(first) / u64::from(SHAPES - 1)
    };
    let (alike, apart) = (each(true), each(false));
    eprintln!("steps of the themed cells of a shape: {alike} of a look met before, {apart} of a look of its own");
    assert!(alike <= 80, "{alike} steps for a shape of a look met before: 400,000 of them are to be themed in a frame");
    assert!(apart <= 800, "{apart} steps for a shape of a look of its own: 40,000 of them are to be themed in a frame");
}

#[test]
fn a_page_past_the_steps_says_how_many_cells_were_left_and_is_the_same_page_on_threads() {
    for (one_look, steps) in [(true, 20_000), (false, 200_000)] {
        let doc = themed_page(1_200, one_look);
        for steps in [steps, Limits::default().max_theme_steps] {
            let on = |threads: usize| {
                let mut renderer = Renderer::new();
                renderer.set_limits(Limits { max_theme_steps: steps, ..Limits::unlimited_time() });
                renderer.set_parallel(Parallel::eager(threads));
                draw_with(&mut renderer, &doc)
            };
            let one = on(1);
            assert_eq!(one.r.count(SkipKind::ThemeUnanswered) > 0, steps <= 200_000, "one look {one_look}, {steps} steps: {:?}", one.r.skipped);
            for threads in [2, 7] {
                let many = on(threads);
                assert!(many.r.rgba_premul == one.r.rgba_premul, "one look {one_look}, {steps} steps on {threads} threads: another picture");
                assert_eq!(many.r.skipped, one.r.skipped, "one look {one_look}, {steps} steps on {threads} threads");
            }
        }
    }
}
