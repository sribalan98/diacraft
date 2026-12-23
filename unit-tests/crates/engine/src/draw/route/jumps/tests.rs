use super::*;

fn part(id: u32, stack: usize, points: &[P], pose: Pose) -> Part {
    Part {
        id,
        at: ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(stack).unwrap()] },
        stack,
        pose,
        points: points.to_vec(),
        bbox: extent(points),
        code: 0,
        style: 0,
        dir: (0, 0),
        follow_width: false,
    }
}

fn unturned() -> Pose {
    Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false }
}

fn settings() -> Settings {
    Settings { code: 1, style: 0, factor: (0.5, 0.5), spacing: (0.2, 0.2), dir: (0, 0) }
}

/// A route row of the type `kind`.
fn row(kind: &str) -> Arc<Row> {
    Arc::new(Row { row_type: Some(Arc::from(kind)), ..Row::default() })
}

/// A connector that no command routed is rewritten by a rebuild only when a hop is made or taken away, and the test is what it has and
/// what it would be given: a path of a start and straight legs, and rows of a `MoveTo` and `LineTo` rows.
#[test]
fn a_route_has_a_hop_when_it_is_not_a_start_and_straight_legs_and_its_rows_when_they_are_not_a_move_and_lines() {
    let line = |p: P| Seg::Line(p);
    assert!(is_plain(&[Seg::Move((0.0, 0.0)), line((1.0, 0.0)), line((1.0, 1.0))]));
    assert!(is_plain(&[Seg::Move((0.0, 0.0))]));
    assert!(!is_plain(&[]), "a path of no start is not one");
    assert!(!is_plain(&[line((0.0, 0.0)), line((1.0, 0.0))]), "a path that starts with a leg");
    assert!(!is_plain(&[Seg::Move((0.0, 0.0)), line((1.0, 0.0)), Seg::Arc { to: (2.0, 0.0), bow: 0.1 }, line((3.0, 0.0))]), "an arc is a hop");
    assert!(!is_plain(&[Seg::Move((0.0, 0.0)), line((1.0, 0.0)), Seg::Move((2.0, 0.0)), line((3.0, 0.0))]), "a gap is a hop, and a second start");
    assert!(!is_plain(&[Seg::Move((0.0, 0.0)), Seg::Poly { to: (2.0, 0.0), via: vec![(1.0, 0.5)] }]));
    assert!(rows_are_plain(&[row("MoveTo"), row("LineTo"), row("LineTo")]));
    assert!(rows_are_plain(&[row("MoveTo")]));
    assert!(!rows_are_plain(&[]));
    assert!(!rows_are_plain(&[row("LineTo"), row("LineTo")]), "no `MoveTo` first");
    assert!(!rows_are_plain(&[row("MoveTo"), row("LineTo"), row("ArcTo"), row("LineTo")]), "an arc is a hop");
    assert!(!rows_are_plain(&[row("MoveTo"), row("MoveTo"), row("LineTo")]), "a gap");
    assert!(!rows_are_plain(&[row("MoveTo"), row("PolylineTo")]));
    assert!(!rows_are_plain(&[Arc::new(Row::default()), row("LineTo")]), "a row with no type");
}

