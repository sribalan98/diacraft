use super::*;

fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> BezPath {
    let mut p = BezPath::new();
    p.move_to((x0, y0));
    p.line_to((x1, y0));
    p.line_to((x1, y1));
    p.line_to((x0, y1));
    p.close_path();
    p
}

fn text(cell: Option<&Cell>) -> (Option<String>, Option<String>) {
    let cell = cell.unwrap();
    (cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned()))
}

#[test]
fn a_share_is_twelve_places_with_the_zeros_off_and_nothing_too_small_to_show() {
    assert_eq!(share_text(2.0 / 3.0), "0.666666666667");
    assert_eq!(share_text(0.5), "0.5");
    assert_eq!(share_text(1.0 / 3.0), "0.333333333333");
    assert_eq!(share_text(-0.25), "-0.25");
    assert_eq!(share_text(1.0e-14), "0");
    assert_eq!(share_text(-1.0e-14), "0");
}

#[test]
fn a_share_is_the_offset_over_the_side_to_twelve_places_and_a_flat_side_or_a_bad_offset_has_only_zero() {
    assert_eq!(share_of(0.5, 2.0), 0.25);
    assert_eq!(share_of(2.0, 3.0), 0.666666666667);
    // Within half of the last place of 0 or of 1 it is that number.
    assert_eq!(share_of(4.0e-13, 1.0), 0.0);
    assert_eq!(share_of(-4.0e-13, 1.0), 0.0);
    assert_eq!(share_of(1.0 - 4.0e-13, 1.0), 1.0);
    assert_eq!(share_of(1.0 + 4.0e-13, 1.0), 1.0);
    // Past it, it shows.
    assert_eq!(share_of(2.0e-12, 1.0), 2.0e-12);
    assert_eq!(share_of(1.0 + 2.0e-12, 1.0), 1.000000000002);
    // Outside the box a share is negative or above 1, which the box of a curve's control points may be.
    assert_eq!(share_of(-0.25, 1.0), -0.25);
    assert_eq!(share_of(1.5, 1.0), 1.5);
    // A flat side, a side that is no number and an offset that is none or too big for the side give 0.
    assert_eq!(share_of(1.0, 0.0), 0.0);
    assert_eq!(share_of(1.0, -2.0), 0.0);
    assert_eq!(share_of(1.0, f64::NAN), 0.0);
    assert_eq!(share_of(f64::NAN, 1.0), 0.0);
    assert_eq!(share_of(f64::INFINITY, 1.0), 0.0);
    assert_eq!(share_of(f64::MAX, 1.0e-300), 0.0);
}

#[test]
fn the_formulas_a_share_makes_parse_even_when_it_is_negative() {
    for k in [0.5, 2.0 / 3.0, -0.25, 1.75] {
        let cell = share_cell("Width", k, 3.0);
        let source = cell.formula.text().unwrap().to_owned();
        assert!(diacraft_formula::parse(&source).ast.is_ok(), "{source}");
    }
}

#[test]
fn a_share_of_zero_is_the_constant_and_a_share_of_one_is_the_plain_cell_and_a_flat_box_has_only_zero() {
    assert_eq!(text(Some(&share_cell("Width", 0.0, 3.0))), (None, Some("0".into())));
    assert_eq!(text(Some(&share_cell("Height", 1.0, 2.0))), (Some("Height".into()), Some("2".into())));
    assert_eq!(text(Some(&share_cell("Width", 0.5, 0.0))), (None, Some("0".into())));
    assert_eq!(text(Some(&share_cell("Width", 2.0 / 3.0, 3.0))), (Some("Width*0.666666666667".into()), Some("2".into())));
}

