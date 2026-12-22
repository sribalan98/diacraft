use super::*;

/// Every profile of the table is one `craft-effects` takes, and it starts at the face's edge: a profile read from the wrong end would start at the outer edge.
#[test]
fn every_profile_is_one_the_solid_builder_takes_and_runs_from_the_face_outward() {
    for kind in 1..=table::PROFILES {
        let made = crate_profile(kind).expect("a profile the crate takes");
        let ours = table::profile(kind).expect("a profile");
        let points: Vec<(f64, f64)> = made.points().collect();
        assert_eq!(points.len(), ours.len(), "type {kind}");
        // The crate's first point is the table's last, taken from 1, and its last point is the table's first.
        let (a, u) = ours[ours.len() - 2];
        let (x, y) = points[1];
        assert!((x - (1.0 - a)).abs() < 1.0e-3 && (y - (1.0 - u)).abs() < 1.0e-3, "type {kind}: {points:?}");
    }
    assert!(crate_profile(0).is_none() && crate_profile(13).is_none());
}

#[test]
fn a_colour_is_taken_by_a_share_and_held_to_the_channels() {
    let matte = Shading::stand_in();
    let by = |share: f64| Light { share, gloss: 0.0 };
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(0.5)), Rgba::rgb(50, 100, 125));
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(2.0)), Rgba::rgb(200, 255, 255));
    assert_eq!(matte.colour(Rgba::rgba(100, 200, 250, 7), by(0.0)), Rgba::rgba(0, 0, 0, 7));
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(f64::NAN)), Rgba::rgb(0, 0, 0));
}
