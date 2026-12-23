use super::*;
use crate::parts::shape::Media;
use std::sync::Arc;

pub(super) fn media(content_type: &str, bytes: &[u8]) -> Arc<Media> {
    Arc::new(Media { part: Arc::from("p"), content_type: Arc::from(content_type), bytes: Arc::from(bytes) })
}

#[test]
fn a_stand_in_is_150_pixels_to_the_inch_the_longer_side_at_most_4096_and_each_at_least_1() {
    assert_eq!(stand_in_pixels(2.0, 1.0), (300, 150));
    assert_eq!(stand_in_pixels(100.0, 50.0), (4096, 2048));
    assert_eq!(stand_in_pixels(1.0, 1000.0), (4, 4096));
    assert_eq!(stand_in_pixels(0.0, 0.001), (1, 1));
    assert_eq!(stand_in_pixels(-2.0, f64::NAN), (300, 1));
    assert_eq!(stand_in_pixels(f64::INFINITY, 1.0), (1, 150));
}