/// The rows a rebuild looks at before it keeps a connector's rows are counted from the route section (`Geometry` of `ix` 0), and not from another
/// section of the shape, and a shape that is not there or has no route holds none.
#[test]
fn the_rows_of_a_connector_s_route_are_counted_from_its_route_section_and_no_other() {
    let document = |sections: &[(&str, Option<u32>, usize)]| {
        let mut shape = diacraft_doc::Shape::new(7);
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, ix, rows) in sections {
            let mut section = diacraft_doc::Section::new(name, *ix);
            for _ in 0..*rows {
                section.rows.push(Arc::new(Row::default()));
            }
            sheet.sections.push(Arc::new(section));
        }
        let mut page = diacraft_doc::Page::new(1, "P");
        page.shapes = diacraft_doc::ShapeList::from_vec(vec![Arc::new(shape)]);
        let mut doc = Document::empty();
        doc.pages.push(Arc::new(page));
        doc
    };
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    assert_eq!(route_row_count(&document(&[("Geometry", Some(0), 5)]), &at), 5);
    assert_eq!(route_row_count(&document(&[("Geometry", Some(1), 3), ("Geometry", Some(0), 5)]), &at), 5, "the route is the section of index 0");
    assert_eq!(route_row_count(&document(&[("User", Some(0), 4), ("Geometry", Some(0), 2)]), &at), 2, "and a section of that name");
    assert_eq!(route_row_count(&document(&[("Geometry", Some(1), 3), ("User", Some(0), 4)]), &at), 0, "a shape with no route holds no row of one");
    assert_eq!(route_row_count(&document(&[]), &at), 0);
    let elsewhere = ShapeRef { owner: Owner::Page(1), path: vec![3] };
    assert_eq!(route_row_count(&document(&[("Geometry", Some(0), 5)]), &elsewhere), 0, "a shape that is not there");
}

/// A neighbour a rebuild reached, with no hop to make or take away, is looked at before it is kept, and the look is charged to the budget a
/// row at a time. Two connectors, the level `A` routed and the upright `B` it crosses, which `A`'s jump keeps plain: `B` with points on its leg (dropped when
/// the route is read) costs the pairs of legs of `B` without them and one more for each row, and `B` is as it was.
#[test]
fn the_look_at_the_rows_of_a_neighbour_kept_as_it_is_is_charged_a_step_a_row() {
    use crate::draw::connectors::{End, attach_connector, write_route};
    let run = |extra: u32| -> (u64, Document) {
        let mut doc = Document::new_blank();
        let a = attach_connector(&mut doc, 1, &End::Point { x: 1.0, y: 2.0 }, &End::Point { x: 5.0, y: 2.0 }).unwrap().id;
        attach_connector(&mut doc, 1, &End::Point { x: 3.0, y: 1.0 }, &End::Point { x: 3.0, y: 3.0 }).unwrap();
        let routes: [Vec<P>; 2] = [
            vec![(1.0, 2.0), (5.0, 2.0)],
            std::iter::once((3.0, 1.0)).chain((1..=extra).map(|k| (3.0, 1.0 + 0.02 * f64::from(k)))).chain([(3.0, 3.0)]).collect(),
        ];
        for (stack, route) in routes.iter().enumerate() {
            let at = ShapeRef { owner: Owner::Page(1), path: vec![u32::try_from(stack).unwrap()] };
            let pose = Reader::new(&doc).pose(&SheetRef::Shape(at));
            write_route(&mut doc, 1, &[u32::try_from(stack).unwrap()], rows::rows(&local(&rows::polyline(route), &pose), false), &None).unwrap();
        }
        let before = doc.clone();
        crate::tally::draw::reset();
        refresh(&mut doc, &before, 1, &[a], false).unwrap();
        let neighbour = ShapeRef { owner: Owner::Page(1), path: vec![1] };
        assert_eq!(doc.shape(&neighbour), before.shape(&neighbour), "{extra} points on the leg: the neighbour is as it was");
        assert_eq!(route_row_count(&doc, &neighbour), 2 + usize::try_from(extra).unwrap(), "{extra} points on the leg: and holds the rows it held");
        (crate::tally::draw::pairs_tested(), doc)
    };
    let (none, _) = run(0);
    assert!(none > 0, "the rebuild tested the crossing of the two");
    for extra in [1, 7, 40] {
        let (pairs, _) = run(extra);
        assert_eq!(pairs, none + u64::from(extra), "{extra} rows more: a pair of legs each, and no more");
    }
}

