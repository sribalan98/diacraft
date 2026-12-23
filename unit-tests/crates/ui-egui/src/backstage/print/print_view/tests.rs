use diacraft_engine::print::plan;
use diacraft_testkit::build::{DocBuilder, PageBuilder};

use super::*;

fn doc() -> diacraft_engine::doc::Document {
    let page = |w: &str, h: &str| PageBuilder::new().cell("PageWidth", w).cell("PageHeight", h).cell("PageScale", "1").cell("DrawingScale", "1");
    DocBuilder::new().page(1, page("11", "8.5")).page(2, page("17", "11").cell("PrintPageOrientation", "1").cell("PaperKind", "9")).build()
}

#[test]
fn the_summary_says_the_paper_the_scale_and_the_sheets() {
    let doc = doc();
    let one = plan(&doc, diacraft_engine::print::Pages::One(1)).unwrap();
    assert_eq!(summary(&one, 0), ["Page-1: Letter, landscape, 11 by 8.5 inches.", "Prints at 100%.", "Takes 1 sheet."].map(str::to_owned));
    let both = plan(&doc, diacraft_engine::print::Pages::All).unwrap();
    let lines = summary(&both, 1);
    assert_eq!(lines[0], "2 pages, 4 sheets in all.");
    assert!(lines[1].starts_with("Page-2: A4, portrait, 8.27 by 11.69 inches."), "{lines:?}");
    assert_eq!(lines[3], "Takes 3 sheets: 3 across and 1 down.");
    assert_eq!(lines[4], "The page is landscape and its paper portrait: it takes 3 sheets.");
    assert!(summary(&both, 9).len() == 1, "a sheet that is not there names no page");
}

#[test]
fn the_summary_says_what_a_view_or_a_selection_keeps_of_the_page() {
    use diacraft_engine::print::{Pages, Rect};
    let doc = doc();
    let view = plan(&doc, Pages::View { page: 1, area: Rect::new(1.0, 1.0, 4.5, 3.25) }).unwrap();
    assert_eq!(summary(&view, 0)[0], "The part in view: 3.5 by 2.25 inches of Page-1.");
    let one = DocBuilder::new()
        .page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").shape(diacraft_testkit::build::ShapeBuilder::new(4)))
        .build();
    let selection = plan(&one, Pages::Selection { page: 1, shapes: vec![4] }).unwrap();
    assert_eq!(summary(&selection, 0)[0], "Only the shape selected.");
}
