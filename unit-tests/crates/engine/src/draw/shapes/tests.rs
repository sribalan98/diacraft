use diacraft_doc::{CellName, Connect, Connects, Sheet};

use super::*;

/// A page holding a box (`ID` 1) and `n` connectors (`ID` 2 up) glued at their begin to it, each by a `Connect` row, with plain ends.
fn document_with_connectors_glued_to_a_box(n: u32) -> Document {
    let number = |text: &str| Cell::constant(Value::from_text(text));
    let mut doc = Document::new_blank();
    let mut shapes: Vec<Arc<Shape>> = vec![Arc::new(Shape::new(1))];
    let mut connects: Vec<Connect> = Vec::with_capacity(n as usize);
    for i in 0..n {
        let mut sheet = Sheet::default();
        for (name, value) in [("BeginX", "1"), ("BeginY", "2"), ("EndX", "3"), ("EndY", "4")] {
            sheet.cells.insert(CellName::new(name), number(value));
        }
        let mut shape = Shape::new(i + 2);
        shape.sheet = Arc::new(sheet);
        shapes.push(Arc::new(shape));
        connects.push(Connect {
            from_sheet: i + 2,
            from_cell: Some(Arc::from("BeginX")),
            from_part: Some(9),
            to_sheet: 1,
            to_cell: Some(Arc::from("PinX")),
            to_part: Some(3),
            ..Connect::default()
        });
    }
    if let Some(page) = page_mut(&mut doc, 1) {
        page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
        page.connects = Connects::from_vec(connects);
    }
    doc
}

#[test]
fn the_connectors_glued_to_a_shape_that_goes_are_found_in_one_walk_of_the_page_and_not_one_search_each() {
    // 100,000 connectors glued to one shape: a search from the top of the page for each row is about 5e9 visits, which takes tens of seconds.
    let n = 100_000_u32;
    let mut doc = document_with_connectors_glued_to_a_box(n);
    crate::tally::draw::reset();
    let gone: BTreeSet<u32> = [1].into_iter().collect();
    let ids = unglue_connectors(&mut doc, 1, &gone).unwrap();
    assert_eq!(crate::tally::draw::finds(), 0, "no connector was looked for by itself");
    assert_eq!(ids.len(), n as usize);
    // Each begin is the constant of the value it held, with the unit a plain point has.
    let at = doc.find_shape(diacraft_doc::Owner::Page(1), 50_000).unwrap();
    let shape = doc.shape(&at).unwrap();
    let begin = shape.sheet.cell("BeginX").unwrap();
    assert_eq!((begin.formula.text(), begin.value.as_ref().map(|v| v.text()), begin.unit.as_deref()), (None, Some("1"), Some("IN")));
}

/// How many shapes the walks of the page have visited since [`reset_walks`].
fn walked() -> usize {
    crate::tally::draw::nodes_walked()
}

fn reset_walks() {
    crate::tally::draw::reset();
}

