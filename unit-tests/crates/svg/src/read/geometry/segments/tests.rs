use super::*;
use crate::read::geometry::path_data;

#[test]
fn an_arc_of_enormous_radii_costs_a_bounded_number_of_curves() {
    for d in ["M0 0 A1e9 1e9 0 1 1 1 0", "M0 0 A1e9 1e-3 45 1 1 2e8 1", "M0 0 A1e-3 1e9 0 1 1 1e9 0", "M0 0 A50 50 1e300 1 1 1 0"] {
        let mut segments = Segments::new(1_000);
        match path_data(d, 1.0e-9, &mut segments) {
            Ok(path) => assert!(path.elements().len() < 600, "{d}: {}", path.elements().len()),
            Err(e) => assert!(matches!(e, ReadError::Malformed { .. }), "{d}: {e:?}"),
        }
    }
}

#[test]
fn segments_are_counted_and_refused_past_the_budget() {
    let d = format!("M0 0 {}", "l1 1 ".repeat(100));
    let mut segments = Segments::new(100);
    assert!(matches!(path_data(&d, 0.01, &mut segments), Err(ReadError::TooLarge { what: "path segments", limit: 100 })));
}
