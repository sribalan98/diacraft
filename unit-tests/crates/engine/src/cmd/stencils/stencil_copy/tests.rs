//! A refusal of the drop that a copy makes, said as the copy's.

use super::*;

#[test]
fn a_refusal_of_the_drop_past_its_steps_is_said_as_any_other_refusal_of_it_is() {
    let words = "the page is too large to recalculate";
    let past = ours(crate::error::past_steps("shape.drop", words));
    assert_eq!(past.to_string(), ours(failed("shape.drop", words)).to_string());
    assert!(matches!(past, EngineError::PastSteps { .. }), "{past:?}");
}
