use diacraft_doc::{Owner, ShapeRef};

use super::*;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

fn piece(id: u32, centre: P, size: P) -> Piece {
    Piece { id, at: ShapeRef { owner: Owner::Page(1), path: vec![0] }, centre, size, with_graphic: None }
}

#[test]
fn a_set_turned_with_nothing_selected_is_listed_with_the_way_its_first_link_now_runs() {
    // A (2, 8), B (5, 8), C (5, 5), each 2 by 1, joined A to B to C: the numbers. A to B now runs down by 2.
    let nodes = [piece(1, (2.0, 8.0), (2.0, 1.0)), piece(2, (5.0, 8.0), (2.0, 1.0)), piece(3, (5.0, 5.0), (2.0, 1.0))];
    let graph = Graph::new(3, &[(0, 1), (1, 2)]);
    let right = turn_whole(&nodes, &graph, Way::Right);
    assert!(right.places.iter().zip([(5.5, 7.5), (5.5, 5.5), (1.5, 5.5)]).all(|(a, b)| near(*a, b)), "{:?}", right.places);
    assert_eq!(right.parts.len(), 1);
    assert_eq!(right.parts[0].0, vec![0, 1, 2]);
    assert!(near(right.parts[0].1, (0.0, -2.0)), "{:?}", right.parts[0].1);
    // Turned left, the first link runs up; a flip across the page keeps it running right.
    assert!(near(turn_whole(&nodes, &graph, Way::Left).parts[0].1, (0.0, 2.0)));
    assert!(near(turn_whole(&nodes, &graph, Way::FlipVertical).parts[0].1, (3.0, 0.0)));
    // Two sets are two parts, each with its own first link; a shape nothing joins is in none.
    let mut more = nodes.to_vec();
    more.extend([piece(4, (2.0, 3.0), (2.0, 1.0)), piece(5, (8.0, 3.0), (2.0, 1.0)), piece(6, (11.0, 3.0), (2.0, 1.0))]);
    let two = turn_whole(&more, &Graph::new(6, &[(0, 1), (1, 2), (4, 5)]), Way::Right);
    assert_eq!(two.parts.iter().map(|(shapes, _)| shapes.clone()).collect::<Vec<_>>(), vec![vec![0, 1, 2], vec![4, 5]]);
    assert!(near(two.places[3], (2.0, 3.0)), "the shape no connector joins stays: {:?}", two.places[3]);
}

#[test]
fn a_link_keeps_the_gap_between_the_edges_when_it_turns_and_mirrors_as_it_is() {
    // Two 2 by 1 boxes side by side, their middles 3 apart (a gap of 1): a quarter turn right puts the second below, their edges 1 apart, so the middles 2 apart.
    let (a, b) = ((2.0, 1.0), (2.0, 1.0));
    assert!(near(link_after(Way::Right, (3.0, 0.0), a, b), (0.0, -2.0)));
    assert!(near(link_after(Way::Left, (3.0, 0.0), a, b), (0.0, 2.0)));
    assert!(near(link_after(Way::FlipHorizontal, (3.0, 0.0), a, b), (-3.0, 0.0)));
    assert!(near(link_after(Way::FlipVertical, (3.0, 0.0), a, b), (3.0, 0.0)));
    // Stacked, their middles 3 apart (a gap of 2): turned right, the second is left of the first, the middles 4 apart.
    assert!(near(link_after(Way::Right, (0.0, -3.0), a, b), (-4.0, 0.0)));
    assert!(near(link_after(Way::FlipVertical, (0.0, -3.0), a, b), (0.0, 3.0)));
    // Boxes of two sizes: 2 by 1 and 1 by 1 with a gap of 1.5, the middles 3 apart; turned right, 2.5.
    assert!(near(link_after(Way::Right, (3.0, 0.0), (2.0, 1.0), (1.0, 1.0)), (0.0, -2.5)));
}

#[test]
fn an_offset_across_a_link_turns_with_it() {
    // The second is right of the first and 0.5 higher: turned right, it is below and 0.5 to the right.
    let d = link_after(Way::Right, (3.0, 0.5), (1.0, 1.0), (1.0, 1.0));
    assert!(near(d, (0.5, -3.0)), "{d:?}");
    let d = link_after(Way::FlipHorizontal, (3.0, 0.5), (1.0, 1.0), (1.0, 1.0));
    assert!(near(d, (-3.0, 0.5)), "{d:?}");
}

#[test]
fn boxes_that_lie_on_one_another_stay_there() {
    assert!(near(link_after(Way::Right, (0.0, 0.0), (1.0, 1.0), (1.0, 1.0)), (0.0, 0.0)));
    assert!(near(link_after(Way::FlipHorizontal, (0.0, 0.0), (2.0, 1.0), (2.0, 1.0)), (0.0, 0.0)));
}

