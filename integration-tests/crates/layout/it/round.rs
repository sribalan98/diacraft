//! Radial and circular layouts.

use diacraft_layout::{Style, layout};

use crate::support::{graph, near, node, overlapping, row, settings};

fn distance(a: (f64, f64), b: (f64, f64)) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

#[test]
fn a_radial_tree_has_the_children_of_a_root_on_a_ring_about_it() {
    // A root and five children: the children at one distance from the root, all different places. Catches children in a row and a root off the middle of its ring.
    let g = graph(row(6), &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5)]);
    let at = layout(&g, &settings(Style::Radial, 1.0, 1.0)).unwrap();
    let r = distance(at[0], at[1]);
    assert!(r > 0.0);
    for kid in 2..6 {
        assert!(near(distance(at[0], at[kid]), r), "{at:?}");
    }
    assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{at:?}");
}

#[test]
fn the_rings_of_a_deeper_tree_are_farther_out_and_no_shapes_meet() {
    // A root, three children, each with two: the grandchildren are farther from the root than their parents.
    let nodes = row(10);
    let g = graph(nodes, &[(0, 1), (0, 2), (0, 3), (1, 4), (1, 5), (2, 6), (2, 7), (3, 8), (3, 9)]);
    let at = layout(&g, &settings(Style::Radial, 0.5, 0.5)).unwrap();
    for (parent, kid) in [(1, 4), (1, 5), (2, 6), (2, 7), (3, 8), (3, 9)] {
        assert!(distance(at[0], at[kid]) > distance(at[0], at[parent]) + 1.0, "{kid} is out past {parent}: {at:?}");
    }
    assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{at:?}");
}

#[test]
fn a_circle_has_every_shape_at_one_distance_from_its_middle_and_none_meeting() {
    // Eight shapes joined in a path: all on one circle. Catches shapes on two rings, and a circle too small for its shapes.
    let g = graph(row(8), &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7)]);
    let at = layout(&g, &settings(Style::Circular, 1.0, 1.0)).unwrap();
    let (mx, my) = (at.iter().map(|p| p.0).sum::<f64>() / 8.0, at.iter().map(|p| p.1).sum::<f64>() / 8.0);
    let r = distance((mx, my), at[0]);
    for p in &at {
        assert!((distance((mx, my), *p) - r).abs() < 1e-6, "{at:?}");
    }
    assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{at:?}");
}

#[test]
fn two_shapes_on_a_circle_are_as_far_apart_as_their_circles_and_the_space_need() {
    // Two 3 by 4 shapes (the circle each fits in is 5 across) and a space of 2: 5 + 2 = 7 between the middles. Catches a radius that ignores the space.
    let g = graph(vec![node(3.0, 4.0, 0.0, 0.0), node(3.0, 4.0, 9.0, 0.0)], &[(0, 1)]);
    let at = layout(&g, &settings(Style::Circular, 2.0, 2.0)).unwrap();
    assert!(near(distance(at[0], at[1]), 7.0), "{at:?}");
}

#[test]
fn a_circle_of_a_thousand_and_a_radial_tree_of_a_thousand_keep_shapes_apart() {
    let n = 1_000_usize;
    #[expect(clippy::cast_precision_loss, reason = "the test's shapes are a thousand and its places below fifty")]
    let nodes: Vec<_> = (0..n).map(|i| node(1.0 + (i % 5) as f64, 1.0 + (i % 3) as f64, (i * 7 % 50) as f64, (i * 13 % 50) as f64)).collect();
    #[expect(clippy::cast_possible_truncation, reason = "the test's shapes are a thousand")]
    let edges: Vec<(u32, u32)> = (1..n as u32).map(|i| ((i - 1) / 4, i)).collect();
    let g = graph(nodes, &edges);
    for style in [Style::Radial, Style::Circular] {
        let at = layout(&g, &settings(style, 0.25, 0.25)).unwrap();
        assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{style:?}");
    }
}

#[test]
fn wide_shapes_that_face_each_other_across_a_circle_keep_apart() {
    // Small, wide, small, wide round one circle: the two wide shapes are not neighbours on it, and they stand level with each other. Catches a radius that asks only
    // whether neighbours meet.
    let (small, wide) = (|x| node(0.5, 0.5, x, 0.0), |x| node(4.0, 1.0, x, 0.0));
    let g = graph(vec![small(0.0), wide(5.0), small(10.0), wide(15.0)], &[(0, 1), (1, 2), (2, 3)]);
    let at = layout(&g, &settings(Style::Circular, 0.25, 0.25)).unwrap();
    assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{:?} of {at:?}", overlapping(&g.nodes, &at, 1e-9));
}