#[test]
fn a_page_with_no_row_that_glues_a_shape_that_stays_costs_no_walk() {
    // The box alone, and a box whose connectors are among the shapes that go.
    let doc = document_with_connectors_glued_to_a_box(0);
    reset_walks();
    assert!(glued_connectors(&doc, 1, &[1]).unwrap().is_empty());
    assert_eq!(walked(), 0);
    let doc = document_with_connectors_glued_to_a_box(3);
    reset_walks();
    assert!(glued_connectors(&doc, 1, &[1, 2, 3, 4]).unwrap().is_empty(), "the connectors named go as named, not along");
    assert_eq!(walked(), 0, "every row begins at a shape that goes");
    assert!(glued_connectors(&doc, 7, &[1]).unwrap().is_empty(), "a page that is not there has none");
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_CONNECTORS_ALONG is the engine's connector cap of 4,096, below u32")]
fn the_connectors_glued_to_a_shape_are_found_in_a_few_walks_of_the_page_and_not_one_search_each() {
    // 4,000 connectors glued to one shape: a search of the page for each would be 8e6 visits; the walks are three at most (what is inside the shapes named, the connectors; the walk
    // that finds the shapes named stops at the first).
    let n = MAX_CONNECTORS_ALONG as u32 - 96;
    let doc = document_with_connectors_glued_to_a_box(n);
    crate::tally::draw::reset();
    reset_walks();
    let along = glued_connectors(&doc, 1, &[1]).unwrap();
    assert_eq!(along, (2..n + 2).collect::<Vec<u32>>(), "in ascending order");
    assert_eq!(crate::tally::draw::finds(), 0, "no connector was looked for by itself");
    assert!(walked() <= 3 * (n as usize + 1), "{} shapes walked on a page of {}", walked(), n + 1);
}

#[test]
#[expect(clippy::cast_possible_truncation, reason = "MAX_CONNECTORS_ALONG is the engine's connector cap of 4,096, below u32")]
fn more_connectors_than_a_delete_takes_are_refused_in_words() {
    let n = MAX_CONNECTORS_ALONG as u32;
    let doc = document_with_connectors_glued_to_a_box(n);
    assert_eq!(glued_connectors(&doc, 1, &[1]).unwrap().len(), MAX_CONNECTORS_ALONG, "the most that go");
    let doc = document_with_connectors_glued_to_a_box(n + 1);
    let words = glued_connectors(&doc, 1, &[1]).unwrap_err().message;
    assert!(words.contains("4097 connectors") && words.contains("4096") && words.contains("connectors: false"), "{words}");
}

#[test]
fn a_row_that_names_a_connector_the_page_does_not_hold_is_passed_over() {
    let mut doc = document_with_connectors_glued_to_a_box(2);
    if let Some(page) = page_mut(&mut doc, 1) {
        let mut rows: Vec<Connect> = page.connects.iter().cloned().collect();
        // Connector 99 is nowhere; connector 3 is named by two rows (a begin and an end), and shape 1 twice among the shapes asked about.
        rows.push(Connect { from_sheet: 99, from_cell: Some(Arc::from("EndX")), to_sheet: 1, ..Connect::default() });
        rows.push(Connect { from_sheet: 3, from_cell: Some(Arc::from("EndX")), to_sheet: 1, ..Connect::default() });
        page.connects = Connects::from_vec(rows);
    }
    assert_eq!(glued_connectors(&doc, 1, &[1, 1]).unwrap(), [2, 3]);
}

#[test]
fn a_connector_glued_to_a_shape_inside_a_group_goes_with_the_group() {
    let mut doc = document_with_connectors_glued_to_a_box(1);
    // Shape 1 becomes the member of a group, shape 50.
    if let Some(page) = page_mut(&mut doc, 1) {
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        let member = shapes.remove(0);
        let mut group = Shape::new(50);
        group.children = ShapeList::from_vec(vec![member]);
        shapes.insert(0, Arc::new(group));
        page.shapes = ShapeList::from_vec(shapes);
    }
    assert_eq!(glued_connectors(&doc, 1, &[50]).unwrap(), [2], "the connector is glued to a member of the group");
    assert_eq!(glued_connectors(&doc, 1, &[1]).unwrap(), [2], "and to the member itself");
    assert!(glued_connectors(&doc, 1, &[2]).unwrap().is_empty());
}

#[test]
fn a_row_names_the_first_shape_of_its_id_so_a_twin_in_the_group_that_goes_takes_a_connector_only_when_it_is_first() {
    // A file may hold two shapes of one `ID`; the row finds the first in document order (as `delete_shapes` reads it).
    for (group_first, along) in [(false, Vec::<u32>::new()), (true, vec![2])] {
        let mut doc = document_with_connectors_glued_to_a_box(1);
        if let Some(page) = page_mut(&mut doc, 1) {
            let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
            let mut group = Shape::new(50);
            group.children = ShapeList::from_vec(vec![Arc::new(Shape::new(1))]);
            if group_first {
                shapes.insert(0, Arc::new(group));
            } else {
                shapes.push(Arc::new(group));
            }
            page.shapes = ShapeList::from_vec(shapes);
        }
        assert_eq!(glued_connectors(&doc, 1, &[50]).unwrap(), along, "the group first: {group_first}");
    }
}

#[test]
fn a_connect_row_that_names_no_end_cell_leaves_its_connector_alone() {
    let mut doc = document_with_connectors_glued_to_a_box(3);
    if let Some(page) = page_mut(&mut doc, 1) {
        let rows: Vec<Connect> = page.connects.iter().cloned().map(|c| Connect { from_cell: Some(Arc::from("PinX")), ..c }).collect();
        page.connects = Connects::from_vec(rows);
    }
    let before = doc.clone();
    let gone: BTreeSet<u32> = [1].into_iter().collect();
    assert!(unglue_connectors(&mut doc, 1, &gone).unwrap().is_empty());
    assert_eq!(doc, before);
}

#[test]
fn deleting_every_other_shape_of_a_page_leaves_the_rest_in_order() {
    let mut doc = Document::new_blank();
    let shapes: Vec<Arc<Shape>> = (1..=1_000).map(|id| Arc::new(Shape::new(id))).collect();
    if let Some(page) = page_mut(&mut doc, 1) {
        page.shapes = ShapeList::from_vec(shapes);
    }
    let ids: Vec<u32> = (2..=1_000).step_by(2).collect();
    delete_shapes(&mut doc, 1, &ids).unwrap();
    let left: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(left, (1..=1_000).step_by(2).collect::<Vec<u32>>());
}

#[test]
fn deleting_a_group_and_a_member_of_it_takes_out_both_and_the_groups_other_members() {
    let mut doc = Document::new_blank();
    let mut group = Shape::new(1);
    group.children = ShapeList::from_vec(vec![Arc::new(Shape::new(2)), Arc::new(Shape::new(3))]);
    if let Some(page) = page_mut(&mut doc, 1) {
        page.shapes = ShapeList::from_vec(vec![Arc::new(Shape::new(10)), Arc::new(group), Arc::new(Shape::new(11))]);
    }
    delete_shapes(&mut doc, 1, &[1, 2]).unwrap();
    let left: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(left, [10, 11]);
}

/// Deletes every shape of a page of 100,000 plain shapes: `cargo nextest run -p diacraft-engine --run-ignored only -E 'test(deleting_a_page_of_plain_shapes_is_timed)' --no-capture`.
#[test]
#[ignore = "timing, run by hand"]
fn deleting_a_page_of_plain_shapes_is_timed() {
    let n = 100_000_u32;
    let mut doc = Document::new_blank();
    let shapes: Vec<Arc<Shape>> = (1..=n).map(|id| Arc::new(Shape::new(id))).collect();
    if let Some(page) = page_mut(&mut doc, 1) {
        page.shapes = ShapeList::from_vec(shapes);
    }
    let ids: Vec<u32> = (1..=n).collect();
    let started = std::time::Instant::now();
    delete_shapes(&mut doc, 1, &ids).unwrap();
    let spent = started.elapsed();
    assert!(doc.page(1).unwrap().shapes.is_empty());
    eprintln!("TIMING delete {n} shapes: {:.3} ms", spent.as_secs_f64() * 1e3);
}
