use super::*;

#[test]
fn the_look_of_a_style_code_is_the_jump_rules() {
    assert_eq!(
        [0, 1, 2, 3, 4, 9, 10, 99].map(Look::of_code),
        [Look::Arc, Look::Arc, Look::Gap, Look::Square, Look::Sides(2), Look::Sides(7), Look::Arc, Look::Arc]
    );
    for n in 2..=7 {
        assert_eq!(Look::Sides(n).word(), format!("sides{n}"));
    }
}