#[test]
fn three_shapes_on_a_circle_keep_apart_when_two_of_them_take_more_than_half_of_it() {
    // Two wide shapes and a tiny one: the wide ones stand more than half a turn apart on one side, so they are nearer to each other on the other side. Where the ring begins decides it, so
    // every order is laid out.
    let sizes = [(14.43345645400602, 2.4918607659856145), (18.758574009432895, 3.6475323809999987), (0.01, 0.01)];
    for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        let nodes: Vec<_> = order.iter().map(|&i: &usize| node(sizes[i].0, sizes[i].1, 0.0, 0.0)).collect();
        for edges in [&[][..], &[(0, 1), (1, 2)][..]] {
            let g = graph(nodes.clone(), edges);
            let at = layout(&g, &settings(Style::Circular, 0.0, 0.0)).unwrap();
            assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{order:?} {edges:?}: {:?} of {at:?}", overlapping(&g.nodes, &at, 1e-9));
        }
    }
}

#[test]
fn shapes_of_one_size_keep_the_places_of_a_ring_of_neighbours() {
    let path = graph(row(8), &[(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 7)]);
    let circle = layout(&path, &settings(Style::Circular, 1.0, 1.0)).unwrap();
    assert_eq!(
        circle,
        vec![
            (4.2281265712236245, 0.0),
            (7.217863541450876, -1.2383896009963737),
            (8.456253142447249, -4.2281265712236245),
            (7.217863541450876, -7.217863541450875),
            (4.2281265712236245, -8.456253142447249),
            (1.2383896009963737, -7.217863541450876),
            (0.0, -4.228126571223625),
            (1.2383896009963729, -1.2383896009963737),
        ]
    );
    let star = graph(row(8), &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6), (0, 7)]);
    let radial = layout(&star, &settings(Style::Radial, 1.0, 1.0)).unwrap();
    assert_eq!(
        radial,
        vec![
            (3.729187897294069, -3.6356893708426314),
            (7.08907009531451, -2.0176553820927365),
            (4.559010271098529, 0.0),
            (1.404077274116203, -0.7200928686993744),
            (0.0, -3.635689370842631),
            (1.4040772741162022, -6.551285872985888),
            (4.559010271098528, -7.271378741685263),
            (7.089070095314509, -5.253723359592527),
        ]
    );
}

#[test]
fn a_ring_of_ten_thousand_shapes_of_two_sizes_answers() {
    let n = 10_000_usize;
    #[expect(clippy::cast_precision_loss, reason = "the test's shapes are ten thousand and its places below fifty")]
    let nodes: Vec<_> = (0..n)
        .map(|i| {
            let (w, h) = if i % 2 == 0 { (0.01, 0.01) } else { (20.0, 20.0) };
            node(w, h, (i % 50) as f64, (i * 7 % 50) as f64)
        })
        .collect();
    #[expect(clippy::cast_possible_truncation, reason = "the test's shapes are ten thousand")]
    let edges: Vec<(u32, u32)> = (1..n as u32).map(|i| (i - 1, i)).collect();
    let g = graph(nodes, &edges);
    for style in [Style::Radial, Style::Circular] {
        let at = layout(&g, &settings(style, 0.25, 0.25)).unwrap();
        assert_eq!(at.len(), g.nodes.len());
    }
}

#[test]
fn shapes_of_no_size_and_no_space_are_laid_out_without_a_division_by_nothing() {
    // Catches a NaN from an angle of 0.
    let nodes = vec![node(0.0, 0.0, 0.0, 0.0); 6];
    let g = graph(nodes, &[(0, 1), (0, 2), (0, 3), (1, 4), (1, 5)]);
    for style in [Style::Radial, Style::Circular] {
        let at = layout(&g, &settings(style, 0.0, 0.0)).unwrap();
        assert!(at.iter().all(|p| p.0.is_finite() && p.1.is_finite()), "{style:?}: {at:?}");
    }
}

#[test]
fn tall_shapes_with_a_small_one_between_them_on_a_ring_keep_apart() {
    // A small root and six children, tall and small by turns: two tall ones are not neighbours on the ring. Catches a ring that asks only whether neighbours meet.
    let (small, tall) = (|x| node(0.1, 0.1, x, 0.0), |x| node(1.0, 10.0, x, 0.0));
    let nodes = vec![small(0.0), tall(2.0), small(4.0), tall(6.0), small(8.0), tall(10.0), small(12.0)];
    let g = graph(nodes, &[(0, 1), (0, 2), (0, 3), (0, 4), (0, 5), (0, 6)]);
    let at = layout(&g, &settings(Style::Radial, 0.25, 0.25)).unwrap();
    assert!(overlapping(&g.nodes, &at, 1e-9).is_none(), "{:?} of {at:?}", overlapping(&g.nodes, &at, 1e-9));
}
