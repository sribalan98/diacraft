use diacraft_doc::Document;

use super::super::super::current;
use super::super::super::hostile::plain;
use super::super::super::scope::read_alignment;
use super::super::tests::joined;
use super::Placing;
use super::autoalign;

/// Places the shapes of the page, lined up and then spaced → the most boxes either looked at. Every place is checked to be a number.
fn looks(doc: &Document, n: usize) -> usize {
    let read = read_alignment(doc, 1, None).unwrap();
    assert_eq!(read.scope.nodes.len(), n);
    let layout = current(doc, 1).unwrap();
    [false, true]
        .into_iter()
        .map(|spaced| {
            let mut placing = Placing::new(doc, 1, &read, &layout, layout.avenue, spaced).unwrap();
            assert_eq!(placing.steps.len(), n, "each shape is placed once");
            let places = placing.places();
            assert!(places.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
            placing.spots.looks
        })
        .max()
        .unwrap_or(0)
}

#[test]
fn a_chain_a_star_and_a_loop_with_branches_of_ten_thousand_shapes_cost_a_few_looks_a_shape() {
    let n = 10_000_u32;
    let off = |id: u32| f64::from(id % 7) / 10.0;
    // A chain in a long row, every shape a little off the one before it.
    let chain = joined((1..=n).map(|id| plain(id, f64::from(id) * 1.5, 5.0 + off(id))).collect(), (1..n).map(|k| (k, k + 1)));
    let looked = looks(&chain, 10_000);
    assert!(looked <= 60 * 10_000, "a chain: {looked} looks");
    // A star: one shape leads to all the others, in rows round it.
    let star = joined((1..=n).map(|id| plain(id, f64::from(id % 100) * 1.5, f64::from(id / 100) * 1.5)).collect(), (2..=n).map(|k| (1, k)));
    let looked = looks(&star, 10_000);
    assert!(looked <= 60 * 10_000, "a star: {looked} looks");
    // A loop of 5,000 with a shape hanging from each of its shapes.
    let half = n / 2;
    let ring = (1..=half).map(|id| plain(id, f64::from(id) * 1.5, 5.0 + off(id)));
    let leaves = (1..=half).map(|id| plain(half + id, f64::from(id) * 1.5 + off(id), 2.0));
    let pairs = (1..half).map(|k| (k, k + 1)).chain([(half, 1)]).chain((1..=half).map(|k| (k, half + k)));
    let looked = looks(&joined(ring.chain(leaves).collect(), pairs), 10_000);
    assert!(looked <= 60 * 10_000, "a loop with branches: {looked} looks");
}

#[test]
fn the_work_of_aligning_a_page_is_a_few_walks_of_it_and_no_search_for_a_shape() {
    let n = 2_000_u32;
    let mut doc = joined((1..=n).map(|id| plain(id, f64::from(id) * 1.5, 5.0 + f64::from(id % 3) / 10.0)).collect(), (1..n).map(|k| (k, k + 1)));
    let total = doc.page(1).unwrap().shapes.len();
    crate::tally::draw::reset();
    crate::tally::draw::reset();
    let done = autoalign(&mut doc, 1, None).unwrap();
    // The first stays; of the others one in three is level with it already.
    assert_eq!((done.shapes, done.moved, done.changed), (2_000, 1_333, true));
    let walked = crate::tally::draw::nodes_walked();
    assert!(walked <= 12 * total, "{walked} nodes walked for a page of {total} shapes");
    assert!(crate::tally::draw::finds() <= 8, "searches from the top of the page: {}", crate::tally::draw::finds());
}

#[test]
fn a_selection_is_aligned_on_a_page_of_more_connectors_than_one_step_routes() {
    // Three shapes in a chain, and two others with 10,001 connectors between them: only the connectors of the chain are routed again.
    let shapes = vec![plain(1, 1.0, 1.0), plain(2, 3.0, 1.2), plain(3, 5.0, 1.0), plain(4, 1.0, 9.0), plain(5, 5.0, 9.0)];
    let mut doc = joined(shapes, [(1, 2), (2, 3)].into_iter().chain((0..10_001).map(|_| (4, 5))));
    let done = autoalign(&mut doc, 1, Some(&[2])).unwrap();
    assert_eq!((done.shapes, done.moved), (3, 2), "the second is aligned and the third goes along");
    assert!(autoalign(&mut doc, 1, None).unwrap_err().message.contains("more than 10000 connectors"));
}