#[test]
fn two_legs_cross_where_each_runs_on_past_the_other_and_nowhere_else() {
    let level = ((0.0, 0.0), (4.0, 0.0));
    assert_eq!(crossing(level, ((2.0, -1.0), (2.0, 1.0))).map(|c| c.0), Some((2.0, 0.0)));
    let (_, t, u) = crossing(level, ((1.0, 1.0), (3.0, -1.0))).unwrap();
    assert!((t - 0.5).abs() < 1e-12 && (u - 0.5).abs() < 1e-12);
    assert_eq!(crossing(level, ((2.0, 0.0), (2.0, 1.0))), None, "a T: the other leg ends on this one");
    assert_eq!(crossing(level, ((0.0, -1.0), (0.0, 1.0))), None, "at an end of this leg");
    assert_eq!(crossing(level, ((0.0, 1.0), (4.0, 1.0))), None, "parallel");
    assert_eq!(crossing(level, ((1.0, 0.0), (3.0, 0.0))), None, "on top of it");
    assert_eq!(crossing(level, ((5.0, -1.0), (5.0, 1.0))), None, "past the end");
    assert_eq!(crossing(level, ((2.0, 0.0), (2.0, 0.0))), None, "a leg of no length");
}

#[test]
fn the_page_gives_the_jump_by_its_code_to_the_flatter_the_steeper_the_upper_or_the_lower() {
    let (flat, steep) = (((0.0, 0.0), (4.0, 0.5)), ((2.0, -2.0), (2.5, 2.0)));
    assert_eq!(page_choice(1, flat, steep, Side::Second), Some(Side::First));
    assert_eq!(page_choice(1, steep, flat, Side::First), Some(Side::Second));
    assert_eq!(page_choice(2, flat, steep, Side::First), Some(Side::Second));
    assert_eq!(page_choice(3, flat, steep, Side::Second), Some(Side::Second), "3 stands in the order");
    assert_eq!(page_choice(4, flat, steep, Side::First), Some(Side::First));
    assert_eq!(page_choice(5, flat, steep, Side::First), Some(Side::Second));
    for none in [0, 6, 7, 99] {
        assert_eq!(page_choice(none, flat, steep, Side::First), None, "code {none}");
    }
    // Equally steep: the upper.
    let (a, b) = (((0.0, 0.0), (2.0, 2.0)), ((0.0, 2.0), (2.0, 0.0)));
    assert_eq!(page_choice(1, a, b, Side::First), Some(Side::First));
    assert_eq!(page_choice(1, a, b, Side::Second), Some(Side::Second));
}

#[test]
fn a_connectors_own_code_overrides_the_page_as_the_specification_has_it() {
    use Side::{First, Second};
    // No code of their own: the page's choice.
    assert_eq!(carrier(Some(First), 0, 0), Some(First));
    assert_eq!(carrier(None, 0, 0), None);
    // 1: never; the page's choice goes nowhere (unless the other asks for it).
    assert_eq!(carrier(Some(First), 1, 0), None);
    assert_eq!(carrier(Some(First), 1, 2), Some(Second));
    // 2: always, where the page would give it to nobody; the page's choice wins a conflict.
    assert_eq!(carrier(None, 2, 0), Some(First));
    assert_eq!(carrier(None, 0, 2), Some(Second));
    assert_eq!(carrier(Some(Second), 2, 0), Some(Second));
    // 3: never itself, and the connector it crosses jumps instead.
    assert_eq!(carrier(Some(First), 3, 0), Some(Second));
    assert_eq!(carrier(None, 0, 3), Some(First));
    // 4: neither.
    for (a, b) in [(4, 0), (0, 4), (4, 2), (2, 4), (4, 3)] {
        assert_eq!(carrier(Some(First), a, b), None, "{a} {b}");
        assert_eq!(carrier(None, a, b), None, "{a} {b}");
    }
}

#[test]
fn a_mirrored_connector_has_the_other_sign_for_the_same_side_on_the_page() {
    let level = [(0.0, 0.0), (4.0, 0.0)];
    let upright = [(2.0, -1.0), (2.0, 1.0)];
    let bow_of = |pose: Pose| {
        let me = part(1, 0, &level, pose);
        let other = part(2, 1, &upright, unturned());
        let mut work = MAX_WORK;
        let segs = path_of(&me, &[&other], &settings(), &mut work).unwrap();
        segs.iter().find_map(|s| if let Seg::Arc { bow, .. } = s { Some(*bow) } else { None }).unwrap()
    };
    let half = 0.2 * 0.5 / 2.0;
    assert!((bow_of(unturned()) + half).abs() < 1e-12, "running toward +x, up is the negative side");
    assert!((bow_of(Pose { flip_x: true, ..unturned() }) - half).abs() < 1e-12, "under one flip the same side on the page is the other sign");
    assert!((bow_of(Pose { flip_x: true, flip_y: true, ..unturned() }) + half).abs() < 1e-12, "under two flips it is the first again");
}

