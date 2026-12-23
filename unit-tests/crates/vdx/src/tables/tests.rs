use super::*;

#[test]
fn a_colour_is_a_hash_and_six_digits() {
    assert_eq!(colour("#00fF00"), Some(Rgba::rgb(0, 255, 0)));
    for text in ["", "green", "#0F0", "00FF00", "#00FF00FF", "#00FF0G", "# 0FF00"] {
        assert_eq!(colour(text), None, "{text:?}");
    }
}