#[test]
fn a_ring_of_four_bars_loses_the_vertices_a_straight_side_passes_through() {
    let mut path = BezPath::new();
    for p in [(0.0, 1.0), (0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (3.0, 1.0), (3.0, 2.0), (3.0, 3.0), (0.0, 3.0), (0.0, 2.0)] {
        if path.elements().is_empty() {
            path.move_to(p);
        } else {
            path.line_to(p);
        }
    }
    path.close_path();
    let loops = clean(&path);
    assert_eq!(loops.len(), 1);
    let corners: Vec<(f64, f64)> = loops[0].nodes.iter().map(|n| (n.p.x, n.p.y)).collect();
    assert_eq!(corners.len(), 4, "{corners:?}");
    for corner in [(0.0, 0.0), (3.0, 0.0), (3.0, 3.0), (0.0, 3.0)] {
        assert!(corners.contains(&corner), "{corner:?} in {corners:?}");
    }
}

#[test]
fn a_loop_run_clockwise_is_turned_so_that_the_outer_boundary_is_anticlockwise_and_a_hole_stays_clockwise() {
    // A clockwise outer boundary with a hole run anticlockwise: the library's convention, flipped.
    let mut path = square(0.0, 0.0, 4.0, 4.0).reverse_subpaths();
    let hole = square(1.0, 1.0, 2.0, 2.0);
    for el in hole.elements() {
        path.push(*el);
    }
    let loops = clean(&path);
    assert_eq!(loops.len(), 2);
    let areas: Vec<f64> = loops.iter().map(Loop::area).collect();
    assert!((areas[0] - 16.0).abs() < 1e-9 && (areas[1] + 1.0).abs() < 1e-9, "{areas:?}");
}

#[test]
fn a_region_under_the_area_floor_is_dropped_and_a_very_short_edge_is_not_one() {
    let tiny = square(0.0, 0.0, 1.0e-5, 1.0e-5);
    assert!(clean(&tiny).is_empty());
    // A vertex a millionth from its neighbour in the top edge.
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((2.0, 0.0));
    path.line_to((2.0, 2.0));
    path.line_to((1.0, 2.0));
    path.line_to((1.0 - 1.0e-6, 2.0));
    path.line_to((0.0, 2.0));
    path.close_path();
    let loops = clean(&path);
    assert_eq!(loops[0].nodes.len(), 4, "the short edge and the vertex it leaves in a straight run are gone");
}

#[test]
fn a_square_is_written_as_a_move_and_four_lines_ending_on_the_first_formulas() {
    let loops = clean(&square(1.0, 1.0, 3.0, 3.0));
    let frame = Frame::of(bounds(&loops).unwrap());
    assert_eq!((frame.width, frame.height), (2.0, 2.0));
    let section = section_of(&loops[0], &frame, 0);
    let kinds: Vec<&str> = section.rows.iter().map(|r| r.row_type.as_deref().unwrap()).collect();
    assert_eq!(kinds, ["MoveTo", "LineTo", "LineTo", "LineTo", "LineTo"]);
    let first = &section.rows[0];
    let last = section.rows.last().unwrap();
    for name in ["X", "Y"] {
        assert_eq!(text(first.cells.get(name)), text(last.cells.get(name)), "the loop ends on the formulas its MoveTo starts with");
    }
    let flag = |name: &str| text(section.cells.get(name)).1.unwrap();
    assert_eq!([flag("NoFill"), flag("NoLine"), flag("NoShow"), flag("NoSnap"), flag("NoQuickDrag")], ["0", "0", "0", "0", "0"]);
    assert_eq!(section.rows.iter().map(|r| r.ix.unwrap()).collect::<Vec<_>>(), [1, 2, 3, 4, 5]);
}

#[test]
fn a_cubic_is_one_clamped_nurbs_row_with_relative_control_points() {
    // Anticlockwise: along the bottom to the right, then the arch back over the top to the start.
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((4.0, 0.0));
    path.curve_to((3.0, 2.0), (1.0, 2.0), (0.0, 0.0));
    path.close_path();
    let loops = clean(&path);
    let frame = Frame { min: Point::new(0.0, 0.0), width: 4.0, height: 2.0 };
    let section = section_of(&loops[0], &frame, 0);
    let nurbs = section.rows.iter().find(|r| r.row_type.as_deref() == Some("NURBSTo")).unwrap();
    assert_eq!(text(nurbs.cells.get("E")).1.unwrap(), "NURBS(1,3,0,0,0.75,1,0,1,0.25,1,0,1)");
    assert_eq!(nurbs.cells.get("E").unwrap().unit.as_deref(), Some("NURBS"));
    let cell = |name: &str| text(nurbs.cells.get(name)).1.unwrap();
    assert_eq!([cell("A"), cell("B"), cell("C"), cell("D")], ["0", "1", "0", "1"]);
    assert_eq!(text(nurbs.cells.get("X")), (None, Some("0".into())), "it ends at the start, whose x is the constant 0");
    assert_eq!(text(nurbs.cells.get("Y")), (None, Some("0".into())));
}

#[test]
fn the_extent_of_a_curve_is_its_true_extent_and_not_its_control_points() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((1.0, 2.0), (3.0, 2.0), (4.0, 0.0));
    path.close_path();
    let loops = clean(&path);
    let rect = bounds(&loops).unwrap();
    assert!((rect.y1 - 1.5).abs() < 1e-9, "the top of the arch is at 1.5 and not 2: {rect:?}");
}