#[test]
fn a_crossing_with_room_is_a_jump_a_line_and_a_chord_and_one_without_is_not() {
    let level = [(0.0, 0.0), (4.0, 0.0)];
    let me = part(1, 0, &level, unturned());
    let near_end = part(2, 1, &[(0.04, -1.0), (0.04, 1.0)], unturned());
    let mid = part(3, 2, &[(2.0, -1.0), (2.0, 1.0)], unturned());
    let mut work = MAX_WORK;
    let kinds = |others: &[&Part], work: &mut u64| path_of(&me, others, &settings(), work).unwrap().len();
    assert_eq!(kinds(&[&near_end], &mut work), 2, "0.04 from the end, with half a chord of 0.05 needed: none");
    assert_eq!(kinds(&[&mid], &mut work), 4, "move, line, arc, line");
    assert_eq!(kinds(&[&near_end, &mid], &mut work), 4);
    // Two crossings closer than a chord: the first only.
    let close = part(4, 3, &[(2.05, -1.0), (2.05, 1.0)], unturned());
    assert_eq!(kinds(&[&mid, &close], &mut work), 4);
}

#[test]
fn the_work_of_a_rebuild_is_bounded_and_a_spent_budget_gives_nothing() {
    let level = [(0.0, 0.0), (4.0, 0.0)];
    let me = part(1, 0, &level, unturned());
    let zigzag: Vec<P> = (0..200).map(|i| (f64::from(i) * 0.02, if i % 2 == 0 { -1.0 } else { 1.0 })).collect();
    let other = part(2, 1, &zigzag, unturned());
    let mut work = 10;
    assert!(path_of(&me, &[&other], &settings(), &mut work).is_none(), "a budget of 10 pairs cannot test 199 legs");
    let mut enough = MAX_WORK;
    let segs = path_of(&me, &[&other], &settings(), &mut enough).unwrap();
    assert!(segs.len() >= 2);
    assert!(MAX_WORK - enough >= 199, "the pairs tested were taken from the budget");
    let mut work = 5;
    assert_eq!(crosses(&level, &zigzag, &mut work), None);
    assert!(!spend(&mut 3, 4) && spend(&mut 4, 4));
}

#[test]
fn a_rebuild_of_connectors_that_all_overlap_tests_no_more_pairs_than_its_budget_and_writes_nothing() {
    use crate::draw::connectors::{End, attach_connector, write_route};
    // 300 connectors of ours with free ends, each given a zigzag of 200 slanted legs across one box: 60,000 legs and 3.6e9 pairs of them.
    let mut doc = Document::new_blank();
    for _ in 0..300 {
        attach_connector(&mut doc, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 1.0 }).unwrap();
    }
    let zigzag: Vec<P> = (0..=200).map(|i| (f64::from(i) * 0.02, if i % 2 == 0 { 0.0 } else { 1.0 })).collect();
    for i in 0..300_u32 {
        write_route(&mut doc, 1, &[i], rows::rows(&rows::polyline(&zigzag), false), &None).unwrap();
    }
    let before = doc.clone();
    crate::tally::draw::reset();
    refresh(&mut doc, &before, 1, &[], true).unwrap();
    let pairs = crate::tally::draw::pairs_tested();
    assert!(pairs <= MAX_WORK, "{pairs} pairs of legs tested, the budget is {MAX_WORK}");
    assert!(pairs > MAX_WORK / 2, "the budget is what stopped it: {pairs}");
    assert_eq!(doc, before, "a rebuild that is given up writes nothing");
    // A page that fits the budget tests every pair its boxes meet in, and no more: two connectors of 200 legs are 200 * 200 pairs each way.
    let mut small = Document::new_blank();
    for _ in 0..2 {
        attach_connector(&mut small, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 1.0 }).unwrap();
    }
    for i in 0..2_u32 {
        write_route(&mut small, 1, &[i], rows::rows(&rows::polyline(&zigzag), false), &None).unwrap();
    }
    let before = small.clone();
    crate::tally::draw::reset();
    refresh(&mut small, &before, 1, &[], true).unwrap();
    // The two cross nothing, so each keeps its rows, and the look at them is a step a row (the 201 rows each holds) beside the pairs.
    assert_eq!(
        crate::tally::draw::pairs_tested(),
        2 * 200 * 201 + 2 * 201,
        "each of the two connectors tests the 200 legs it has against the 201 points of the other, and is looked at for its 201 rows"
    );
    assert_eq!(small, before, "and neither is written");
}

