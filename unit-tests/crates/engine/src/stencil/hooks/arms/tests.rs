use super::{ARMS, inside};

#[test]
fn a_place_is_inside_a_square_and_outside_past_its_edge() {
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    assert!(inside(&square, (1.0, 1.0)));
    assert!(!inside(&square, (3.0, 1.0)));
    assert!(!inside(&square, (1.0, -0.1)));
    let turned = [(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 0.0)];
    assert!(inside(&turned, (1.0, 1.0)), "either turn");
}

/// The arm table of the hooks, for the tests that compare it with the family's facts.
pub(in crate::stencil::hooks) fn table() -> &'static [(&'static str, usize)] {
    &ARMS
}

/// The bytes the backbones' hook data takes in the program.
pub(in crate::stencil::hooks) fn table_bytes() -> usize {
    size_of_val(&ARMS) + ARMS.iter().map(|(id, _)| id.len()).sum::<usize>()
}
