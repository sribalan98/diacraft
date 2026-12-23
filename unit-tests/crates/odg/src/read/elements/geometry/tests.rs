use super::*;

pub(super) fn vb(w: f64, h: f64) -> ViewBox {
    ViewBox { left: 0.0, top: 0.0, width: w, height: h }
}

#[test]
fn arcs_scale_too_small_radii_and_cut_long_sweeps() {
    let mut budget = Budget::new(100);
    // Radii of 1 between ends 10 apart are scaled up to 5: a half circle over the top (sweep 1 runs clockwise on the y-down page).
    let rows = &path("M0 5 A1 1 0 0 1 10 5", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    assert_eq!(rows.len(), 2);
    match rows[1] {
        Row::RelEllipticalArcTo { x, y, a, b, axes } => {
            assert!((x - 1.0).abs() < 1e-12 && (y - 0.5).abs() < 1e-12);
            assert!((a - 0.5).abs() < 1e-12 && (b - 1.0).abs() < 1e-12, "({a}, {b})");
            assert_eq!(axes, ArcAxes::Upright { k: 1.0 });
        }
        other => panic!("{other:?}"),
    }
    // The other sweep goes under.
    let rows = &path("M0 5 A5 5 0 0 0 10 5", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    assert!(matches!(rows[1], Row::RelEllipticalArcTo { b, .. } if b.abs() < 1e-12));
    // Three quarters of the circle about (0, 0), the large way round clockwise: two pieces of 135 degrees, the first ending on the
    // circle at (-5 cos 45, 5 sin 45) from its start's side, and its middle point there too.
    let rows = &path("M0 5 A5 5 0 1 1 5 0", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    assert_eq!(rows.len(), 3);
    for row in rows.iter().skip(1) {
        if let Row::RelEllipticalArcTo { x, y, a, b, .. } = *row {
            for (u, v) in [(x, y), (a, b)] {
                let (px, py) = (u * 10.0, (1.0 - v) * 10.0);
                assert!((px.hypot(py) - 5.0).abs() < 1e-9, "({px}, {py}) on the circle");
            }
        } else {
            panic!("{row:?}");
        }
    }
    // A radius of 0 is a line, and equal ends draw nothing.
    let rows = &path("M0 5 A0 5 0 0 1 10 5 A5 5 0 0 1 10 5", &vb(10.0, 10.0), (1.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1], Row::RelLineTo(1.0, 0.5));
    // An ellipse turned 30 degrees: C and D from its image in the frame.
    let rows = &path("M0 5 A5 2 30 0 1 10 5", &vb(10.0, 10.0), (2.0, 1.0), &mut budget).unwrap().unwrap()[0].rows;
    assert!(matches!(rows.last(), Some(Row::RelEllipticalArcTo { axes: ArcAxes::Turned { .. }, .. })));
}

#[test]
fn a_turned_arc_s_axes_are_the_image_s() {
    // A circle stays a circle under a uniform map, so its ratio is 1 whatever the turn.
    let (_, d) = frame_axes(1.0, 1.0, 0.3, &vb(10.0, 10.0), (2.0, 2.0));
    assert!((d - 1.0).abs() < 1e-12);
    // An ellipse 2 by 1 turned 90 degrees in a square box: its long axis runs along y.
    let (c, d) = frame_axes(2.0, 1.0, PI / 2.0, &vb(10.0, 10.0), (1.0, 1.0));
    assert!((d - 2.0).abs() < 1e-9, "{d}");
    assert!((c.abs() - PI / 2.0).abs() < 1e-9, "{c}");
}

#[test]
fn a_turned_arc_s_axes_in_a_frame_of_another_shape_are_the_image_s() {
    // An ellipse of half-axes 2.5 and 1.5 turned 30 degrees, in a view box 10 by 20 drawn on a frame 3 by 1.5 inches: its image's axes,
    // found by walking the image round and taking its longest and shortest radii.
    let (rx, ry, phi) = (2.5, 1.5, 30f64.to_radians());
    let (view, size) = (vb(10.0, 20.0), (3.0, 1.5));
    let (c, d) = frame_axes(rx, ry, phi, &view, size);
    let (sx, sy) = (size.0 / 10.0, -size.1 / 20.0);
    let (s, co) = phi.sin_cos();
    let image = |t: f64| {
        let (x, y) = (rx * t.cos(), ry * t.sin());
        (sx * (co * x - s * y), sy * (s * x + co * y))
    };
    let steps = 200_000;
    let (mut most, mut least, mut at_most) = (0.0f64, f64::MAX, (0.0, 0.0));
    for k in 0..steps {
        let p = image(PI * f64::from(k) / f64::from(steps));
        let length = p.0.hypot(p.1);
        if length > most {
            most = length;
            at_most = p;
        }
        least = least.min(length);
    }
    assert!((d - most / least).abs() < 1e-6, "{d} against {}", most / least);
    // The axis angle is the long axis's, up to a half turn.
    let off = (c - at_most.1.atan2(at_most.0)).rem_euclid(PI);
    assert!(off.min(PI - off) < 1e-4, "{c} against {}", at_most.1.atan2(at_most.0));
}

/// The end and middle point of each arc row, in view-box units.
fn arc_points(d: &str) -> Vec<(f64, f64, f64, f64)> {
    let mut budget = Budget::new(100);
    let sections = path(d, &vb(20.0, 20.0), (1.0, 1.0), &mut budget).unwrap().unwrap();
    sections[0]
        .rows
        .iter()
        .filter_map(|row| match *row {
            Row::RelEllipticalArcTo { x, y, a, b, .. } => Some((x * 20.0, (1.0 - y) * 20.0, a * 20.0, (1.0 - b) * 20.0)),
            _ => None,
        })
        .collect()
}

#[test]
fn an_arc_between_ends_that_are_not_level_turns_its_axes_and_not_its_circle() {
    // On a circle the axis angle changes nothing: the arc from (0, 0) to (6, 8) of radius 10 is the same turned 30 degrees or not.
    let level = arc_points("M0 0 A10 10 0 0 1 6 8");
    let turned = arc_points("M0 0 A10 10 30 0 1 6 8");
    assert_eq!(level.len(), 1);
    assert_eq!(turned.len(), 1);
    let (l, t) = (level[0], turned[0]);
    for (p, q) in [(l.0, t.0), (l.1, t.1), (l.2, t.2), (l.3, t.3)] {
        assert!((p - q).abs() < 1e-9, "{level:?} {turned:?}");
    }
    // The middle point lies on the circle: 10 from the centre, which is 10 from both ends.
    let chord = (36.0f64 + 64.0).sqrt();
    let back = (100.0 - (chord / 2.0).powi(2)).sqrt();
    // Sweep 1 with the small arc: the centre is to the right of the way from (0, 0) to (6, 8) on the y-down page.
    let (ux, uy) = (6.0 / chord, 8.0 / chord);
    let centre = (3.0 - uy * back, 4.0 + ux * back);
    assert!(((l.2 - centre.0).hypot(l.3 - centre.1) - 10.0).abs() < 1e-9, "{l:?} {centre:?}");
    // Sweep 0 with the small arc: the mirror image across the chord, whose line runs through (0, 0).
    let other = arc_points("M0 0 A10 10 0 0 0 6 8")[0];
    let along = l.2 * ux + l.3 * uy;
    let mirrored = (2.0 * along * ux - l.2, 2.0 * along * uy - l.3);
    assert!((other.2 - mirrored.0).abs() < 1e-9 && (other.3 - mirrored.1).abs() < 1e-9, "{other:?} {mirrored:?}");
    // The large arc with sweep 1: about the centre on the other side, in two pieces of under 180 degrees, ending at (6, 8).
    let large = arc_points("M0 0 A10 10 0 1 1 6 8");
    assert_eq!(large.len(), 2);
    let far = (3.0 + uy * back, 4.0 - ux * back);
    for piece in &large {
        assert!(((piece.2 - far.0).hypot(piece.3 - far.1) - 10.0).abs() < 1e-9, "{large:?}");
    }
    assert!((large[1].0 - 6.0).abs() < 1e-9 && (large[1].1 - 8.0).abs() < 1e-9);
    // The large arc turns 300 degrees, the way SVG's sweep 1 turns (the positive angle on the y-down page): the first piece ends 150
    // degrees round from (0, 0), the second at 300, and each piece's middle point is half way along it.
    let turned_by = |degrees: f64| {
        let (s, c) = degrees.to_radians().sin_cos();
        let v = (0.0 - far.0, 0.0 - far.1);
        (far.0 + v.0 * c - v.1 * s, far.1 + v.0 * s + v.1 * c)
    };
    for (piece, (middle, end)) in large.iter().zip([(75.0, 150.0), (225.0, 300.0)]) {
        let (m, e) = (turned_by(middle), turned_by(end));
        assert!((piece.2 - m.0).abs() < 1e-9 && (piece.3 - m.1).abs() < 1e-9, "{piece:?} middle {m:?}");
        assert!((piece.0 - e.0).abs() < 1e-9 && (piece.1 - e.1).abs() < 1e-9, "{piece:?} end {e:?}");
    }
    // The large arc with sweep 0 is its mirror image across the chord, piece by piece.
    let large_other = arc_points("M0 0 A10 10 0 1 0 6 8");
    assert_eq!(large_other.len(), 2);
    for (p, q) in large.iter().zip(&large_other) {
        for (a, b) in [((p.0, p.1), (q.0, q.1)), ((p.2, p.3), (q.2, q.3))] {
            let along = a.0 * ux + a.1 * uy;
            let mirrored = (2.0 * along * ux - a.0, 2.0 * along * uy - a.1);
            assert!((b.0 - mirrored.0).abs() < 1e-9 && (b.1 - mirrored.1).abs() < 1e-9, "{large:?} {large_other:?}");
        }
    }
    // Radii too small between those ends: scaled up to half the chord, 5, about the chord's middle (3, 4), turned or not.
    for d in ["M0 0 A1 1 0 0 1 6 8", "M0 0 A1 1 30 0 1 6 8"] {
        let half = arc_points(d)[0];
        assert!(((half.2 - 3.0).hypot(half.3 - 4.0) - 5.0).abs() < 1e-9, "{d}: {half:?}");
    }
}
