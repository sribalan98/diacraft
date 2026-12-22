use super::*;

#[test]
fn an_engine_error_is_said_as_a_sentence() {
    let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: "nothing was pasted: the PNG picture is broken".to_owned() };
    assert_eq!(sentence(&e), "Nothing was pasted: the PNG picture is broken.");
    let e = EngineError::Failed { cmd: "edit.paste".to_owned(), msg: String::new() };
    assert_eq!(sentence(&e), ".");
    let e = EngineError::Disabled { cmd: "x".to_owned(), reason: "Ünïcødé first.".to_owned() };
    assert_eq!(sentence(&e), "Ünïcødé first.");
}

#[test]
fn a_refusal_past_the_steps_is_said_as_any_other_refusal_is() {
    let e = EngineError::PastSteps { cmd: "edit.paste".to_owned(), msg: "the page is too large to recalculate".to_owned() };
    assert_eq!(sentence(&e), "The page is too large to recalculate.");
}
