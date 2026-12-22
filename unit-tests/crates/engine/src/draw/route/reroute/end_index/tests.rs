use super::*;

/// The glue of the connectors to test is read in **one pass over the page's `Connect` rows**, whatever their number (a routing reads each end by a pass
/// of its own), the first row on either cell of an end is the one that counts, as for the routing, and the shapes the rows name are found in one walk of the page.
#[test]
fn the_glue_of_the_connectors_tested_is_one_pass_over_the_connect_rows_and_one_walk_of_the_page() {
    use std::sync::Arc;

    use diacraft_doc::{Connect, Connects};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

    let wires = 500_u32;
    let mut page = PageBuilder::new();
    for id in 1..=wires {
        page = page
            .shape(ShapeBuilder::new(id).cell_u("BeginX", "0", "IN").cell_u("BeginY", "0", "IN").cell_u("EndX", "1", "IN").cell_u("EndY", "1", "IN"));
    }
    let mut doc = DocBuilder::new().page(1, page.shape(ShapeBuilder::new(9_001)).shape(ShapeBuilder::new(9_002))).build();
    let glue = |from: u32, cell: &str, to: u32, part: u32| Connect {
        from_sheet: from,
        from_cell: Some(Arc::from(cell)),
        to_sheet: to,
        to_part: Some(part),
        ..Connect::default()
    };
    let mut rows = Vec::new();
    for id in 1..=wires {
        rows.push(glue(id, "BeginX", 9_001, 100));
        // A second row on the same end: the first one counts.
        rows.push(glue(id, "BeginY", 9_002, 101));
        rows.push(glue(id, "EndY", 9_002, 3));
    }
    crate::draw::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    let tested: HashSet<u32> = (1..=wires / 2).collect();
    crate::tally::draw::reset();
    let mut located = Located::default();
    let crossings = EndIndex::new(&doc, 1, &tested, &mut located).unwrap();
    assert_eq!(crate::tally::draw::route_connect_rows_read(), 3 * wires as usize, "one pass over the rows");
    assert_eq!(crate::tally::draw::nodes_walked(), wires as usize + 2, "one walk of the page");
    assert_eq!(crossings.ends.len(), tested.len());
    for id in &tested {
        let [begin, end] = crossings.ends.get(id).copied().unwrap();
        assert_eq!(begin.map(|g| (g.to, g.part)), Some((9_001, Some(100))), "connector {id}");
        assert_eq!(end.map(|g| (g.to, g.part)), Some((9_002, Some(3))), "connector {id}");
    }
    assert!(located.get(&9_001).is_some() && located.get(&9_002).is_some());
    // Nothing to test: no pass at all.
    crate::tally::draw::reset();
    let none = EndIndex::new(&doc, 1, &HashSet::new(), &mut Located::default()).unwrap();
    assert!(none.ends.is_empty());
    assert_eq!(crate::tally::draw::route_connect_rows_read(), 0);
}
