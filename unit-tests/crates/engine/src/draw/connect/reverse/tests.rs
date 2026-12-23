use diacraft_geom::NurbsCurve;

use super::*;
use crate::draw::carried::{end_of, same_rows, transfer};

fn pt(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn line(x: f64, y: f64) -> CRow {
    CRow::Line(pt(x, y))
}

#[test]
fn a_polyline_walked_back_starts_where_it_ended_and_a_second_reversal_gives_it_back() {
    let path = vec![CRow::Move(pt(0.0, 0.0)), line(2.0, 0.0), line(2.0, 1.0), line(4.0, 1.0)];
    let back = reverse_rows(&path).unwrap();
    assert_eq!(back, vec![CRow::Move(pt(4.0, 1.0)), line(2.0, 1.0), line(2.0, 0.0), line(0.0, 0.0)]);
    assert_eq!(reverse_rows(&back).unwrap(), path);
}

#[test]
fn an_arc_keeps_the_side_it_bows_to_so_its_bow_changes_sign_and_an_elliptical_arc_keeps_its_middle() {
    let arc = vec![CRow::Move(pt(0.0, 0.0)), CRow::Arc { to: pt(2.0, 0.0), bow: 0.25 }];
    assert_eq!(reverse_rows(&arc).unwrap(), vec![CRow::Move(pt(2.0, 0.0)), CRow::Arc { to: pt(0.0, 0.0), bow: -0.25 }]);
    let ellipse = vec![CRow::Move(pt(0.0, 0.0)), CRow::EllipticalArc { to: pt(2.0, 0.0), mid: pt(1.0, 0.5), angle: 0.3, ratio: 2.0 }];
    assert_eq!(
        reverse_rows(&ellipse).unwrap(),
        vec![CRow::Move(pt(2.0, 0.0)), CRow::EllipticalArc { to: pt(0.0, 0.0), mid: pt(1.0, 0.5), angle: 0.3, ratio: 2.0 }]
    );
    let poly = vec![CRow::Move(pt(0.0, 0.0)), CRow::Polyline { to: pt(3.0, 0.0), points: vec![pt(1.0, 0.5), pt(2.0, -0.5)] }];
    assert_eq!(
        reverse_rows(&poly).unwrap(),
        vec![CRow::Move(pt(3.0, 0.0)), CRow::Polyline { to: pt(0.0, 0.0), points: vec![pt(2.0, -0.5), pt(1.0, 0.5)] }]
    );
}

#[test]
fn a_path_in_two_runs_goes_back_run_by_run_with_the_gap_between_them() {
    let gap = vec![CRow::Move(pt(0.0, 0.0)), line(1.0, 0.0), CRow::Move(pt(2.0, 0.0)), line(3.0, 0.0)];
    assert_eq!(reverse_rows(&gap).unwrap(), vec![CRow::Move(pt(3.0, 0.0)), line(2.0, 0.0), CRow::Move(pt(1.0, 0.0)), line(0.0, 0.0)]);
    assert_eq!(reverse_rows(&[]).unwrap(), Vec::new());
    assert_eq!(reverse_rows(&[CRow::Move(pt(1.0, 1.0))]).unwrap(), vec![CRow::Move(pt(1.0, 1.0))]);
}

#[test]
fn a_path_that_starts_with_no_move_or_holds_a_row_that_is_not_carried_over_is_not_reversed() {
    assert_eq!(reverse_rows(&[line(1.0, 0.0)]), None);
    for row in [
        CRow::Cubic { c1: pt(0.0, 1.0), c2: pt(1.0, 1.0), to: pt(1.0, 0.0) },
        CRow::Quad { c: pt(0.5, 1.0), to: pt(1.0, 0.0) },
        CRow::Ellipse { centre: pt(0.0, 0.0), first: pt(1.0, 0.0), second: pt(0.0, 1.0) },
        CRow::SplineStart { to: pt(1.0, 1.0), second_knot: 0.0, first_knot: 0.0, last_knot: 1.0, degree: 3.0 },
        CRow::SplineKnot { to: pt(1.0, 1.0), knot: 1.0 },
    ] {
        assert_eq!(reverse_rows(&[CRow::Move(pt(0.0, 0.0)), row.clone()]), None, "{row:?}");
    }
}

/// The curve a `NURBSTo` row after the pen `pen` draws, as the geometry crate reads it.
fn curve_of(pen: Point, row: &CRow) -> NurbsCurve {
    let CRow::Nurbs { to, knots, last_knot, degree, points } = row else { panic!("not a spline: {row:?}") };
    let mut control = vec![pen];
    let mut weights = vec![knots.first_weight];
    let mut listed = vec![knots.first_knot];
    for (p, knot, weight) in points {
        control.push(*p);
        weights.push(*weight);
        listed.push(*knot);
    }
    control.push(*to);
    weights.push(knots.last_weight);
    listed.push(knots.second_last_knot);
    listed.push(*last_knot);
    NurbsCurve::new(*degree, control, weights, &listed).unwrap()
}

fn spline(degree: f64, via: &[((f64, f64), f64, f64)], knots: NurbsKnots, last_knot: f64, to: (f64, f64)) -> CRow {
    CRow::Nurbs { to: pt(to.0, to.1), knots, last_knot, degree, points: via.iter().map(|((x, y), k, w)| (pt(*x, *y), *k, *w)).collect() }
}

/// The same curve walked the other way: the reversed spline at the parameter that mirrors `t` is the point of the spline at `t`.
fn assert_mirrored(pen: Point, row: &CRow, back: &CRow) {
    let (old, new) = (curve_of(pen, row), curve_of(end_of(row).unwrap(), back));
    let ((lo, hi), (lo2, hi2)) = (old.domain(), new.domain());
    assert!((lo - lo2).abs() < 1e-9 && (hi - hi2).abs() < 1e-9, "the span is the same: {:?} {:?}", old.domain(), new.domain());
    for step in 0..=20 {
        let t = lo + (hi - lo) * f64::from(step) / 20.0;
        let (a, b) = (old.eval(t), new.eval(lo + hi - t));
        assert!((a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9, "t {t}: {a:?} {b:?}");
    }
}

#[test]
fn a_clamped_spline_walked_back_draws_the_same_curve_whatever_its_degree_and_weights() {
    let pen = pt(0.0, 0.0);
    // A quadratic spline: four control points, knots 0, 0, 0, 1, 2 and two more 2.
    let quadratic = spline(
        2.0,
        &[((2.0, 0.0), 0.0, 1.0), ((2.0, 2.0), 0.0, 1.0)],
        NurbsKnots { second_last_knot: 1.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0 },
        2.0,
        (4.0, 2.0),
    );
    // A cubic of five control points with weights that differ and a knot inside.
    let cubic = spline(
        3.0,
        &[((1.0, 2.0), 0.0, 2.0), ((3.0, -1.0), 0.0, 0.5), ((4.0, 2.0), 0.0, 1.5)],
        NurbsKnots { second_last_knot: 1.0, last_weight: 3.0, first_knot: 0.0, first_weight: 1.0 },
        2.0,
        (6.0, 0.0),
    );
    for row in [quadratic, cubic] {
        let reversed = reverse_rows(&[CRow::Move(pen), row.clone()]).unwrap();
        assert_eq!(reversed.len(), 2);
        assert_eq!(reversed[0], CRow::Move(end_of(&row).unwrap()));
        assert_mirrored(pen, &row, &reversed[1]);
        // And back again.
        let twice = reverse_rows(&reversed).unwrap();
        assert_eq!(twice.len(), 2);
        assert_mirrored(end_of(&row).unwrap(), &reversed[1], &twice[1]);
    }
}

#[test]
fn a_spline_not_clamped_at_its_start_or_with_a_bad_degree_is_not_reversed() {
    let knots = NurbsKnots { second_last_knot: 2.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0 };
    // Knots 0, 1, 2, 3, 3, 3: open at the start, so its mirror is not a row a file holds.
    let open = spline(2.0, &[((1.0, 1.0), 1.0, 1.0), ((2.0, 0.0), 2.0, 1.0)], knots, 3.0, (3.0, 1.0));
    assert_eq!(reverse_rows(&[CRow::Move(pt(0.0, 0.0)), open]), None);
    let ok_knots = NurbsKnots { second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0 };
    for degree in [0.0, 26.0, f64::NAN, 2.5, -1.0] {
        let bad = spline(degree, &[((1.0, 1.0), 0.0, 1.0)], ok_knots, 1.0, (2.0, 0.0));
        assert_eq!(reverse_rows(&[CRow::Move(pt(0.0, 0.0)), bad]), None, "{degree}");
    }
    // Too few control points for the degree.
    let few = spline(3.0, &[((1.0, 1.0), 0.0, 1.0)], ok_knots, 1.0, (2.0, 0.0));
    assert_eq!(reverse_rows(&[CRow::Move(pt(0.0, 0.0)), few]), None);
}

#[test]
fn rows_that_are_the_same_to_a_billionth_are_one_path_and_others_are_not() {
    let a = vec![CRow::Move(pt(0.0, 0.0)), line(4.0, 0.0)];
    assert!(same_rows(&a, &[CRow::Move(pt(1e-12, 0.0)), line(4.0 - 1e-12, 0.0)]));
    assert!(!same_rows(&a, &[CRow::Move(pt(0.0, 0.0)), line(4.0, 1e-6)]));
    assert!(!same_rows(&a, &a[..1]));
    assert!(!same_rows(&[CRow::Move(pt(0.0, 0.0))], &[line(0.0, 0.0)]));
    // A straight line is the same line walked back in the frame that turned by a half turn: nothing to write.
    let (old, new) = (
        Pose { pin: (3.0, 1.0), loc: (2.0, 0.0), angle: 0.0, flip_x: false, flip_y: false },
        Pose { pin: (3.0, 1.0), loc: (2.0, 0.0), angle: std::f64::consts::PI, flip_x: false, flip_y: false },
    );
    let stored = vec![CRow::Move(pt(0.0, 0.0)), line(4.0, 0.0)];
    let carried: Vec<CRow> = stored
        .iter()
        .map(|row| match row {
            CRow::Move(p) => CRow::Move(transfer(&old, &new) * *p),
            CRow::Line(p) => CRow::Line(transfer(&old, &new) * *p),
            other => other.clone(),
        })
        .collect();
    assert!(same_rows(&stored, &reverse_rows(&carried).unwrap()));
}

#[test]
fn the_map_between_two_frames_is_a_half_turn_about_the_pin_when_the_angle_turns_by_a_half() {
    let (old, new) = (
        Pose { pin: (3.0, 1.0), loc: (2.0, 0.0), angle: 0.0, flip_x: false, flip_y: false },
        Pose { pin: (3.0, 1.0), loc: (2.0, 0.0), angle: std::f64::consts::PI, flip_x: false, flip_y: false },
    );
    let map = transfer(&old, &new);
    let at = |x: f64, y: f64| map * pt(x, y);
    for (x, y, want) in [(0.0, 0.0, (4.0, 0.0)), (4.0, 0.0, (0.0, 0.0)), (1.0, 0.5, (3.0, -0.5)), (2.0, 0.0, (2.0, 0.0))] {
        let got = at(x, y);
        assert!((got.x - want.0).abs() < 1e-9 && (got.y - want.1).abs() < 1e-9, "({x}, {y}): {got:?}");
    }
    // The same pose is the identity, whatever it is.
    let still = transfer(&new, &new);
    let got = still * pt(1.5, 0.25);
    assert!((got.x - 1.5).abs() < 1e-9 && (got.y - 0.25).abs() < 1e-9);
}

#[test]
fn the_references_of_a_swapped_formula_to_its_own_ends_name_the_other_end() {
    assert_eq!(swapped_refs("BeginX").as_deref(), Some("EndX"));
    assert_eq!(swapped_refs("SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)").as_deref(), Some("SQRT((BeginX-EndX)^2+(BeginY-EndY)^2)"));
    // A swap turns the arguments, so the begin's formula names `BegTrigger` first again.
    assert_eq!(swapped_refs("_WALKGLUE(EndTrigger,BegTrigger,WalkPreference)").as_deref(), Some("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)"));
    // Any letter case, and the text of the formula is otherwise kept.
    assert_eq!(swapped_refs("1 + beginy * 2").as_deref(), Some("1 + EndY * 2"));
    // Another shape's cell, a string, a row's cell and a formula with none are left as they are.
    assert_eq!(swapped_refs("PAR(PNT(Sheet.4!Connections.X1,Sheet.4!Connections.Y1))"), None);
    assert_eq!(swapped_refs("Sheet.4!BeginX"), None);
    assert_eq!(swapped_refs("\"BeginX\"&BeginY").as_deref(), Some("\"BeginX\"&EndY"));
    assert_eq!(swapped_refs("Geometry1.X2"), None);
    assert_eq!(swapped_refs("Width*0.5"), None);
    assert_eq!(swapped_refs("(("), None, "a formula that does not parse is moved as it is");
    assert_eq!(swapped_refs(""), None);
}

#[test]
fn a_connect_row_swaps_its_from_cell_and_from_part_and_keeps_the_rest() {
    let row = |cell: &str, part: u32| Connect {
        from_sheet: 7,
        from_cell: Some(Arc::from(cell)),
        from_part: Some(part),
        to_sheet: 5,
        to_cell: Some(Arc::from("Connections.X1")),
        to_part: Some(100),
        ..Connect::default()
    };
    for (cell, part, want_cell, want_part) in [
        ("BeginX", 9, "EndX", 12),
        ("EndX", 12, "BeginX", 9),
        ("BeginY", 8, "EndY", 11),
        ("EndY", 11, "BeginY", 8),
        ("BeginX", 7, "EndX", 10),
        ("EndX", 10, "BeginX", 7),
    ] {
        let swapped = swapped_connect(&row(cell, part));
        assert_eq!((swapped.from_cell.as_deref(), swapped.from_part), (Some(want_cell), Some(want_part)), "{cell} {part}");
        assert_eq!((swapped.from_sheet, swapped.to_sheet, swapped.to_part), (7, 5, Some(100)));
        assert_eq!(swapped_connect(&swapped), row(cell, part), "twice is once");
    }
    // A row of another kind keeps its cell and its part.
    let guide = row("AlignBottom", 4);
    assert_eq!(swapped_connect(&guide), guide);
}

#[test]
fn a_part_swapped_twice_is_the_part_it_was_and_only_the_six_of_the_ends_change() {
    for part in 0..200_u32 {
        assert_eq!(swapped_part(swapped_part(part)), part, "{part}");
        assert_eq!(swapped_part(part) != part, matches!(part, 7..=12), "{part}");
    }
    assert_eq!([7, 8, 9, 10, 11, 12].map(swapped_part), [10, 11, 12, 7, 8, 9]);
}

#[test]
fn the_words_name_the_shapes_and_cap_the_list() {
    assert_eq!(listed(&[3]), "3");
    assert_eq!(listed(&[3, 4, 9]), "3, 4, 9");
    assert_eq!(listed(&[1, 2, 3, 4, 5, 6, 7]), "1, 2, 3, 4, 5 and 2 more");
    let none = Reversal::default();
    assert!(none.refusal(2).contains("none of the 2 shapes named"));
    let one = Reversal {
        skipped: vec![NotReversed { id: 5, why: "shape 5 is not a connector or a line: it has no begin and end to swap".into() }],
        ..Reversal::default()
    };
    assert_eq!(one.refusal(1), "shape 5 is not a connector or a line: it has no begin and end to swap");
    let locked = Reversal { locked: vec![8], ..Reversal::default() };
    assert!(locked.refusal(1).contains("shape 8") && locked.refusal(1).contains("LockBegin or LockEnd"));
    let many = Reversal { locked: vec![1, 2, 3, 4, 5], ..Reversal::default() };
    assert!(many.refusal(5).contains("and 2 more"), "{}", many.refusal(5));
    let done = Reversal { reversed: vec![3, 4], locked: vec![8], skipped: vec![NotReversed { id: 9, why: String::new() }], geometry_kept: vec![4] };
    let says = done.says();
    assert!(says.contains("Reversed 2 shapes") && says.contains("shape 4 could not be reversed") && says.contains("shapes 8, 9"), "{says}");
    assert!(Reversal { reversed: vec![3], ..Reversal::default() }.says().starts_with("Reversed shape 3"));
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// The points of the line of connector `id` of page 1: the corners of its route, and for a curve, which has none, places along the drawn path.
fn line_of(doc: &diacraft_doc::Document, id: u32) -> Vec<P> {
    if let Some(route) = crate::draw::hand::connector_path(doc, 1, id) {
        return route.points;
    }
    let reader = Reader::new(doc);
    let path = crate::draw::connector_glue::DrawnPath::of(&reader, &reader.find(1, id).unwrap(), 1.0).unwrap();
    (0..=256).map(|n| path.at(path.length() * f64::from(n) / 256.0).unwrap()).collect()
}

/// The drawn line of connector `id` of page 1, and its begin and end as its cells hold them.
fn drawn_and_ends(s: &crate::Session, id: u32) -> (Vec<P>, P, P) {
    let doc = s.document().unwrap();
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(reader.find(1, id).unwrap());
    let at = |x: &str, y: &str| (reader.number(&sheet, x), reader.number(&sheet, y));
    (line_of(doc, id), at("BeginX", "BeginY"), at("EndX", "EndY"))
}

fn apart(a: P, b: P) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Keeps the drawing: each reversed connector is the same line walked the other way, one glued to another that is reversed with it too.
#[test]
fn a_connector_reversed_with_the_one_it_is_glued_to_keeps_its_line() {
    use serde_json::json;
    for style in ["right_angle", "straight"] {
        let mut s = session_with(&[
            ("connector.add", json!({"page": 1, "from": {"x": 2, "y": 9}, "to": {"x": 7, "y": 7}})),
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1, 1], [2, 2]]})),
            ("connector.add", json!({"from": {"id": 2}, "to": {"id": 1, "x": 6, "y": 7}})),
            ("connector.style", json!({"style": style, "ids": [1, 3]})),
        ]);
        let (mut want, _, _) = drawn_and_ends(&s, 3);
        want.reverse();
        s.execute("connector.reverse_ends", &json!({"ids": [1, 3]})).unwrap();
        let (line, begin, end) = drawn_and_ends(&s, 3);
        assert!(
            apart(line[0], begin) < 1.0e-6 && apart(line[line.len() - 1], end) < 1.0e-6,
            "{style}: the line {line:?} is drawn away from the ends {begin:?} and {end:?}"
        );
        assert!(line.len() == want.len() && line.iter().zip(&want).all(|(a, b)| apart(*a, *b) < 1.0e-6), "{style}: {line:?} is not {want:?}");
    }
}

