use diacraft_testkit::build::DocBuilder;
use diacraft_testkit::build::PageBuilder;

use super::*;

fn settings_of(page: PageBuilder) -> PageSettings {
    page_settings(&DocBuilder::new().page(1, page).build(), 1).unwrap()
}

#[test]
fn the_rulers_count_in_the_unit_of_the_pages_drawing_scale() {
    // A metric page: 1 mm of paper to 1 mm of drawing, stored in inches with the unit MM.
    let metric = PageBuilder::new()
        .cell("PageWidth", "11.693")
        .cell("PageHeight", "8.268")
        .cell_u("PageScale", "0.0393701", "MM")
        .cell_u("DrawingScale", "0.0393701", "MM")
        .cell("XRulerOrigin", "1.5");
    let s = settings_of(metric);
    assert_eq!(s.ruler_unit, Unit::Millimetre);
    assert_eq!(s.drawing_scale, 1.0);
    assert_eq!(s.ruler_origin.0, 1.5);
}

#[test]
fn a_scaled_page_gives_paper_over_drawing_and_a_page_with_no_unit_counts_inches() {
    // 1 inch of paper to 12 inches (1 foot) of drawing.
    let scaled = PageBuilder::new().cell("PageWidth", "96").cell("PageHeight", "72").cell("PageScale", "1").cell_u("DrawingScale", "12", "FT");
    let s = settings_of(scaled);
    assert_eq!(s.ruler_unit, Unit::Foot);
    assert!((s.drawing_scale - 1.0 / 12.0).abs() < 1e-12);
    let bare = PageBuilder::new().cell("PageWidth", "4").cell("PageHeight", "4").cell("PageScale", "1").cell("DrawingScale", "1");
    let s = settings_of(bare);
    assert_eq!((s.ruler_unit, s.drawing_scale), (Unit::Inch, 1.0));
}

#[test]
fn a_unit_that_is_no_length_or_no_unit_at_all_reads_inches_and_a_scale_that_is_no_number_reads_one() {
    let odd =
        PageBuilder::new().cell("PageWidth", "4").cell("PageHeight", "4").cell_u("PageScale", "0", "DEG").cell_u("DrawingScale", "-3", "not a unit");
    let s = settings_of(odd);
    assert_eq!((s.ruler_unit, s.drawing_scale), (Unit::Inch, 1.0));
}
