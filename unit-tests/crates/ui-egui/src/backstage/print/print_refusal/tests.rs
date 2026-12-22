use super::*;

#[test]
fn a_refusal_past_the_steps_is_said_as_any_other_refusal_is() {
    let past = EngineError::PastSteps { cmd: "file.print".to_owned(), msg: "the page is too large to recalculate".to_owned() };
    assert_eq!(print_refusal(past), "the page is too large to recalculate");
}
