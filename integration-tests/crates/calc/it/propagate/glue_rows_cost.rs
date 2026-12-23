//! What the comparison of a page before and after an edit costs when the edit took out many `Connect` rows, counted in elements read out of the shared lists and never timed.

use std::sync::Arc;

use diacraft_calc::changes_between;
use diacraft_doc::{Connect, Connects, Document, work};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// `n` boxes, and after them the connectors `n + 1` to `n + wires`, each with its begin glued to the box of its number.
fn wired(n: u32, wires: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=n {
        page = page.shape(ShapeBuilder::new(id).cell("PinX", "1").cell("Width", "2"));
    }
    for id in n + 1..=n + wires {
        page = page.shape(ShapeBuilder::new(id).cell("BeginX", "1").cell("EndX", "2"));
    }
    let mut doc = DocBuilder::new().page(1, page).build();
    let rows: Vec<Connect> = (1..=wires)
        .map(|k| Connect { from_sheet: n + k, from_cell: Some("BeginX".into()), to_sheet: k, to_cell: Some("PinX".into()), ..Connect::default() })
        .collect();
    Arc::make_mut(doc.pages.get_mut(0).expect("a page")).connects = Connects::from_vec(rows);
    doc
}

/// The connectors whose rows went are looked for on the page together: 300 connectors deleted from a page of 600 shapes read each shape that is left a few times, and not once for each connector.
#[test]
fn a_page_that_lost_many_connectors_is_compared_in_a_few_passes_over_its_shapes() {
    let (before, after) = (wired(300, 300), wired(300, 0));
    work::reset();
    let changes = changes_between(&before, &after, 1);
    let read = work::list_reads();
    assert_eq!(changes.removed.len(), 300, "the connectors that went are listed");
    assert!(read <= 12_000, "the comparison of 600 shapes with 300 read {read} elements out of the lists");
}
