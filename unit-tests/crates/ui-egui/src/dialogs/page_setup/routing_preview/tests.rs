use super::*;

fn inputs(style: RouteStyle) -> Inputs {
    Inputs {
        style,
        curved: false,
        clearance: (0.125, 0.125),
        between: (0.375, 0.375),
        spacing: (0.125, 0.125),
        jump_to: 1,
        look: Look::Arc,
        sizes: (2.0 / 3.0, 2.0 / 3.0),
    }
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

#[test]
fn a_bump_has_the_points_each_look_needs_and_starts_and_ends_on_the_line() {
    for (look, count) in [(Look::Arc, 13), (Look::Gap, 0), (Look::Square, 4), (Look::Sides(2), 3), (Look::Sides(7), 8)] {
        let shape = bump(look, 0.5);
        assert_eq!(shape.len(), count, "{look:?}");
        if let (Some(first), Some(last)) = (shape.first(), shape.last()) {
            assert!(near(*first, (-0.5, 0.0)) && near(*last, (0.5, 0.0)), "{look:?}: {shape:?}");
        }
        assert!(shape.iter().all(|(_, h)| *h >= -1.0e-12 && *h <= 0.5 + 1.0e-12), "{look:?}: it rises to half a chord at most");
    }
}

#[test]
fn the_flow_turns_the_scene_and_keeps_its_shape() {
    let right = build(&inputs(RouteStyle::RightAngle));
    let down = build(&inputs(RouteStyle::Flowchart(Flow::TopToBottom)));
    assert_eq!(right.route.len(), down.route.len(), "the same route turned a quarter");
    for (r, d) in right.route.iter().zip(&down.route) {
        assert!(near(*d, (r.1, -r.0)), "{r:?} turned is {d:?}");
    }
}

#[test]
fn a_curved_route_is_drawn_as_the_curve_of_the_page_from_end_to_end() {
    let mut i = inputs(RouteStyle::RightAngle);
    i.curved = true;
    let scene = build(&i);
    let (route, _) = strokes(&scene);
    assert_eq!(route, [curved_line(&scene.route)], "the cubic a curved connector on the page has");
    let (first, last) = (route[0][0], *route[0].last().unwrap());
    assert!(near(first, scene.route[0]) && near(last, *scene.route.last().unwrap()));
    assert!(route[0].len() > scene.route.len());
}

#[test]
fn a_chord_is_never_drawn_longer_than_an_inch_and_a_jump_of_no_size_is_none() {
    let mut i = inputs(RouteStyle::RightAngle);
    i.sizes = (10.0, 10.0);
    let big = build(&i).jump.expect("a jump of the largest size is still drawn");
    assert!((big.chord - LONGEST_CHORD).abs() < 1.0e-9, "an inch at most, and the third box and the last leave room for it: {}", big.chord);
    i.sizes = (1.0, 1.0);
    let small = build(&i).jump.expect("a jump of the size 1 is drawn");
    assert!((small.chord - 0.5).abs() < 1.0e-9, "the spacing 1/8 inch, times 1, drawn four times as large: {}", small.chord);
    i.sizes = (0.0, 0.0);
    assert!(build(&i).jump.is_none(), "No jump of no size");
}

#[test]
fn the_gap_cuts_the_line_in_two_and_a_bump_makes_it_one_longer_line() {
    let mut i = inputs(RouteStyle::RightAngle);
    i.look = Look::Gap;
    let (route, wire) = strokes(&build(&i));
    assert_eq!((route.len(), wire.len()), (2, 1), "the connector carries the jump and is in two pieces");
    i.look = Look::Arc;
    let (route, _) = strokes(&build(&i));
    assert_eq!(route.len(), 1);
    assert!(route[0].len() > build(&i).route.len(), "the bump's points are in the line");
}

#[test]
fn hostile_numbers_make_a_scene_and_no_panic() {
    for gap in [f64::NAN, f64::INFINITY, -1.0, 1.0e300] {
        let mut i = inputs(RouteStyle::RightAngle);
        i.clearance = (gap, gap);
        i.between = (gap, gap);
        i.spacing = (gap, gap);
        i.sizes = (gap, gap);
        let scene = build(&i);
        assert_eq!(scene.boxes.len(), 3);
        assert!(scene.route.len() >= 2);
    }
}

#[test]
fn the_route_keeps_half_the_space_between_shapes_from_a_box_however_long_its_end_legs_are() {
    let mut i = inputs(RouteStyle::RightAngle);
    i.clearance = (0.5, 0.5);
    let route = build(&i).route;
    let middle = BOXES[1];
    let beside: Vec<f64> = legs(&route)
        .filter(|(a, b)| (a.1 - b.1).abs() < 1.0e-9 && a.0.min(b.0) < middle[2] && a.0.max(b.0) > middle[0])
        .map(|(a, _)| (a.1 - middle[3]).max(middle[1] - a.1))
        .collect();
    assert_eq!(beside.len(), 1, "one level leg goes round the middle box: {route:?}");
    assert!((beside[0] - i.between.1 / 2.0).abs() < 1.0e-9, "{} from the box, not half of Space between shapes: {route:?}", beside[0]);
    assert!(route[1].0 - route[0].0 >= 0.5 - 1.0e-9, "the end leg is Connector to shape at least: {route:?}");
}