/// The routes of `n` connectors of ours with free ends, each in a band of the page of its own so that none crosses another: right angles that go round, as the router writes them.
fn bands(n: u32) -> (Document, Vec<u32>) {
    use crate::draw::connectors::{End, attach_connector};
    let mut doc = Document::new_blank();
    let mut ids = Vec::new();
    for k in 0..n {
        let x = 2.0 + f64::from(k % 8);
        let dy = [-1.0, -0.5, 0.3, 0.5, 1.0, 0.7][usize::try_from(k / 8).unwrap() % 6];
        let y = 3.0 * f64::from(k);
        ids.push(attach_connector(&mut doc, 1, &End::Point { x: 1.0, y }, &End::Point { x: 1.0 + x, y: y + dy }).unwrap().id);
    }
    (doc, ids)
}

/// The rows of the route section of connector `id`, as it holds them.
fn held(doc: &Document, id: u32) -> Vec<Arc<Row>> {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    current_rows(doc, &at).unwrap()
}

/// The value text of the cell `name` of a row.
fn text_of(row: &Row, name: &str) -> String {
    row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, c)| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

/// The row with the value of its cell `name` given as `text`, the cell as it was in all else.
fn with_text(row: &Arc<Row>, name: &str, text: &str) -> Arc<Row> {
    let mut row = Row::clone(row);
    let cell = row.cells.iter().find(|(n, _)| n.as_str() == name).map(|(_, c)| c.clone()).unwrap_or_default();
    row.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell { value: Some(diacraft_doc::Value::from_text(text)), ..cell });
    Arc::new(row)
}

/// Whether two routes hold the same numbers, cell for cell, by a comparison of the test's own: the same text, or two numbers that are equal.
fn same_numbers(a: &[Arc<Row>], b: &[Arc<Row>]) -> bool {
    let same = |x: &str, y: &str| x == y || x.parse::<f64>().ok().zip(y.parse::<f64>().ok()).is_some_and(|(p, q)| p == q);
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.cells.len() == y.cells.len() && x.cells.keys().all(|name| same(&text_of(x, name.as_str()), &text_of(y, name.as_str()))))
}

/// A route as the router wrote it is not written again by the rebuild after it for the sign of a zero. The rows of a route are in the connector's own frame, where a point on its
/// axis is a hair either side of 0 and nine places of rounding make it a `0` or a `-0`; the pass worked out the other sign than the router wrote, and wrote the route again. (A
/// route the pass works out may differ from the router's in the ninth place, which is no zero and is not looked at here.)
#[test]
fn a_route_just_written_is_not_written_again_by_the_pass_for_the_sign_of_a_zero() {
    let (mut doc, ids) = bands(48);
    let before = doc.clone();
    crate::draw::settle::settle_forced(&mut doc, &before, 1, &[], &ids, &ids).unwrap();
    for id in &ids {
        let rows = held(&doc, *id);
        assert!(rows.len() >= 2, "connector {id} was routed");
        for row in rows {
            for name in ["X", "Y"] {
                assert_ne!(text_of(&row, name), "-0", "connector {id}, a row's {name}: no `-0` is written into a cell");
            }
        }
    }
    // The routes are written now. A rebuild of every one of them, with the page as the router left it: a route it writes is not the numbers that were there.
    let router_left = doc.clone();
    refresh(&mut doc, &router_left, 1, &ids, false).unwrap();
    for id in &ids {
        let (old, new) = (held(&router_left, *id), held(&doc, *id));
        assert!(old == new || !same_numbers(&old, &new), "connector {id} was written again with the numbers it had");
    }
}