#[test]
fn a_section_has_the_same_five_flags_as_the_stencils_section_with_either_fill() {
    let run = Run { start: Point::new(0.0, 0.0), segs: vec![Seg::Line(Point::new(1.0, 0.0))] };
    let frame = Frame { min: Point::ORIGIN, width: 1.0, height: 1.0 };
    for no_fill in [false, true] {
        let made = section_of_runs(std::slice::from_ref(&run), &frame, 0, Flags::new(no_fill));
        let stencil = crate::stencil::flagged_section(0, !no_fill);
        for name in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
            assert_eq!(text(made.cells.get(name)), text(stencil.cells.get(name)), "{name} with no_fill {no_fill}");
        }
    }
}

#[test]
fn a_quadratic_is_raised_to_a_cubic_and_a_reversed_loop_runs_the_other_way_round() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((2.0, 2.0), (4.0, 0.0));
    path.close_path();
    let ring = &rings_of(&path)[0];
    assert!(matches!(ring.nodes[0].out, Edge::Cubic(..)));
    let reversed = ring.reversed();
    assert!((ring.area() + reversed.area()).abs() < 1e-12, "{} {}", ring.area(), reversed.area());
    assert_eq!(reversed.reversed().nodes, ring.nodes);
}

#[test]
fn a_quadratic_is_raised_to_the_cubic_with_the_same_curve() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((2.0, 2.0), (4.0, 0.0));
    path.close_path();
    let Edge::Cubic(a, b) = rings_of(&path)[0].nodes[0].out else { panic!("a cubic") };
    // The control points of a quadratic's degree elevation: two thirds of the way from each end to its one.
    assert!((a.x - 4.0 / 3.0).abs() < 1e-12 && (a.y - 4.0 / 3.0).abs() < 1e-12, "{a:?}");
    assert!((b.x - 8.0 / 3.0).abs() < 1e-12 && (b.y - 4.0 / 3.0).abs() < 1e-12, "{b:?}");
}

/// A ring of five nodes with curved and straight edges, to turn round.
fn mixed() -> Loop {
    let p = |x: f64, y: f64| Point::new(x, y);
    Loop {
        nodes: vec![
            Node { p: p(0.0, 0.0), out: Edge::Line },
            Node { p: p(4.0, 0.0), out: Edge::Cubic(p(5.0, 1.0), p(5.0, 2.0)) },
            Node { p: p(4.0, 3.0), out: Edge::Line },
            Node { p: p(2.0, 4.0), out: Edge::Cubic(p(1.0, 5.0), p(0.0, 4.0)) },
            Node { p: p(0.0, 3.0), out: Edge::Line },
        ],
    }
}

#[test]
fn a_loop_turned_round_draws_the_same_outline_the_other_way_and_turned_again_is_the_loop() {
    let ring = mixed();
    let reversed = ring.reversed();
    assert_eq!(reversed.nodes.len(), 5);
    assert!((ring.area() + reversed.area()).abs() < 1e-9, "{} {}", ring.area(), reversed.area());
    assert_eq!(reversed.reversed().nodes, ring.nodes);
    // Every vertex is still a vertex, and the first stays first.
    for node in &ring.nodes {
        assert!(reversed.nodes.iter().any(|r| r.p == node.p), "{:?}", node.p);
    }
    assert_eq!(reversed.nodes[0].p, ring.nodes[0].p);
    // The way round is the other: from the first vertex the reversed loop goes to the one the loop came from, along the same curve turned round.
    assert_eq!(reversed.nodes[1].p, ring.nodes[4].p);
    assert_eq!(reversed.nodes[0].out, Edge::Line, "the straight edge the loop came into the first vertex by");
    assert_eq!(
        reversed.nodes[1].out,
        Edge::Cubic(Point::new(0.0, 4.0), Point::new(1.0, 5.0)),
        "the curve between the last two, its control points swapped"
    );
    assert_eq!(reversed.nodes[2].out, Edge::Line);
    assert_eq!(reversed.nodes[3].out, Edge::Cubic(Point::new(5.0, 2.0), Point::new(5.0, 1.0)));
}