#[test]
fn a_part_goes_on_until_it_is_clear_of_what_it_would_cover() {
    // One gesture: a 2 by 1 box at (2, 3) lies on another there, and goes down 1.125 with 0.125 between the edges.
    let moving = [(1.0, 7.5, 3.0, 8.5), (1.0, 5.5, 3.0, 6.5), (1.0, 2.5, 3.0, 3.5)];
    let staying = [(1.0, 2.5, 3.0, 3.5)];
    assert!((clear_by(&moving, &staying, (0.0, -1.0), 0.125) - 1.125).abs() < 1.0e-9);
    // Nothing covered, nothing moves, however near.
    assert!(clear_by(&moving[..2], &staying, (0.0, -1.0), 0.125) < 1.0e-12);
    assert!(clear_by(&[(1.0, 3.55, 3.0, 4.5)], &staying, (0.0, -1.0), 0.125) < 1.0e-12);
    // Past the first shape lies a second, and the part goes past that one too.
    let two = [(1.0, 2.5, 3.0, 3.5), (1.0, 0.5, 3.0, 1.5)];
    assert!((clear_by(&moving[2..], &two, (0.0, -1.0), 0.125) - 3.125).abs() < 1.0e-9);
    // To the right: a box over the left edge of another goes on past its right edge.
    assert!((clear_by(&[(0.0, 0.0, 2.0, 1.0)], &[(1.0, 0.0, 3.0, 1.0)], (1.0, 0.0), 0.5) - 3.5).abs() < 1.0e-9);
    assert!((clear_by(&[(0.0, 0.0, 2.0, 1.0)], &[(1.0, 0.0, 3.0, 1.0)], (-1.0, 0.0), 0.5) - 1.5).abs() < 1.0e-9);
    assert!((clear_by(&[(0.0, 0.0, 1.0, 2.0)], &[(0.0, 1.0, 1.0, 3.0)], (0.0, 1.0), 0.5) - 3.5).abs() < 1.0e-9);
}

#[test]
fn two_shapes_turned_about_each_other_when_the_way_between_them_is_not_the_way_it_was() {
    // A quarter turn, a half turn, a mirror across the way and any other change of direction.
    assert!(turned_about((3.0, 0.0), (0.0, -2.0)));
    assert!(turned_about((3.0, 0.0), (-3.0, 0.0)));
    assert!(turned_about((3.0, 0.5), (3.0, -0.5)));
    // The same way, however far, and rounding; two that lie on one another have no way.
    assert!(!turned_about((3.0, 0.0), (3.0, 0.0)));
    assert!(!turned_about((3.0, 1.0), (6.0, 2.0)));
    assert!(!turned_about((3.0, 0.0), (3.0, 1.0e-12)));
    assert!(!turned_about((0.0, 0.0), (0.0, 0.0)));
    assert!(!turned_about((3.0, 0.0), (f64::NAN, 0.0)));
}

#[test]
fn a_walk_reaches_each_shape_once_and_starts_a_ring_where_it_is_asked() {
    // 0 -> 1 -> 2 -> 0 is a ring, 3 -> 1 joins it from outside.
    let g = Graph::new(4, &[(0, 1), (1, 2), (2, 0), (3, 1)]);
    let mut seen = vec![false; 4];
    assert_eq!(g.walk(&[3], false, &mut seen), vec![(3, None), (1, Some(3)), (2, Some(1)), (0, Some(2))]);
    let mut seen = vec![false; 4];
    assert_eq!(g.walk(&[0], true, &mut seen).len(), 4);
    assert!(g.is_first(3) && !g.is_first(0) && !g.is_first(9));
}

/// Four quarter turns of `way` of the link `offset` between boxes of sizes `a` and `b`.
fn four(way: Way, offset: P, a: P, b: P) -> P {
    (0..4).fold(offset, |d, _| link_after(way, d, a, b))
}

#[test]
fn a_diagonal_link_turns_both_gaps_between_the_edges_and_four_turns_bring_it_back() {
    // Two 2 by 1 boxes, the second 8.25 right of the first and 7.9375 below it, so their edges are 6.25 apart across and 6.9375 apart down. A quarter turn right
    // puts the second left of the first with the edges 6.9375 apart, and below it with the edges 6.25 apart: the middles 8.9375 left and 7.25 down.
    let a = (2.0, 1.0);
    let turns = [(8.25, -7.9375), (-8.9375, -7.25), (-8.25, 7.9375), (8.9375, 7.25)];
    for (k, d) in turns.iter().enumerate() {
        let next = turns[(k + 1) % 4];
        assert!(near(link_after(Way::Right, *d, a, a), next), "turn {}: {:?}, want {next:?}", k + 1, link_after(Way::Right, *d, a, a));
        assert!(near(link_after(Way::Left, next, a, a), *d), "a left turn undoes turn {}", k + 1);
    }
    // The flips mirror it.
    assert!(near(link_after(Way::FlipHorizontal, turns[0], a, a), (-8.25, -7.9375)));
    assert!(near(link_after(Way::FlipVertical, turns[0], a, a), (8.25, 7.9375)));
}