/// A page of connectors that cross nothing has no route written by the pass: the rows the router wrote have no hop to make and none to take away, and the pass keeps them as they
/// are. Working the rows out again from the points they give, which are snapped and rounded again, made them a unit in the ninth place from the router's, in a third of
/// the routes of this page, and in more at the rebuild after that.
#[test]
fn a_page_of_connectors_that_cross_nothing_has_no_route_written_by_the_pass() {
    let (mut doc, ids) = bands(48);
    let before = doc.clone();
    crate::tally::draw::reset();
    crate::draw::settle::settle_forced(&mut doc, &before, 1, &[], &ids, &ids).unwrap();
    assert_eq!(crate::tally::draw::jump_routes_written(), 0, "the pass wrote routes after the router of a page where no connector crosses another");
    // A rebuild of every one of them, with the page as the router left it, and a second.
    for round in 1..=2 {
        let left = doc.clone();
        refresh(&mut doc, &left, 1, &ids, false).unwrap();
        assert_eq!(crate::tally::draw::jump_routes_written(), 0, "rebuild {round} wrote routes of connectors that need no hop");
        assert!(doc == left, "rebuild {round} changed the page");
    }
    // The page's jump cells changed rebuilds every connector: a connector that needs no hop keeps its rows there too, so a rebuild of every one writes nothing, and nor
    // does a second (the rows the rebuild worked out from the points were not a fixed point: three more were written at the second).
    for round in 1..=2 {
        let left = doc.clone();
        refresh(&mut doc, &left, 1, &[], true).unwrap();
        assert_eq!(crate::tally::draw::jump_routes_written(), 0, "rebuild {round} of every connector wrote routes of connectors that need no hop");
        assert!(doc == left, "rebuild {round} of every connector changed the page");
    }
}

/// A route a file holds with a `-0` where the pass works out a `0` is the route it is: nothing is written, and the file's own text stays.
#[test]
fn a_route_that_holds_a_negative_zero_where_the_pass_has_a_zero_is_not_written_again() {
    use crate::draw::connectors::{End, add_connector};
    let mut doc = Document::new_blank();
    let id = add_connector(&mut doc, 1, &End::Point { x: 1.0, y: 1.0 }, &End::Point { x: 5.0, y: 3.0 }).unwrap().id;
    let mut rows = held(&doc, id);
    assert_eq!(text_of(&rows[0], "X"), "0", "the route starts at the connector's own origin");
    rows[0] = with_text(&rows[0], "X", "-0");
    write_route(&mut doc, 1, &[0], rows, &None).unwrap();
    let before = doc.clone();
    crate::tally::draw::reset();
    refresh(&mut doc, &before, 1, &[id], false).unwrap();
    assert_eq!(crate::tally::draw::jump_routes_written(), 0, "a `-0` and a `0` are one number");
    assert!(doc == before);
    assert_eq!(text_of(&held(&doc, id)[0], "X"), "-0", "the text the file has is the text it keeps");
}

