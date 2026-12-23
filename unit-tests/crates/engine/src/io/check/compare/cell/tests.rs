use super::*;

/// The curve of a curved connector as the router writes it, its last knot the length it measured, and as the `.odg` reader gives it back.
#[test]
fn a_single_cubic_is_the_same_curve_whatever_its_last_knot_is_and_no_other_change_is() {
    let routed = "NURBS(0.7,3,1,1,0.46,0.52,0,1,1.64,-0.52,0,1)";
    assert!(same_single_cubic(routed, "NURBS(1,3,1,1,0.4601,0.52,0,1,1.64,-0.52,0,1)"));
    for other in [
        "NURBS(1,3,1,1,0.5,0.52,0,1,1.64,-0.52,0,1)",
        "NURBS(1,3,1,1,0.46,0.52,0,2,1.64,-0.52,0,1)",
        "NURBS(1,3,1,1,0.46,0.52,0.3,1,1.64,-0.52,0,1)",
        "NURBS(1,2,1,1,0.46,0.52,0,1,1.64,-0.52,0,1)",
        "NURBS(1,3,0,1,0.46,0.52,0,1,1.64,-0.52,0,1)",
        "POLYLINE(1,1,0.46,0.52)",
    ] {
        assert!(!same_single_cubic(routed, other), "{other}");
    }
    // A curve with a knot of its own between its ends is no single cubic: its last knot says where that knot stands.
    assert!(!same_single_cubic("NURBS(2,3,1,1,0.46,0.52,1,1,1.64,-0.52,1,1)", "NURBS(3,3,1,1,0.46,0.52,1,1,1.64,-0.52,1,1)"));
}
