//! The formatting commands read a cell that holds a formula and no saved value as the picture draws it, and not as a cell that holds nothing: the
//! planners that decide what to write (Quick Styles, fill and line, the text of a run) ask what a cell holds, and a cell the file saved no value for holds what its
//! formula says.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Shape, Value};

use super::super::{Paint, Rgb, ShapeFormat, format_shapes};

use crate::draw::page_mut;

use super::super::unsaved_tests::{cell_of, formula_text, set, themed_shape, with_unsaved_fill};

fn solid(colour: (u8, u8, u8)) -> ShapeFormat {
    ShapeFormat { fill: Some(Paint::Colour(Rgb(colour.0, colour.1, colour.2))), ..ShapeFormat::default() }
}

#[test]
fn a_solid_colour_turns_off_a_gradient_that_a_formula_with_no_saved_value_turns_on() {
    // The picture draws the gradient (the flag works out to 1), so a colour chosen for the fill must turn it off, as it does for a flag that was saved as 1.
    let mut doc = with_unsaved_fill("1", "0+1");
    format_shapes(&mut doc, 1, &[1], &solid((10, 20, 30))).unwrap();
    let flag = cell_of(&doc, "FillGradientEnabled");
    assert!(formula_text(&flag).is_none() && flag.value.as_ref().map(Value::text) == Some("0"), "the flag is turned off: {flag:?}");
    // A flag that works out to 0 is left as it is.
    let mut doc = with_unsaved_fill("1", "1-1");
    format_shapes(&mut doc, 1, &[1], &solid((10, 20, 30))).unwrap();
    assert_eq!(formula_text(&cell_of(&doc, "FillGradientEnabled")), Some("1-1"), "a gradient that is off is not written");
}

#[test]
fn a_solid_colour_keeps_a_pattern_that_a_formula_with_no_saved_value_works_out_to() {
    // Pattern 2 is a pattern a colour shows under; read as holding nothing it was replaced by a solid fill, 1.
    let mut doc = with_unsaved_fill("1+1", "0");
    format_shapes(&mut doc, 1, &[1], &solid((10, 20, 30))).unwrap();
    assert_eq!(formula_text(&cell_of(&doc, "FillPattern")), Some("1+1"), "the pattern stands");
    // One that works out to a pattern no fill has (0 is none) is made solid, as one saved as 0 is.
    let mut doc = with_unsaved_fill("1-1", "0");
    format_shapes(&mut doc, 1, &[1], &solid((10, 20, 30))).unwrap();
    let pattern = cell_of(&doc, "FillPattern");
    assert!(formula_text(&pattern).is_none() && pattern.value.as_ref().map(Value::text) == Some("1"), "{pattern:?}");
}

#[test]
fn the_look_reader_works_a_cell_with_no_saved_value_out_in_steps_of_its_own() {
    // The steps of the themed cells are none here, and the cell is worked out all the same: its steps are its own, as the picture's frame has them.
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(Shape::new(1)));
    set(&mut doc, "FillForegnd", Cell::with_formula("RGB(1,2,3)", None));
    let mut ctx = diacraft_calc::EvalCtx::new(diacraft_calc::EvalOptions::default(), diacraft_calc::Budget::with_steps(0));
    let reader = super::super::look::Reader::new(&doc, &mut ctx);
    let sheet = diacraft_doc::SheetRef::Shape(doc.find_shape(Owner::Page(1), 1).unwrap());
    assert_eq!(reader.colour(&sheet, &CellAddr::direct("FillForegnd")), Some(Rgb(1, 2, 3)));
}

// ---- one budget for a command ----

#[test]
fn the_gallery_works_what_it_reads_out_in_one_budget_for_all_its_tiles_and_not_one_for_each() {
    use super::super::look::UnsavedBudget;
    use super::super::quick::quick_tiles_within;

    // A gallery reads the shape once and again for each of its 46 tiles, each in a reader of its own. The steps for the cells with no saved value are the command's: a
    // budget that the readers take from in turn, and that the first exhaustion ends for the rest, which read their cells as they were before (the picture does the same).
    let doc = themed_shape(true);
    let fills = |look: &super::super::QuickLook| look.variants.iter().chain(&look.styles).map(|tile| tile.fill.map(|c| c.hex())).collect::<Vec<_>>();
    let plenty = UnsavedBudget::new(10_000_000);
    let full = quick_tiles_within(&doc, 1, &[1], &plenty).unwrap();
    let needed = 10_000_000 - plenty.left();
    assert!(needed > 1_000, "the gallery worked cells out: {needed} steps");
    let full = fills(&full);
    assert!(full.iter().collect::<std::collections::HashSet<_>>().len() > 2, "the theme gives the tiles different fills: {full:?}");

    let nothing = UnsavedBudget::new(0);
    let none = fills(&quick_tiles_within(&doc, 1, &[1], &nothing).unwrap());
    assert_eq!(nothing.left(), 0);

    // A quarter of what the gallery needs: spent whole, and not once for each reader.
    let quarter = UnsavedBudget::new(needed / 4);
    let some = fills(&quick_tiles_within(&doc, 1, &[1], &quarter).unwrap());
    assert_eq!(quarter.left(), 0, "the budget was spent: it is one for the gallery");
    // The first and the last tile that the theme gives a fill other than the default one.
    let differ: Vec<usize> = (0..full.len()).filter(|&i| full.get(i) != none.get(i)).collect();
    let (first, last) = (differ[0], differ[differ.len() - 1]);
    assert!(first < last, "the tiles the theme colours are not one: {differ:?}");
    assert_eq!(some.get(first), full.get(first), "the first tile was worked out");
    assert_eq!(some.get(last), none.get(last), "the last was left to its default when the steps were spent");
}
