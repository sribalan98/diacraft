use super::*;
use crate::limits::{MAX_COMMENT_BYTES, MAX_PATH_OBJECT_POINTS};
use crate::plus::comment::{COMMENT_HEAD, RECORD_HEAD};
use crate::plus::item::path_object_len;

#[test]
fn argb_is_alpha_red_green_blue_high_to_low() {
    assert_eq!(argb(diacraft_color::Rgba { r: 255, g: 0, b: 0, a: 255 }), 0xFFFF_0000);
    assert_eq!(argb(diacraft_color::Rgba { r: 0, g: 128, b: 0, a: 128 }), 0x8000_8000);
    assert_eq!(argb(diacraft_color::Rgba { r: 1, g: 2, b: 3, a: 4 }), 0x0401_0203);
}

#[test]
fn a_path_object_is_its_points_and_types_in_whole_words() {
    assert_eq!(path_object_len(4), Some(48));
    assert_eq!(path_object_len(2), Some(32));
    assert_eq!(path_object_len(3), Some(40));
    // The most points whose record fits a comment with its head.
    let most = path_object_len(MAX_PATH_OBJECT_POINTS).unwrap() + RECORD_HEAD + COMMENT_HEAD;
    assert!(most <= MAX_COMMENT_BYTES, "{most}");
    assert!(path_object_len(MAX_PATH_OBJECT_POINTS + 1).unwrap() + RECORD_HEAD + COMMENT_HEAD > MAX_COMMENT_BYTES);
}
