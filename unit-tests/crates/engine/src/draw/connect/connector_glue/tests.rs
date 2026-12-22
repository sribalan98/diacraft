use diacraft_doc::{Connect, Connects, Shape, ShapeList, Sheet};

use super::*;

fn follow(edges: &[(u32, u32)]) -> Follow {
    let (mut on, mut from): (HashMap<u32, Vec<u32>>, HashMap<u32, Vec<u32>>) = (HashMap::new(), HashMap::new());
    for (connector, target) in edges {
        on.entry(*target).or_default().push(*connector);
        from.entry(*connector).or_default().push(*target);
    }
    Follow { on, from, changed: BTreeSet::new(), done: HashSet::new(), affected: HashSet::new(), routed_ends: HashMap::new() }
}

fn to_route(ids: &[u32]) -> Vec<ToRoute> {
    ids.iter().map(|id| ToRoute { id: *id, check: false, was: None }).collect()
}

fn ids(list: &[ToRoute]) -> Vec<u32> {
    list.iter().map(|next| next.id).collect()
}

#[test]
fn a_connector_waits_for_the_connector_it_is_glued_to_and_a_ring_goes_together() {
    // 3 is glued to 2, which is glued to 1.
    let chain = follow(&[(3, 2), (2, 1)]);
    let (ready, later) = chain.split(to_route(&[1, 2, 3]));
    assert_eq!((ids(&ready), ids(&later)), (vec![1], vec![2, 3]));
    let (ready, later) = chain.split(to_route(&[2, 3]));
    assert_eq!((ids(&ready), ids(&later)), (vec![2], vec![3]), "1 is not pending: 2 does not wait");
    // 1 and 2 are glued to each other: neither could go first, so both go.
    let ring = follow(&[(1, 2), (2, 1)]);
    let (ready, later) = ring.split(to_route(&[1, 2]));
    assert_eq!((ids(&ready), ids(&later)), (vec![1, 2], Vec::<u32>::new()));
    // A connector glued to a box has nothing to wait for.
    let plain = follow(&[(5, 9)]);
    let (ready, later) = plain.split(to_route(&[5]));
    assert_eq!((ids(&ready), ids(&later)), (vec![5], Vec::<u32>::new()));
}

#[test]
fn the_followers_of_a_target_are_the_connectors_not_done_that_have_an_end_on_it() {
    let mut chain = follow(&[(3, 2), (2, 1), (4, 1)]);
    let targets: BTreeSet<u32> = [1].into_iter().collect();
    let none = BTreeSet::new();
    assert_eq!(chain.followers_of(&targets, &none).into_iter().collect::<Vec<_>>(), vec![2, 4]);
    chain.done.insert(4);
    assert_eq!(chain.followers_of(&targets, &none).into_iter().collect::<Vec<_>>(), vec![2]);
    // A follower routed already is routed again when the rows of the shape it is on were written after.
    assert_eq!(chain.followers_of(&targets, &targets).into_iter().collect::<Vec<_>>(), vec![2, 4]);
    assert!(chain.followers_of(&BTreeSet::new(), &none).is_empty());
}

/// Line `id`, its ends held half way along the line `on` by the formulas that line glue writes, or free.
fn chained_line(id: u32, on: Option<u32>) -> Shape {
    let mut shape = Shape::new(id);
    let mut sheet = Sheet::default();
    for (name, axis) in [("BeginX", "X"), ("BeginY", "Y"), ("EndX", "X"), ("EndY", "Y")] {
        let cell = match on {
            Some(t) => {
                Cell::with_formula(&format!("Sheet.{t}!Begin{axis}+(Sheet.{t}!End{axis}-Sheet.{t}!Begin{axis})*0.5"), Some(Value::from_text("0")))
            }
            None => Cell::constant(Value::from_text("0")),
        };
        sheet.cells.insert(CellName::new(name), cell.with_unit("IN"));
    }
    shape.sheet = Arc::new(sheet);
    shape
}

fn page_of(shapes: Vec<Shape>, rows: Vec<Connect>) -> Document {
    let mut doc = Document::new_blank();
    let page = crate::draw::page_mut(&mut doc, 1).unwrap();
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    page.connects = Connects::from_vec(rows);
    doc
}

/// A page of `n` lines in a scrambled order, so that no run of the list holds a run of `ID`s: line `k` hangs on line `k - 1`, by the formulas of line glue or by a `Connect` row.
fn chain_of(n: u32, by_rows: bool) -> Document {
    let shapes = (0..n)
        .map(|i| {
            let id = u32::try_from(u64::from(i) * 7_919 % u64::from(n)).unwrap() + 1;
            chained_line(id, (!by_rows && id > 1).then(|| id - 1))
        })
        .collect();
    let rows = (2..=n)
        .filter(|_| by_rows)
        .map(|id| Connect { from_sheet: id, from_cell: Some(Arc::from("BeginX")), to_sheet: id - 1, ..Connect::default() })
        .collect();
    page_of(shapes, rows)
}

/// What the walk from line `target` to `connector` answers, how many times it looks for a shape from the top of the page, and how many shapes and list elements it reads.
fn walk_cost(doc: &Document, target: u32, connector: u32) -> (bool, usize, u64) {
    crate::tally::draw::reset();
    diacraft_doc::work::reset();
    let found = hangs_on(doc, 1, target, connector);
    (found, crate::tally::draw::finds(), diacraft_doc::work::finds_visited() + diacraft_doc::work::list_reads())
}

#[test]
fn the_walk_of_a_chain_of_lines_reads_each_shape_a_bounded_number_of_times_whatever_the_length_of_the_chain() {
    for by_rows in [false, true] {
        let mut costs = Vec::new();
        for n in [500_u32, 2_000] {
            let doc = chain_of(n, by_rows);
            let (found, finds, cost) = walk_cost(&doc, n, 1);
            assert!(found, "line {n} hangs on line 1 through the whole chain (by rows: {by_rows})");
            assert!(finds <= 1, "{n} lines (by rows: {by_rows}): {finds} searches from the top of the page");
            let (found, finds, miss) = walk_cost(&doc, n, n + 1);
            assert!(!found, "no line hangs on a shape that is not there");
            assert!(finds <= 1, "{n} lines (by rows: {by_rows}): {finds} searches from the top of the page");
            costs.push(cost.max(miss));
        }
        let (small, large) = (costs[0], costs[1]);
        assert!(small >= 500, "the counts read {small} for 500 lines: nothing was counted");
        assert!(large <= small * 5, "4 times the lines read {large} against {small} (by rows: {by_rows}): more than linear");
    }
}

#[test]
fn a_line_held_on_a_line_in_a_group_is_followed_through_it() {
    // 3 is held on 2, which stands in group 9 and is held on 1.
    let mut group = Shape::new(9);
    group.children = ShapeList::from_vec(vec![Arc::new(chained_line(2, Some(1)))]);
    let doc = page_of(vec![chained_line(1, None), group, chained_line(3, Some(2))], Vec::new());
    assert!(hangs_on(&doc, 1, 3, 1));
    assert!(hangs_on(&doc, 1, 2, 1));
    assert!(!hangs_on(&doc, 1, 1, 3));
    assert!(!hangs_on(&doc, 1, 3, 9), "a group holds no end of a line that is in it");
}
