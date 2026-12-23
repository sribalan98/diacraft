//! The rules of colour and the paint.

use super::{clamp_width, message};

#[test]
fn a_message_is_the_program_name_a_space_and_the_words() {
    assert_eq!(message(false, "step 0 failed"), "diacraft-cli: step 0 failed\n");
    let coloured = message(true, "step 0 failed");
    assert!(coloured.ends_with(" step 0 failed\n") && coloured.contains("diacraft-cli:") && coloured.starts_with('\u{1b}'), "{coloured:?}");
}

#[test]
fn the_page_is_wrapped_to_a_width_between_40_and_120() {
    assert_eq!(clamp_width(None), None, "what is not a terminal is not wrapped");
    assert_eq!(clamp_width(Some(10)), Some(40));
    assert_eq!(clamp_width(Some(40)), Some(40));
    assert_eq!(clamp_width(Some(80)), Some(80));
    assert_eq!(clamp_width(Some(120)), Some(120));
    assert_eq!(clamp_width(Some(400)), Some(120));
}