#[test]
fn a_vertex_is_taken_out_of_a_straight_run_by_how_far_it_is_from_the_line_and_a_spike_back_is_not_a_straight_run() {
    let at = |x: f64, y: f64| Point::new(x, y);
    // Within a billionth of the line: straight. A millionth off it: a vertex.
    assert!(passes_straight(at(0.0, 0.0), at(1.0, 1.0e-10), at(2.0, 0.0)));
    assert!(!passes_straight(at(0.0, 0.0), at(1.0, 1.0e-6), at(2.0, 0.0)));
    // The line is the line through the two ends, and the middle must be between them: a vertex that goes out and back is a spike.
    assert!(!passes_straight(at(0.0, 0.0), at(2.0, 0.0), at(1.0, 0.0)));
    assert!(!passes_straight(at(0.0, 0.0), at(1.0, 0.0), at(0.0, 0.0)));
    // Far from the origin the rounding of the coordinates is allowed for: a hundred-thousandth is a vertex near the origin and rounding at 1E8.
    assert!(!passes_straight(at(0.0, 0.0), at(1.0, 1.0e-5), at(2.0, 0.0)));
    assert!(passes_straight(at(1.0e8, 0.0), at(1.0e8 + 1.0, 1.0e-5), at(1.0e8 + 2.0, 0.0)));
    // Not a straight run when the vertex is far from the line, at any distance.
    assert!(!passes_straight(at(1.0e8, 0.0), at(1.0e8 + 1.0, 0.5), at(1.0e8 + 2.0, 0.0)));
    // The distance is from the line, not from the end: a long run with a vertex a hair off in the middle is straight.
    assert!(passes_straight(at(0.0, 0.0), at(500.0, 1.0e-10), at(1000.0, 0.0)));
    assert!(!passes_straight(at(0.0, 0.0), at(500.0, 1.0e-3), at(1000.0, 0.0)));
}

#[test]
fn a_vertex_beside_a_curve_stays_even_when_it_lies_on_the_line_through_its_neighbours() {
    let p = |x: f64, y: f64| Point::new(x, y);
    // A to B along a curve, then straight on to C, with A, B and C in a line: B is where the curve ends and stays.
    let ring = Loop {
        nodes: vec![
            Node { p: p(0.0, 0.0), out: Edge::Cubic(p(0.3, 1.0), p(0.7, 1.0)) },
            Node { p: p(1.0, 0.0), out: Edge::Line },
            Node { p: p(2.0, 0.0), out: Edge::Line },
        ],
    };
    assert_eq!(simplify(&ring).nodes.len(), 3);
    // And the same with the curve after it.
    let ring = Loop {
        nodes: vec![
            Node { p: p(0.0, 0.0), out: Edge::Line },
            Node { p: p(1.0, 0.0), out: Edge::Cubic(p(1.3, 1.0), p(1.7, 1.0)) },
            Node { p: p(2.0, 0.0), out: Edge::Line },
        ],
    };
    assert_eq!(simplify(&ring).nodes.len(), 3);
}

#[test]
fn a_ring_of_three_with_a_vertex_on_the_line_of_the_other_two_loses_it_and_a_square_loses_none() {
    let p = |x: f64, y: f64| Point::new(x, y);
    let line = |x, y| Node { p: p(x, y), out: Edge::Line };
    assert_eq!(simplify(&Loop { nodes: vec![line(0.0, 0.0), line(1.0, 0.0), line(2.0, 0.0)] }).nodes.len(), 2);
    assert_eq!(simplify(&Loop { nodes: vec![line(0.0, 0.0), line(2.0, 0.0), line(2.0, 2.0), line(0.0, 2.0)] }).nodes.len(), 4);
    // A vertex a millionth from the next goes, as an edge of that length is no edge.
    assert_eq!(
        simplify(&Loop { nodes: vec![line(0.0, 0.0), line(2.0, 0.0), line(2.0 + 1.0e-6, 0.0), line(2.0, 2.0), line(0.0, 2.0)] }).nodes.len(),
        4
    );
}

#[test]
fn a_contour_with_a_point_that_is_not_a_number_is_left_out() {
    let mut path = square(0.0, 0.0, 1.0, 1.0);
    path.move_to((f64::NAN, 0.0));
    path.line_to((1.0, 1.0));
    path.line_to((0.0, 1.0));
    path.close_path();
    assert_eq!(clean(&path).len(), 1);
}
