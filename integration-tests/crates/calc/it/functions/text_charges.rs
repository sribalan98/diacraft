//! The work a text function does is charged to the budget before or as it is done: a step stands for 64 bytes of text a function reads, copies, builds
//! or parses, and for each place walked (`Budget`, `rules::UNITS_PER_STEP`). The tests hold `SUBSTITUTE` to a charge for the bytes it builds,
//! a fraction picture to a few steps, and a master's field texts to a charge and a limit in bytes.

use std::sync::Arc;

use diacraft_calc::{CellAddress, EvalCtx, EvalOptions, Evaluator, Value};
use diacraft_doc::{Cell, CellAddr, Owner, Resolver, RowKey, ShapeRef, SheetRef, TextPart, Value as Held};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::{probe, probe_addr};

/// The steps the probe formula took, and what it gave.
fn steps_of(formula: &str) -> (u64, Value) {
    let (doc, at) = probe(|s| s, formula);
    let mut ctx = EvalCtx::new(EvalOptions::default(), Default::default());
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let v = ev.evaluate(&at);
    (ev.stats().steps, v)
}

/// `SUBSTITUTE` charges what it builds, as `REPLACE`, `REPT` and `&` do: a call that turns 1,024 letters into 1,047,552 bytes takes a step for
/// each 64 of those bytes at the least.
#[test]
fn substitute_charges_the_text_it_builds() {
    let (steps, v) = steps_of("SUBSTITUTE(REPT(\"a\", 1024), \"a\", REPT(\"b\", 1023))");
    let Value::Text(t) = &v else { panic!("SUBSTITUTE gave {v:?}") };
    assert_eq!(t.len(), 1024 * 1023);
    assert!(steps >= (1024 * 1023 / 64) as u64, "{steps} steps for {} bytes built", t.len());
}

/// A fraction picture with five `#` after the slash finds its fraction by an accelerated Stern-Brocot walk of logarithmic depth, so no step is charged
/// for denominators tried: `FORMAT` charges the picture and the text it gives, and the call stays a few steps.
#[test]
fn a_fraction_picture_charges_the_denominators_it_tries() {
    let (steps, v) = steps_of("FORMAT(0.123456789, \"#/#####\")");
    let Value::Text(t) = &v else { panic!("FORMAT gave {v:?}") };
    assert!(t.contains('/'), "a fraction: {t}");
    assert!(steps < 100, "{steps} steps for the bounded fraction search");
}

/// `TEXTWIDTH` of a text inherited from a master puts each field's value through its picture first, and a picture of many `@` builds many times the text it
/// reads. That work is charged by the bytes built, as `FORMAT`'s is, also when the text comes out too long to measure: whether the text is built whole or
/// cut short, it holds the text of one field at least.
#[test]
fn a_text_measure_charges_the_field_texts_it_builds() {
    let (value, picture) = ("x".repeat(256), "@".repeat(4_095));
    let field = |ix: u32, cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(ix), cell);
    let mut master = ShapeBuilder::new(6).text_parts((0..8).map(|ix| TextPart::Fld { ix, text: Arc::from("a") }).collect());
    let mut shape = ShapeBuilder::new(10).master(1).row_formula("User", None, RowKey::name("Probe"), "Value", "IFERROR(TEXTWIDTH(TheText),0)", "0");
    for ix in 0..8 {
        master = master.set(field(ix, "Format"), Cell::constant(Held::from_text(&picture)));
        shape = shape.set(field(ix, "Value"), Cell::constant(Held::from_text(&value)).with_unit("STR"));
    }
    let doc = DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, PageBuilder::new().shape(shape)).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let mut ctx = EvalCtx::new(EvalOptions::default(), Default::default());
    let mut ev = Evaluator::new(&doc, &mut ctx);
    let _ = ev.evaluate(&at);
    let (steps, one_field) = (ev.stats().steps, 256 * 4_095);
    assert!(steps >= one_field / 64, "{steps} steps for fields of {one_field} bytes each");
}

/// The reader of a master's text, which the renderer and the text measure read, builds no more than the bytes of one text for all its fields
/// together: what fits is shown, and past it the master's characters stand, however many fields there are and however much each picture grows its
/// value.
#[test]
fn the_text_a_shape_shows_from_its_master_is_built_within_the_bytes_of_one_text() {
    let (value, picture) = ("x".repeat(256), "@".repeat(4_095));
    let field = |ix: u32, cell: &str| CellAddr::in_row("Field", None, RowKey::Ix(ix), cell);
    let parts: Vec<TextPart> = (0..8).map(|ix| TextPart::Fld { ix, text: Arc::from("a") }).collect();
    let mut master = ShapeBuilder::new(6).text_parts(parts.clone());
    let mut shape = ShapeBuilder::new(10).master(1);
    for ix in 0..8 {
        master = master.set(field(ix, "Format"), Cell::constant(Held::from_text(&picture)));
        shape = shape.set(field(ix, "Value"), Cell::constant(Held::from_text(&value)).with_unit("STR"));
    }
    let doc = DocBuilder::new().master(1, MasterBuilder::new().shape(master)).page(1, PageBuilder::new().shape(shape)).build();
    let at = ShapeRef::top(Owner::Page(1), 0);
    let shown = diacraft_calc::inherited_parts(&Resolver::new(&doc), &at, &parts);
    let lengths: Vec<usize> = shown.iter().map(|part| if let TextPart::Fld { text, .. } = part { text.len() } else { 0 }).collect();
    let bytes: usize = lengths.iter().sum();
    assert!(bytes <= diacraft_calc::rules::MAX_TEXT_BYTES, "{bytes} bytes built for one text: {lengths:?}");
    assert_eq!(lengths, [256 * 4_095, 1, 1, 1, 1, 1, 1, 1], "the first field fits and the others do not");
}
