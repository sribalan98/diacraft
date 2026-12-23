use std::sync::Arc;

use diacraft_doc::Section;

use super::*;

/// The fingerprint of `d`, which is a path.
fn fp(d: &str) -> Fp {
    route_fp(d).unwrap_or_else(|| panic!("`{d}` is no path"))
}

/// A tier 2 that carries two `Geometry` sections.
fn carrying() -> Tier2 {
    Tier2 { sections: [0, 1].map(|ix| Arc::new(Section::new("Geometry", Some(ix)))).into(), ..Tier2::default() }
}

#[test]
fn the_absolute_and_the_relative_spellings_of_one_route_say_the_same() {
    let spelled = fp("M 10 10 L 20 10 L 20 30");
    for d in ["m 10 10 h 10 v 20", "M10,10 H20 V30", "M 10 10 20 10 20 30", "M 10 10 l 10 0 0 20"] {
        assert_eq!(fp(d), spelled, "{d}");
    }
}

#[test]
fn a_route_moved_whole_is_the_same_route() {
    assert_eq!(fp("M 10 10 h 10 c 1 2 3 4 5 6"), fp("M 500 -40 h 10 c 1 2 3 4 5 6"));
    assert_eq!(fp("M 0 0 L 10 0"), fp("M 0.4 0 L 10.4 0"), "half a unit of the grid is no other route");
}

#[test]
fn another_way_between_the_same_ends_is_another_route() {
    let curve = fp("M 0 0 c 1 2 3 4 5 6");
    for d in ["M 0 0 c 1 9 3 4 5 6", "M 0 0 c 1 2 3 4 5 7", "M 0 0 l 5 6", "M 0 0 h 5 v 6", "M 0 0 q 1 2 5 6"] {
        assert_ne!(fp(d), curve, "{d}");
    }
    assert_ne!(fp("M 0 0 A 5 5 0 0 1 10 0"), fp("M 0 0 A 5 5 0 0 0 10 0"), "the other way round an arc");
}

#[test]
fn data_that_is_no_path_has_no_fingerprint() {
    for d in ["", "  ", "L 1 1", "10 10 20 20", "M 1", "M 0 0 Z 5", "M 0 0 X 1 1", "M 0 0 c 1 2 3"] {
        assert_eq!(route_fp(d), None, "{d}");
    }
}

#[test]
fn the_stamps_of_a_route_are_taken_back_and_judged_against_the_file_s() {
    let route = fp("M 0 0 h 10");
    let mut t = carrying();
    stamp_route(&mut t, Some(route));
    assert_eq!(t.fps.len(), 2, "each section carries the stamp: {:?}", t.fps);
    let mut same = t.clone();
    assert_eq!(take_route_stamps(&mut same, Some(route)), Some(true));
    assert!(same.fps.is_empty(), "tier 3's judge sees none of them");
    let mut other = t.clone();
    assert_eq!(take_route_stamps(&mut other, Some(fp("M 0 0 v 10"))), Some(false));
    assert_eq!(take_route_stamps(&mut t.clone(), None), Some(false), "a file with no path is another route");
    stamp_route(&mut t, None);
    assert!(t.fps.is_empty());
    assert_eq!(take_route_stamps(&mut t, Some(route)), None, "rows with no stamp are not judged");
}

#[test]
fn a_stamp_added_to_encoded_data_is_the_one_the_data_holds() {
    let route = fp("M 0 0 h 10");
    let (mut t, mut attrs) = (carrying(), Vec::new());
    stamp_encoded(&mut t, &mut attrs, route);
    let held: Vec<_> = t.fps.iter().map(|(local, value)| (local.clone(), value.clone())).collect();
    attrs.sort();
    assert_eq!(attrs, held);
}
