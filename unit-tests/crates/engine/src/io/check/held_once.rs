//! The check of a file that was read back beside the drawing it was written from, whose model holds the drawing's own shapes: it says what the file says otherwise, as it does of a model of its own.

use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape};
use diacraft_sheetxml::model::hold_shapes_once;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::{Class, said, set_cell, shape_mut};

/// A drawing of two pages of forty boxes each, as the file it was written to reads.
fn opened() -> Document {
    let page = |name: &str| {
        (1..=40).fold(PageBuilder::new().name(name).cell("PageWidth", "11").cell("PageHeight", "8.5"), |page, id| {
            let at = f64::from(id) / 4.0;
            page.shape(ShapeBuilder::new(id).cell("PinX", &at.to_string()).cell("PinY", "2").cell("Width", "1").cell("Height", "0.5"))
        })
    };
    read(&DocBuilder::new().page(1, page("Page-1")).page(2, page("Page-2")).build())
}

/// The model of the file that `doc` is written to.
fn read(doc: &Document) -> Document {
    let bytes = diacraft_vsdx::write(doc, None).expect("a file");
    diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).expect("a drawing").0
}

/// The shapes of the page at `at`.
fn shapes(doc: &Document, at: usize) -> Vec<&Arc<Shape>> {
    doc.pages.get(at).expect("a page").shapes.iter().collect()
}

#[test]
fn a_cell_the_file_says_otherwise_is_told_on_a_page_that_holds_the_drawings_shapes_everywhere_else() {
    let drawing = opened();
    let mut lost = drawing.clone();
    set_cell(shape_mut(&mut lost, 7), "PinX", "9");
    let mut file = read(&lost);
    let alone = said(&drawing, &file);
    assert_eq!(alone.0, vec![(Class::Geometry, 1)]);
    for at in 0..2 {
        let page: &mut Page = Arc::make_mut(file.pages.get_mut(at).expect("a page"));
        let _twins = hold_shapes_once(&mut page.shapes, &drawing.pages.get(at).expect("a page").shapes);
    }
    let own: Vec<(usize, u32)> = (0..2)
        .flat_map(|at| shapes(&file, at).into_iter().zip(shapes(&drawing, at)).filter(|(a, b)| !Arc::ptr_eq(a, b)).map(move |(a, _)| (at, a.id)))
        .collect();
    assert_eq!(own, [(0, 7)], "every other shape of the file is the drawing's own");
    assert_eq!(said(&drawing, &file), alone);
}
