//! What a comparison reads of two drawings: the look up of a style or a master is one probe in a table made once, so a drawing of many shapes, styles and
//! masters is compared by a count of reads that grows with their sum and not with their product.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Links, Master, Shape, ShapeList, Style};
use diacraft_engine::diff::{self, Request};

const SHAPES: u32 = 500;
const STYLES: u32 = 2_000;
const MASTERS: u32 = 2_000;

/// A page of shapes, each on the last style for its three families and an instance of the last master, all pinned `x` inches from the left.
fn crowded(x: f64) -> Document {
    let mut doc = Document::new_blank();
    for n in 1..=STYLES {
        let name: Arc<str> = Arc::from(format!("Style {n}").as_str());
        doc.add_style(Style { id: 100 + n, name: Some(name.clone()), name_u: Some(name), ..Style::default() }).unwrap();
    }
    for n in 1..=MASTERS {
        let name: Arc<str> = Arc::from(format!("Master {n}").as_str());
        let shapes = ShapeList::from_vec(vec![Arc::new(Shape::new(1))]);
        doc.add_master(Master { id: n, name: Some(name.clone()), name_u: Some(name), shapes, ..Master::default() }).unwrap();
    }
    let last = Some(100 + STYLES);
    let shapes = (1..=SHAPES)
        .map(|n| {
            let mut shape = Shape::new(n);
            shape.master = Some(MASTERS);
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.links = Links { line: last, fill: last, text: last };
            sheet.set_cell(&CellAddr::direct("PinX"), Cell::number(x)).unwrap();
            Arc::new(shape)
        })
        .collect();
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = ShapeList::from_vec(shapes);
    doc
}

#[test]
fn the_lookups_of_a_comparison_are_counted_by_the_shapes_and_the_styles_and_not_by_their_product() {
    let (older, newer) = (crowded(1.0), crowded(2.0));
    diacraft_doc::work::reset();
    let answer = diff::compare(&newer, &older, ("new", "old"), &Request::default());
    let reads = diacraft_doc::work::list_reads();
    assert_eq!(answer.total, usize::try_from(SHAPES).unwrap(), "each shape moved: {:?}", answer.notes);
    let linear = 100 * u64::from(SHAPES + STYLES + MASTERS);
    assert!(
        reads <= linear,
        "comparing {SHAPES} shapes against {STYLES} styles and {MASTERS} masters read {reads} list elements, more than {linear}"
    );
}
