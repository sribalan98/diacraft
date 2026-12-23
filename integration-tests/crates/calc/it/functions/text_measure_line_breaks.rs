//! `TEXTWIDTH` of a text broken into lines: the census's texts of `Customer` and `Cust`, in a face of
//! the advances of Carlito Regular (Calibri's open twin). Every number is the margins, the advances and the space that the end of a line measures as.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, Fonts, Value};
use diacraft_doc::{Owner, RowKey, ShapeRef, SheetRef};
use diacraft_fonts::synth::SynthFont;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::text_measure::{db_of, parts, pt};
use crate::probe_addr;

/// `TEXTWIDTH` of `text` at 12 pt with side margins of 4 pt, on a page at 1:1, in inches.
fn width_of(face: &SynthFont, text: &str) -> f64 {
    let shape = ShapeBuilder::new(1)
        .text_parts(parts(text))
        .row_cell("Character", None, RowKey::Ix(0), "Font", "Census")
        .row_cell("Character", None, RowKey::Ix(0), "Size", &pt(12.0).to_string())
        .cell("LeftMargin", &pt(4.0).to_string())
        .cell("RightMargin", &pt(4.0).to_string())
        .row_formula("User", None, RowKey::name("Probe"), "Value", "TEXTWIDTH(TheText)", "0");
    let page = PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", "1").shape(shape);
    let doc = DocBuilder::new().page(1, page).build();
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), probe_addr());
    let fonts = Fonts::new(db_of(std::slice::from_ref(face)));
    let mut ctx = EvalCtx::new(EvalOptions { fonts: Some(fonts), ..EvalOptions::default() }, Budget::default());
    match Evaluator::new(&doc, &mut ctx).evaluate(&at) {
        Value::Number(q) => q.stored,
        other => panic!("{text:?}: {other:?}"),
    }
}

/// Each broken text is as wide as its first line with a space after it, `Customer` 0.8084 inch, and not the 0.7707 it would be with the space
/// on the last line alone. `Cust` by itself is 0.4463.
#[test]
fn a_line_break_and_a_paragraph_break_leave_the_first_line_as_wide_as_the_text_alone() {
    let mut face = SynthFont::new("Census");
    face.units_per_em = 2048;
    for (ch, advance) in [('C', 1092), ('u', 1076), ('s', 801), ('t', 686), ('o', 1080), ('m', 1636), ('e', 1019), ('r', 714), (' ', 463)] {
        face = face.advance(ch, advance);
    }
    let broken = ["Customer", "Customer\u{2028}Cust", "Customer\nCust"];
    for text in broken {
        let width = width_of(&face, text);
        assert!((width - 0.8084).abs() < 1e-4, "{text:?}: {width}");
    }
    let width = width_of(&face, "Cust");
    assert!((width - 0.4463).abs() < 1e-4, "Cust: {width}");
}
