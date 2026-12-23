use super::*;

/// The rows of a curved connector, as the engine writes them: the row types, the degree, the control points and the listed knots.
#[derive(Debug, PartialEq)]
struct CurveForm {
    kinds: Vec<String>,
    degree: f64,
    control: Vec<P>,
    knots: Vec<f64>,
}

/// A route, its control points and its listed knots.
type Golden = (&'static [P], &'static [P], &'static [f64]);

fn same(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1.0e-9 && (p.1 - q.1).abs() < 1.0e-9)
}

#[test]
fn repeated_points_and_points_between_their_neighbours_are_dropped_first() {
    let messy = [(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (3.0, 0.0), (3.0, 4.0)];
    assert!(same(&control_points(&messy), &control_points(&[(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)])), "{:?}", control_points(&messy));
    // A leg that goes on and comes back is not between its neighbours.
    assert_eq!(control_points(&[(0.0, 0.0), (2.0, 0.0), (1.0, 0.0)]).len(), 5);
}

#[test]
fn a_leg_five_times_a_neighbour_has_no_midpoint_and_one_past_it_has() {
    let middles = |middle: f64| control_points(&[(0.0, 0.0), (1.0, 0.0), (1.0, middle), (2.0, middle)]).len();
    assert_eq!((middles(5.0), middles(5.01)), (4, 5));
    // An end leg has one neighbour.
    assert_eq!(control_points(&[(0.0, 0.0), (5.0, 0.0), (5.0, 1.0), (6.0, 1.0)]).len(), 4);
    assert_eq!(control_points(&[(0.0, 0.0), (5.01, 0.0), (5.01, 1.0), (6.01, 1.0)]).len(), 5);
}

#[test]
fn a_route_of_no_length_is_its_two_ends_and_of_nothing_nothing() {
    assert!(control_points(&[]).is_empty());
    assert_eq!(control_points(&[(1.0, 1.0)]), [(1.0, 1.0)]);
    assert_eq!(control_points(&[(1.0, 1.0), (1.0, 1.0)]), [(1.0, 1.0), (1.0, 1.0)]);
    assert_eq!(sample(&control_points(&[(1.0, 1.0), (1.0, 1.0)])), [(1.0, 1.0), (1.0, 1.0)]);
}

#[test]
fn three_control_points_double_the_middle_one() {
    let three = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    assert_eq!(polygon(&three), [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0)]);
    let line = sample(&three);
    assert_eq!((line.first(), line.last()), (Some(&(0.0, 0.0)), Some(&(1.0, 1.0))));
    assert!(line.len() > 4, "{line:?}");
}

#[test]
fn the_route_of_a_curve_is_read_back_from_its_control_points_and_no_others_are() {
    for route in [vec![(1.0, 1.0), (4.0, 1.0)], vec![(1.0, 1.0), (3.0, 1.0), (3.0, 4.0)], vec![(1.0, 1.0), (1.25, 1.0), (1.25, 4.0), (3.0, 4.0)]] {
        // Cells are rounded to nine places.
        let control: Vec<P> = control_points(&route).iter().map(|p| ((p.0 * 1.0e9).round() / 1.0e9, (p.1 * 1.0e9).round() / 1.0e9)).collect();
        assert!(same(&route_of(&control).unwrap(), &route), "{route:?}");
    }
    // Held near a corner: not the control points gives any route.
    assert_eq!(route_of(&[(0.0, 0.0), (0.9, 0.0), (1.0, 0.0), (1.0, 0.1), (1.0, 1.0)]), None);
}

#[test]
fn a_curve_is_straight_when_every_control_point_is_on_the_line_in_order() {
    assert!(is_straight(&control_points(&[(0.0, 0.0), (3.0, 4.0)])), "slanted, as a curve in a connector's own frame is");
    assert!(!is_straight(&control_points(&[(0.0, 0.0), (3.0, 0.0), (3.0, 4.0)])));
    assert!(!is_straight(&[(0.0, 0.0), (3.0, 0.0), (1.0, 0.0), (4.0, 0.0)]), "it goes back");
    assert!(!is_straight(&[]));
}

#[test]
fn hostile_numbers_give_points_and_no_panic() {
    for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.0e308] {
        let route = [(0.0, 0.0), (bad, 0.0), (bad, bad)];
        let control = control_points(&route);
        let _ = (knots(&control), sample(&control), route_of(&control), is_straight(&control));
    }
}

/// A draw.io file whose one connector is curved, from (100, 200) px to (500, 200) px through `points` px, both ends free.
fn drawio_curve_file(points: &[(f64, f64)]) -> Vec<u8> {
    let each: String = points.iter().map(|(x, y)| format!("<mxPoint x=\"{x}\" y=\"{y}\"/>")).collect();
    format!(
        "<mxfile><diagram name=\"Page-1\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\" pageScale=\"1\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"e\" value=\"\" style=\"curved=1;\" edge=\"1\" parent=\"1\"><mxGeometry relative=\"1\" as=\"geometry\"><Array as=\"points\">{each}</Array><mxPoint x=\"100\" y=\"200\" as=\"sourcePoint\"/><mxPoint x=\"500\" y=\"200\" as=\"targetPoint\"/></mxGeometry></mxCell></root></mxGraphModel></diagram></mxfile>"
    )
    .into_bytes()
}

