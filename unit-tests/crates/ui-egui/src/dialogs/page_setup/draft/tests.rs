use diacraft_units::Unit::{Foot, Inch, Millimetre};

use super::*;

#[test]
fn a_listed_scale_reads_in_the_custom_boxes_with_its_drawing_length_in_a_whole_unit() {
    // 1 : 1000 is 1 mm and 1 m, as the reference reads it.
    assert_eq!(scale_length((1.0, Millimetre), false), ("1".to_owned(), "mm"));
    assert_eq!(scale_length((1000.0, Millimetre), true), ("1".to_owned(), "m"));
    // Ours for the rest: the largest unit of the kind in which the length is whole.
    assert_eq!(scale_length((500.0, Millimetre), true), ("50".to_owned(), "cm"));
    assert_eq!(scale_length((25.0, Millimetre), true), ("25".to_owned(), "mm"));
    assert_eq!(scale_length((1.0, Foot), true), ("1".to_owned(), "ft"));
    assert_eq!(scale_length((10.0, Foot), true), ("10".to_owned(), "ft"));
    assert_eq!(scale_length((3.0 / 32.0, Inch), false), ("0.09375".to_owned(), "in"));
    assert_eq!(scale_length((1.0, Inch), true), ("1".to_owned(), "in"));
}

#[test]
fn pre_defined_scale_opens_on_metric_one_to_a_thousand() {
    assert_eq!(opening_scale(), (METRIC, "metric_1_1000"));
}