/// The control of the two above: a hop whose bow is a thousandth off the one the pass works out is a number that differs, and the route is written again with the bow it has.
#[test]
fn a_route_whose_hop_differs_by_a_number_is_written_again() {
    use crate::draw::connectors::{End, add_connector};
    let mut doc = Document::new_blank();
    let level = add_connector(&mut doc, 1, &End::Point { x: 2.0, y: 4.0 }, &End::Point { x: 8.0, y: 4.0 }).unwrap().id;
    add_connector(&mut doc, 1, &End::Point { x: 5.0, y: 1.0 }, &End::Point { x: 5.0, y: 7.0 }).unwrap();
    let right = held(&doc, level);
    assert_eq!(
        right.iter().map(|r| r.row_type.as_deref().unwrap_or("")).collect::<Vec<_>>(),
        ["MoveTo", "LineTo", "ArcTo", "LineTo"],
        "the level one carries the hop"
    );
    let mut rows = right.clone();
    let bow = text_of(&rows[2], "A").parse::<f64>().unwrap();
    rows[2] = with_text(&rows[2], "A", &(bow - 0.001).to_string());
    write_route(&mut doc, 1, &[0], rows, &None).unwrap();
    let before = doc.clone();
    crate::tally::draw::reset();
    refresh(&mut doc, &before, 1, &[level], false).unwrap();
    assert_eq!(crate::tally::draw::jump_routes_written(), 1, "a number that differs is a route to write");
    assert_eq!(held(&doc, level), right, "the rows are the ones the pass works out");
}

/// The rows a connector the command routed keeps are the router's where no hop is made or taken away, and the pass still writes where one is: a hop is made for a crossing, taken away
/// when the crossing goes (the other connector routed away), and made again, each of them one route written and no other.
#[test]
fn a_routed_connector_is_written_where_a_hop_is_made_or_taken_away_and_nowhere_else() {
    use crate::draw::connectors::{End, add_connector};
    let mut doc = Document::new_blank();
    let level = add_connector(&mut doc, 1, &End::Point { x: 2.0, y: 4.0 }, &End::Point { x: 8.0, y: 4.0 }).unwrap().id;
    let upright = add_connector(&mut doc, 1, &End::Point { x: 5.0, y: 1.0 }, &End::Point { x: 5.0, y: 7.0 }).unwrap().id;
    let kinds = |doc: &Document, id: u32| held(doc, id).iter().map(|r| r.row_type.clone().unwrap_or_default().to_string()).collect::<Vec<_>>();
    assert_eq!(kinds(&doc, level), ["MoveTo", "LineTo", "ArcTo", "LineTo"], "the level one carries the hop over the upright one");
    assert_eq!(kinds(&doc, upright), ["MoveTo", "LineTo"], "and the upright one is as the router wrote it");
    // The upright connector is routed away from the level one, and the level one, which it crosses no more, is routed in the same edit: its hop goes.
    let at = doc.find_shape(Owner::Page(1), upright).unwrap();
    let pose = Reader::new(&doc).pose(&SheetRef::Shape(at.clone()));
    let before = doc.clone();
    write_route(&mut doc, 1, &at.path, rows::rows(&local(&rows::polyline(&[(5.0, 1.0), (5.0, 3.0)]), &pose), false), &None).unwrap();
    crate::tally::draw::reset();
    refresh(&mut doc, &before, 1, &[level, upright], false).unwrap();
    assert_eq!(
        crate::tally::draw::jump_routes_written(),
        1,
        "the level connector's route, which had a hop that is not needed: the upright one is as the router wrote it"
    );
    assert_eq!(kinds(&doc, level), ["MoveTo", "LineTo"], "the hop is taken away");
    // The upright one is routed back across it: the level one has the hop again, and the upright one is not written.
    let before = doc.clone();
    write_route(&mut doc, 1, &at.path, rows::rows(&local(&rows::polyline(&[(5.0, 1.0), (5.0, 7.0)]), &pose), false), &None).unwrap();
    crate::tally::draw::reset();
    refresh(&mut doc, &before, 1, &[upright], false).unwrap();
    assert_eq!(crate::tally::draw::jump_routes_written(), 1, "the level connector, a neighbour that has a hop to make");
    assert_eq!(kinds(&doc, level), ["MoveTo", "LineTo", "ArcTo", "LineTo"], "the hop is made again");
    // Nothing else to do: a rebuild of both, routed or not, writes nothing.
    let left = doc.clone();
    crate::tally::draw::reset();
    refresh(&mut doc, &left, 1, &[level, upright], false).unwrap();
    refresh(&mut doc, &left, 1, &[], true).unwrap();
    assert_eq!(crate::tally::draw::jump_routes_written(), 0);
    assert!(doc == left);
}