/// Whether four quarter turns give back the offset `d` between boxes whose half sizes add up to `half`: on each axis the boxes are apart or touch, or the coordinate is
/// less than the smaller of the two sums.
fn comes_back(d: P, half: P) -> bool {
    let small = half.0.min(half.1);
    (d.0.abs() >= half.0 || d.0.abs() < small) && (d.1.abs() >= half.1 || d.1.abs() < small)
}

#[test]
fn four_quarter_turns_give_back_every_link_but_one_whose_offset_across_is_longer_than_the_other_axis_holds() {
    // Apart on both axes, along one, on neither (lying on one another), touching, and an offset across a link: four turns either way give the offset back, and a turn left
    // undoes a turn right. An offset across a link between half the sizes on one axis and on the other does not come back (the limit of the rule as read).
    let sizes = [((2.0, 1.0), (2.0, 1.0)), ((2.0, 1.0), (1.0, 1.0)), ((1.5, 1.0), (1.0, 2.0)), ((0.25, 3.0), (5.0, 0.5)), ((1.0, 1.0), (1.0, 1.0))];
    let offsets = [
        (8.25, -7.9375),
        (-256.0, -255.75),
        (3.0, 0.5),
        (0.5, -3.0),
        (2.0, 1.0),
        (0.3, -0.2),
        (0.0, 0.0),
        (-1.5, 1.0),
        (0.0, 7.0),
        (1.0e3, -1.0e-3),
        (1.5, -5.0),
    ];
    let (mut back_count, mut limit_count) = (0, 0);
    for (a, b) in sizes {
        let half = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        for d in offsets {
            let same = |e: P| (e.0 - d.0).abs() < 1.0e-9 && (e.1 - d.1).abs() < 1.0e-9;
            for way in [Way::Right, Way::Left] {
                let back = four(way, d, a, b);
                assert_eq!(same(back), comes_back(d, half), "{way:?} {a:?} {b:?}: {d:?} came back as {back:?}");
            }
            let undone = link_after(Way::Left, link_after(Way::Right, d, a, b), a, b);
            assert_eq!(same(undone), comes_back(d, half), "{a:?} {b:?}: {d:?} undone as {undone:?}");
            if comes_back(d, half) {
                back_count += 1;
            } else {
                limit_count += 1;
            }
        }
    }
    assert!(back_count > 40 && limit_count > 0, "{back_count} come back, {limit_count} do not");
}

#[test]
fn an_offset_across_a_link_is_kept_as_a_distance_between_the_middles() {
    // Two 2 by 1 boxes side by side, the second 3 right of the first and 0.5 higher. Turned right, the second is below with the edges 1 apart (the middles 2),
    // and still 0.5 right of the first.
    let a = (2.0, 1.0);
    assert!(near(link_after(Way::Right, (3.0, 0.5), a, a), (0.5, -2.0)), "{:?}", link_after(Way::Right, (3.0, 0.5), a, a));
    assert!(near(four(Way::Right, (3.0, 0.5), a, a), (3.0, 0.5)));
    // The limit: 1.5 across a link between 2 by 1 boxes overlaps across (half the widths add up to 2), but turned it is more than the 1 half the heights add up to, so
    // the boxes come apart by 0.5 there, and that gap is kept by the next turns: four turns put the second 1 further across.
    assert!(near(link_after(Way::Right, (1.5, -5.0), a, a), (-6.0, -1.5)));
    assert!(near(four(Way::Right, (1.5, -5.0), a, a), (2.5, -5.0)));
}

#[test]
fn boxes_whose_edges_touch_keep_touching_after_a_turn() {
    // Two 2 by 1 boxes side by side, edge to edge: a gap of 0 across. Turned right, the second is below the first, edge to edge (the middles 1 apart), and not 1 below it.
    let a = (2.0, 1.0);
    assert!(near(link_after(Way::Right, (2.0, 0.0), a, a), (0.0, -1.0)), "{:?}", link_after(Way::Right, (2.0, 0.0), a, a));
    assert!(near(four(Way::Right, (2.0, 0.0), a, a), (2.0, 0.0)), "{:?}", four(Way::Right, (2.0, 0.0), a, a));
    // One on top of the other, edge to edge: turned right, the second is left of the first, edge to edge (the middles 2 apart), and does not overlap it.
    assert!(near(link_after(Way::Right, (0.0, -1.0), a, a), (-2.0, 0.0)), "{:?}", link_after(Way::Right, (0.0, -1.0), a, a));
    assert!(near(four(Way::Left, (0.0, -1.0), a, a), (0.0, -1.0)));
}

#[test]
fn a_gap_too_small_to_add_to_the_other_axis_comes_back_after_four_turns() {
    // The second box a part in 2^52 of an inch above the top edge of the first: turned onto the axis where the widths add up to 2, the gap is lost to rounding and the
    // boxes touch. They are read as touching from then on, so four turns give the offset back to within the rounding, and not 1 inch further out.
    let a = (2.0, 1.0);
    let d = (0.0, 1.0 + f64::EPSILON);
    for way in [Way::Right, Way::Left] {
        assert!(near(four(way, d, a, a), d), "{way:?}: {:?}", four(way, d, a, a));
    }
}