fn curve_form(rows: &[std::sync::Arc<diacraft_doc::Row>]) -> CurveForm {
    let kinds: Vec<String> = rows.iter().map(|row| row.row_type.as_deref().unwrap_or("").to_owned()).collect();
    let number = |row: &diacraft_doc::Row, name: &str| {
        row.cells
            .get(name)
            .and_then(|cell| cell.value.as_ref())
            .and_then(diacraft_doc::Value::number)
            .unwrap_or_else(|| panic!("no number in {name}"))
    };
    let text = |row: &diacraft_doc::Row, name: &str| {
        row.cells.get(name).and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_else(|| panic!("no text in {name}"))
    };
    let mut control = vec![(number(&rows[0], "X"), number(&rows[0], "Y"))];
    let mut knots = vec![number(&rows[1], "C")];
    let e = text(&rows[1], "E");
    let inner = e.strip_prefix("NURBS(").and_then(|t| t.strip_suffix(')')).unwrap_or_else(|| panic!("not a NURBS constructor: {e}"));
    let numbers: Vec<f64> = inner.split(',').map(|n| n.parse().unwrap()).collect();
    let (groups, rest) = numbers[4..].as_chunks::<4>();
    assert!(rest.is_empty(), "{e}");
    for group in groups {
        control.push((group[0], group[1]));
        knots.push(group[2]);
    }
    control.push((number(&rows[1], "X"), number(&rows[1], "Y")));
    knots.push(number(&rows[1], "A"));
    knots.push(numbers[0]);
    CurveForm { kinds, degree: numbers[1], control, knots }
}

#[test]
fn a_drawio_curve_reads_as_the_engine_cubic_for_the_same_route() {
    for (ways, local) in [
        (vec![(300.0, 300.0)], vec![(0.0, 0.0), (2.0, -1.0), (4.0, 0.0)]),
        (vec![(200.0, 100.0), (400.0, 300.0)], vec![(0.0, 0.0), (1.0, 1.0), (3.0, -1.0), (4.0, 0.0)]),
    ] {
        let bytes = drawio_curve_file(&ways);
        let read = diacraft_mxfile::read(&bytes, &diacraft_mxfile::Limits::default()).unwrap();
        let page = read.doc.pages.get(0).unwrap();
        let shape = page.shapes.iter().find(|shape| shape.sheet.cells.contains_key("BeginX")).unwrap();
        let section = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
        let got = curve_form(section.rows.as_slice());
        let want = curve_form(&crate::draw::rows::rows(&crate::draw::rows::curve(&local), false));
        assert_eq!(got.kinds, ["MoveTo", "NURBSTo"], "{local:?}");
        assert_eq!(got.kinds, want.kinds, "{local:?}");
        assert_eq!(got.degree, 3.0, "{local:?}");
        assert_eq!(got.degree, want.degree, "{local:?}");
        assert_eq!(got.control.len(), want.control.len(), "{local:?}: {got:?} against {want:?}");
        for (a, b) in got.control.iter().zip(&want.control) {
            assert!((a.0 - b.0).abs() < 5.0e-5 && (a.1 - b.1).abs() < 5.0e-5, "{local:?}: {:?} against {:?}", got.control, want.control);
        }
        assert_eq!(got.knots.len(), want.knots.len(), "{local:?}: {got:?} against {want:?}");
        for (a, b) in got.knots.iter().zip(&want.knots) {
            assert!((a - b).abs() < 5.0e-5, "{local:?}: {:?} against {:?}", got.knots, want.knots);
        }
    }
}

#[test]
fn the_control_points_and_knots_of_these_routes_are_these_to_the_last_bit() {
    let golden: [Golden; 5] = [
        (&[(0.1, 0.1), (2.3, 1.7)], &[(0.1, 0.1), (0.6499999999999999, 0.5), (1.75, 1.3), (2.3, 1.7)], &[0.0, 0.0, 0.0, 0.0, 0.9067647005823628]),
        (
            &[(0.1, 0.2), (0.7, 0.2), (0.7, 1.3)],
            &[(0.1, 0.2), (0.25, 0.2), (0.7, 0.2), (0.7, 1.0250000000000001), (0.7, 1.3)],
            &[0.0, 0.0, 0.0, 0.0, 0.3400367627183862, 0.7361989068518766],
        ),
        (
            &[(0.0, 0.0), (0.3, 0.0), (0.3, 1.9), (0.6, 1.9)],
            &[(0.0, 0.0), (0.3, 0.0), (0.3, 0.95), (0.3, 1.9), (0.6, 1.9)],
            &[0.0, 0.0, 0.0, 0.0, 0.6411794687223781, 1.2823589374447562],
        ),
        (
            &[(0.0, 0.0), (2.1, 0.0), (2.1, 0.1), (2.2, 0.1), (2.2, 5.7), (7.9, 5.7)],
            &[(0.0, 0.0), (1.05, 0.0), (2.1, 0.0), (2.1, 0.1), (2.2, 0.1), (2.2, 2.9000000000000004), (2.2, 5.7), (7.9, 5.7)],
            &[0.0, 0.0, 0.0, 0.0, 0.7007932013876212, 1.0855730807414612, 2.052814289311255, 3.919778551303315, 6.583318384766379],
        ),
        (
            &[(1.0, 1.0), (1.0000001, 1.0), (2.9, 1.0), (4.0, 1.0), (4.0, 2.7)],
            &[(1.0, 1.0), (1.75, 1.0), (4.0, 1.0), (4.0, 2.2750000000000004), (4.0, 2.7)],
            &[0.0, 0.0, 0.0, 0.0, 1.0865656906050367, 2.0265716007519416],
        ),
    ];
    for (route, control, listed) in golden {
        let made = control_points(route);
        assert_eq!(made, control, "{route:?}");
        assert_eq!(knots(&made), listed, "{route:?}");
    }
}
