use super::*;

/// Below the least zoom a snap takes, the reach of an alignment would be no number (an infinity, which `craft_snap::Reach::Document` reads as no reach), so nothing
/// would line up; from it up the reach is a distance for the strongest pulls. Such a zoom is refused by the commands and stands for the default in a query.
#[test]
fn a_zoom_is_taken_exactly_where_the_strongest_pull_is_a_distance_on_the_page() {
    let strongest = Strength { points: STRENGTH_MAX, geometry: STRENGTH_MAX, guides: STRENGTH_MAX, ..Strength::default() };
    let reach = alignment_reach(&strongest, 1e-306, 0.0);
    assert!(
        reach.is_infinite() && !craft_snap::Reach::Document(reach).within(ALIGN_REACH, 1e-306),
        "at 1E-306 the reach is no number and reaches nothing"
    );
    for refused in [1e-306, 5.5e-306, 0.0, -0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!takes_zoom(refused), "{refused:e}");
    }
    for taken in [5.6e-306, 1e-305, 1e-300, 3.0, DEFAULT_ZOOM, 1e300, f64::MAX] {
        assert!(takes_zoom(taken), "{taken:e}");
        let reach = alignment_reach(&strongest, taken, 0.0);
        assert!(reach.is_finite() && reach >= ALIGN_REACH && craft_snap::Reach::Document(reach).within(ALIGN_REACH, taken), "{taken:e}");
    }
}