/// Routes are the same rows when every field is the same and the values are the same text or two numbers that are equal: `-0` and `0`, and a number spelled twice. A value that
/// is no number is the same only as the same text, and a number is never a word.
#[test]
fn two_routes_are_the_same_rows_where_their_numbers_are_equal_and_everything_else_is_the_same() {
    let route = |x: &str, y: &str| {
        let mut rows = rows::rows(&[Seg::Move((0.0, 0.0)), Seg::Line((2.0, 1.0))], false);
        let last = rows.len() - 1;
        rows[last] = with_text(&with_text(&rows[last], "X", x), "Y", y);
        rows
    };
    let base = route("2", "1");
    assert!(same_rows(&base, &base));
    assert!(same_rows(&base, &route("2", "1")));
    assert!(same_rows(&route("0", "0"), &route("-0", "-0")), "a zero and a negative zero");
    assert!(same_rows(&route("-0", "0"), &route("0", "-0")));
    assert!(same_rows(&base, &route("2.0", "1.000")), "a number spelled twice");
    assert!(same_rows(&base, &route("2e0", "10e-1")));
    assert!(!same_rows(&base, &route("2.000001", "1")), "a number that differs");
    assert!(!same_rows(&route("0", "0"), &route("1e-12", "0")), "however little");
    assert!(!same_rows(&base, &route("two", "1")), "a number and a word");
    assert!(same_rows(&route("two", "1"), &route("two", "1")), "the same word");
    assert!(!same_rows(&route("NaN", "1"), &route("nan", "1")), "two words that differ are two, and none is a number");
    assert!(same_rows(&route("NaN", "1"), &route("NaN", "1")), "the same text is the same");
    assert!(!same_rows(&base, &base[..1]), "a row fewer");
    assert!(!same_rows(&[], &base));
    assert!(same_rows(&[], &[]));
    // Everything else is as it is: the type, the key, a unit, a formula, a row's deletion, a cell more.
    let with = |change: &dyn Fn(&mut Row)| {
        let mut rows = base.clone();
        let last = rows.len() - 1;
        let mut row = Row::clone(&rows[last]);
        change(&mut row);
        rows[last] = Arc::new(row);
        rows
    };
    assert!(!same_rows(&base, &with(&|row| row.row_type = Some(Arc::from("MoveTo")))));
    assert!(!same_rows(&base, &with(&|row| row.ix = Some(7))));
    assert!(!same_rows(&base, &with(&|row| row.del = true)));
    assert!(!same_rows(&base, &with(&|row| row.name = Some(Arc::from("n")))));
    let cell = |row: &Row| row.cells.iter().find(|(n, _)| n.as_str() == "X").map(|(_, c)| c.clone()).unwrap();
    let put = |row: &mut Row, name: &str, cell: diacraft_doc::Cell| {
        row.cells.insert(diacraft_doc::CellName::new(name), cell);
    };
    assert!(!same_rows(&base, &with(&|row| put(row, "X", cell(row).with_unit("MM")))), "a unit");
    let formula = |row: &Row| diacraft_doc::Cell::with_formula("Width*1", cell(row).value.clone()).with_unit("IN");
    assert!(!same_rows(&base, &with(&|row| put(row, "X", formula(row)))), "a formula");
    let one = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1"));
    assert!(!same_rows(&base, &with(&|row| put(row, "A", one.clone()))), "a cell more");
}

#[test]
fn hostile_numbers_make_no_crossing_and_no_jump() {
    for bad in [f64::NAN, f64::INFINITY, 1.0e300, -1.0e300] {
        let _ = crossing(((0.0, 0.0), (bad, 0.0)), ((1.0, -1.0), (1.0, 1.0)));
        let me = part(1, 0, &[(0.0, 0.0), (bad, 0.0)], unturned());
        let other = part(2, 1, &[(1.0, -1.0), (1.0, 1.0)], unturned());
        let mut work = MAX_WORK;
        let segs = path_of(&me, &[&other], &settings(), &mut work).unwrap();
        assert!(segs.len() >= 2 && segs.len() <= 4, "{bad}: {}", segs.len());
    }
}
