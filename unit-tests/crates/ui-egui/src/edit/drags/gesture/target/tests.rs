use super::*;

#[test]
fn a_target_is_sent_as_the_engine_takes_it() {
    assert_eq!(Target::Shape(7).param(), json!({"id": 7}));
    assert_eq!(Target::Point { id: 7, index: 2, at: (0.0, 0.0) }.param(), json!({"id": 7, "point": 2}));
    assert_eq!(Target::Free((1.5, 2.25)).param(), json!({"x": 1.5, "y": 2.25}));
}
