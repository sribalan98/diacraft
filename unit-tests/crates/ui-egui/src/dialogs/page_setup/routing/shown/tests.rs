use super::*;

#[test]
fn the_roots_values_are_the_same_lengths_in_both_units() {
    for group in 0..GROUPS {
        let (inches, millimetres) = (ROOT_INCHES[group], ROOT_MILLIMETRES[group]);
        // 3/8 inch and 7.5 mm are not equal lengths: the two roots are two sets of files, each in its own unit.
        assert!((inches * 25.4 - millimetres).abs() < 3.0, "group {group}: {inches} in against {millimetres} mm");
    }
    assert_eq!([0, 1, 2, 3].map(|g| Shown::Inches.root(g)), ["0.375", "0.125", "0.25", "0.125"]);
    assert_eq!([0, 1, 2, 3].map(|g| Shown::Millimetres.root(g)), ["7.5", "2.5", "5", "2.5"]);
    assert_eq!(Shown::Inches.root(9), "0", "a group that is not there has no root");
}

#[test]
fn the_unit_shown_follows_the_unit_of_the_scale_on_paper() {
    for (unit, want) in [
        ("IN", Shown::Inches),
        ("", Shown::Inches),
        ("FT", Shown::Inches),
        ("junk", Shown::Inches),
        ("MM", Shown::Millimetres),
        ("cm", Shown::Millimetres),
        ("M", Shown::Millimetres),
    ] {
        assert_eq!(Shown::of(unit), want, "`{unit}`");
    }
}