/// Keeps a label upright. One typed on a connector whose ends were swapped before it had any text is upright too.
#[test]
fn a_label_typed_after_the_ends_are_swapped_is_upright() {
    use serde_json::json;
    for style in ["right_angle", "straight", "curved"] {
        let s = session_with(&[
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[5.8, 3.6], [6.6, 4.2]]})),
            ("shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[0.3, 5.8], [1.1, 6.4]]})),
            ("connector.add", json!({"from": {"id": 1}, "to": {"id": 2}})),
            ("connector.style", json!({"style": style, "ids": [3]})),
            ("connector.reverse_ends", json!({"ids": [3]})),
            ("shape.set_text", json!({"id": 3, "text": "Yes"})),
        ]);
        let reader = Reader::new(s.document().unwrap());
        let sheet = SheetRef::Shape(reader.find(1, 3).unwrap());
        let on_page = reader.number(&sheet, "Angle") + reader.number(&sheet, "TxtAngle");
        assert!(on_page.cos() > 0.999_999, "{style}: the label lies at {:.1} degrees on the page", on_page.to_degrees());
    }
}

/// How far `p` is from the line through `points`.
fn off_line(points: &[P], p: P) -> f64 {
    points
        .windows(2)
        .map(|w| {
            let (a, b) = (w[0], w[1]);
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let long = dx * dx + dy * dy;
            let t = if long > 0.0 { (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / long).clamp(0.0, 1.0) } else { 0.0 };
            apart(p, (a.0 + t * dx, a.1 + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// Three connectors in a chain, each glued by its end to a point of the next one of the chain; the ids run the way of the glue (`upward`) or against it.
fn chain_of_three(style: &str, upward: bool) -> crate::Session {
    use serde_json::json;
    let drawn =
        |from: (f64, f64), to: (f64, f64)| ("connector.add", json!({"page": 1, "from": {"x": from.0, "y": from.1}, "to": {"x": to.0, "y": to.1}}));
    let mut s = session_with(&[drawn((2.0, 9.0), (7.0, 7.0)), drawn((1.0, 2.0), (3.0, 3.0)), drawn((9.0, 2.0), (8.0, 4.0))]);
    // Each glue: the connector whose end is glued, the one it is glued to, and a place near the point.
    let glues = if upward { [(2, 1, (6.0, 7.0)), (3, 2, (3.0, 4.0))] } else { [(2, 3, (8.5, 3.0)), (1, 2, (2.0, 4.0))] };
    for (id, target, near) in glues {
        let params = json!({"id": id, "end": "end", "target": {"id": target, "x": near.0, "y": near.1}});
        s.execute("connector.reconnect", &params).unwrap_or_else(|e| panic!("{params}: {e}"));
    }
    s.execute("connector.style", &json!({"style": style, "ids": [1, 2, 3]})).unwrap();
    s
}

/// Keeps the drawing for a chain of connectors reversed together, whichever way their ids run.
#[test]
fn a_chain_of_connectors_reversed_together_keeps_its_lines_whatever_the_order_of_their_ids() {
    for style in ["right_angle", "straight", "curved"] {
        for upward in [true, false] {
            let mut s = chain_of_three(style, upward);
            let before: Vec<Vec<P>> = (1..=3).map(|id| drawn_and_ends(&s, id).0).collect();
            s.execute("connector.reverse_ends", &serde_json::json!({"ids": [1, 2, 3]})).unwrap();
            for (id, was) in (1..=3).zip(&before) {
                let (line, begin, end) = drawn_and_ends(&s, id);
                let what = format!("{style}, upward {upward}, connector {id}: {line:?} for {was:?}");
                assert!(apart(line[0], begin) < 1.0e-6 && apart(line[line.len() - 1], end) < 1.0e-6, "{what}: not drawn to its ends");
                assert!(apart(begin, was[was.len() - 1]) < 1.0e-6 && apart(end, was[0]) < 1.0e-6, "{what}: the ends did not swap");
                assert!(
                    line.iter().all(|p| off_line(was, *p) < 1.0e-2) && was.iter().all(|p| off_line(&line, *p) < 1.0e-2),
                    "{what}: the line moved"
                );
            }
        }
    }
}
