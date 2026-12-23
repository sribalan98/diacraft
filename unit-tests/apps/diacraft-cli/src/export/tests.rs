use super::*;

#[test]
fn a_bug_the_writer_met_is_said_with_the_request_to_report_it() {
    let Failure::Message(words) = said(Failure_::Bug("drawing the page failed: a shape".to_owned())) else { panic!("a failure in words") };
    assert_eq!(words, "drawing the page failed: a shape (please report this bug)");
}
