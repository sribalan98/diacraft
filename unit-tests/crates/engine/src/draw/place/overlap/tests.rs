use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// A one-inch square with its centre at (`x`, 1) on a page 20 by 20 inches, its outline one closed path: only a shape with an area takes part in the check.
fn square(id: u32, x: f64) -> ShapeBuilder {
    let mut square = ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", "1")
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .cell("Angle", "0");
    for (ix, (x, y)) in (1..).zip([("0", "0"), ("1", "0"), ("1", "1"), ("0", "1"), ("0", "0")]) {
        let row = RowKey::Ix(ix);
        square = square.row_type("Geometry", Some(0), row.clone(), if ix == 1 { "MoveTo" } else { "LineTo" });
        square = square.row_cell("Geometry", Some(0), row.clone(), "X", x).row_cell("Geometry", Some(0), row, "Y", y);
    }
    square
}

/// A page whose sweep is stopped after `most` pairs says which shapes had pairs left to measure and were not found to overlap; a page measured whole has none.
#[test]
fn a_page_that_is_cut_names_the_shapes_it_did_not_finish() {
    let page = [1.0, 1.5, 1.8, 10.0]
        .into_iter()
        .zip(1..)
        .fold(PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20"), |page, (x, id)| page.shape(square(id, x)));
    let doc = DocBuilder::new().page(1, page).build();
    let whole = overlapping(&doc, 1);
    assert_eq!((whole.shapes, whole.cut, whole.left), (vec![1, 2, 3], false, vec![]));
    let cut = overlapping_within(&doc, 1, 1);
    assert_eq!((cut.shapes, cut.cut, cut.left), (vec![1, 2], true, vec![3, 4]));
}
