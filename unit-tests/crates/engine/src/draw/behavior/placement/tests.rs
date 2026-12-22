use super::Placement;

#[test]
fn a_choice_is_what_the_flags_say_by_mask() {
    // 4 outranks 1 and 2; 9 and 8 keep the group flag out of it; 2 alone and 16 alone are the application's.
    for (flags, want) in [
        (0, Placement::Auto),
        (1, Placement::RouteAround),
        (2, Placement::Auto),
        (3, Placement::RouteAround),
        (4, Placement::None),
        (5, Placement::None),
        (6, Placement::None),
        (8, Placement::Auto),
        (9, Placement::RouteAround),
        (12, Placement::None),
        (16, Placement::Auto),
        (17, Placement::RouteAround),
    ] {
        assert_eq!(Placement::of_flags(flags), want, "{flags}");
    }
}
